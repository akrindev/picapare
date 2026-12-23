use std::collections::HashMap;

use laravel::db;
use laravel::model::update;
use serde_json::{Map, Value, json};

use crate::actions::variants::effective_specs;
use crate::models::{Category, Product, ProductStatus, ProductVariant, SpecDefinition, SpecGroup, SpecPolarity};

pub async fn recompute_category_scores(category_id: u64) -> laravel::Result<usize> {
    Category::find_or_fail(category_id).await?;

    let groups = SpecGroup::query()
        .filter(SpecGroup::category_id.eq(category_id))
        .order_by(SpecGroup::sort_order)
        .get()
        .await?;

    let definitions = SpecDefinition::query()
        .filter(SpecDefinition::category_id.eq(category_id))
        .order_by(SpecDefinition::sort_order)
        .get()
        .await?;

    let products = Product::query()
        .filter(Product::category_id.eq(category_id))
        .get()
        .await?;

    if products.is_empty() {
        return Ok(0);
    }

    let product_ids: Vec<u64> = products.iter().map(|product| product.id).collect();
    let all_variants = ProductVariant::query()
        .filter(ProductVariant::product_id.is_in(product_ids))
        .get()
        .await?;

    let mut variants_by_product: HashMap<u64, Vec<ProductVariant>> = HashMap::new();
    for variant in all_variants {
        variants_by_product.entry(variant.product_id).or_default().push(variant);
    }

    let scorable_defs: Vec<&SpecDefinition> = definitions
        .iter()
        .filter(|def| def.polarity != SpecPolarity::InfoOnly && def.scoring_weight > 0.0)
        .collect();

    // Percentile pools come strictly from default variants of published products (falling back to base_specs).
    let mut pools: HashMap<&str, Vec<f64>> = HashMap::new();
    for product in products.iter().filter(|p| p.status == ProductStatus::Published) {
        let default_specs = match variants_by_product
            .get(&product.id)
            .and_then(|variants| variants.iter().find(|v| v.is_default))
        {
            Some(default_variant) => effective_specs(&product.base_specs, &default_variant.spec_overrides),
            None => product.base_specs.clone(),
        };

        for def in &scorable_defs {
            if matches!(def.polarity, SpecPolarity::HigherBetter | SpecPolarity::LowerBetter)
                && let Some(number) = default_specs
                    .get(&def.key)
                    .and_then(Value::as_f64)
                    .filter(|n| n.is_finite())
            {
                pools.entry(def.key.as_str()).or_default().push(number);
            }
        }
    }

    let mut defs_by_group: HashMap<u64, Vec<&SpecDefinition>> = HashMap::new();
    for def in &scorable_defs {
        defs_by_group.entry(def.spec_group_id).or_default().push(*def);
    }

    let scored_count = products.len();

    db::transaction(async |_| {
        for mut product in products {
            let variants = variants_by_product.remove(&product.id).unwrap_or_default();
            let default_specs = match variants.iter().find(|v| v.is_default) {
                Some(default_variant) => effective_specs(&product.base_specs, &default_variant.spec_overrides),
                None => product.base_specs.clone(),
            };

            let (product_scores, completeness) =
                score_effective_specs(&default_specs, &groups, &defs_by_group, &pools, scorable_defs.len());

            update!(product {
                computed_scores: product_scores,
                data_completeness: completeness,
            })
            .await?;

            for mut variant in variants {
                let specs = effective_specs(&product.base_specs, &variant.spec_overrides);
                let (variant_scores, _) =
                    score_effective_specs(&specs, &groups, &defs_by_group, &pools, scorable_defs.len());

                update!(variant {
                    computed_scores: variant_scores,
                })
                .await?;
            }
        }

        Ok(scored_count)
    })
    .await
}

fn score_effective_specs(
    specs: &Value,
    groups: &[SpecGroup],
    defs_by_group: &HashMap<u64, Vec<&SpecDefinition>>,
    pools: &HashMap<&str, Vec<f64>>,
    total_scorable: usize,
) -> (Value, f64) {
    let mut group_scores = Map::new();
    let mut overall_weighted_sum = 0.0_f64;
    let mut overall_weight_sum = 0.0_f64;
    let mut available_metrics = 0_usize;

    for group in groups {
        let defs = defs_by_group.get(&group.id).map(Vec::as_slice).unwrap_or(&[]);
        let mut group_weighted_sum = 0.0_f64;
        let mut group_weight_sum = 0.0_f64;

        for def in defs {
            let pool = pools.get(def.key.as_str()).map(Vec::as_slice).unwrap_or(&[]);
            if let Some(metric_score) = normalize_spec_value(specs.get(&def.key), def, pool) {
                available_metrics += 1;
                group_weighted_sum += metric_score * def.scoring_weight;
                group_weight_sum += def.scoring_weight;
            }
        }

        if group_weight_sum > 0.0 {
            let score = round2(group_weighted_sum / group_weight_sum);
            group_scores.insert(group.slug.clone(), json!(score));
            if group.score_weight > 0.0 {
                overall_weighted_sum += score * group.score_weight;
                overall_weight_sum += group.score_weight;
            }
        } else {
            group_scores.insert(group.slug.clone(), Value::Null);
        }
    }

    let overall = if overall_weight_sum > 0.0 {
        json!(round2(overall_weighted_sum / overall_weight_sum))
    } else {
        Value::Null
    };

    let data_completeness = if total_scorable == 0 {
        0.0
    } else {
        round2((available_metrics as f64 / total_scorable as f64) * 100.0)
    };

    let computed = json!({
        "overall": overall,
        "groups": Value::Object(group_scores),
        "data_completeness": data_completeness,
        "available_metrics": available_metrics,
        "total_metrics": total_scorable,
    });

    (computed, data_completeness)
}

fn normalize_spec_value(raw: Option<&Value>, def: &SpecDefinition, pool: &[f64]) -> Option<f64> {
    let value = raw.filter(|v| !v.is_null())?;

    match def.polarity {
        SpecPolarity::InfoOnly => None,
        SpecPolarity::BooleanYes => value.as_bool().map(|flag| if flag { 100.0 } else { 0.0 }),
        SpecPolarity::EnumRank => normalize_enum_rank(value, def),
        SpecPolarity::HigherBetter | SpecPolarity::LowerBetter => {
            let number = value.as_f64().filter(|n| n.is_finite())?;
            normalize_numeric(number, def, pool)
        }
    }
}

fn normalize_enum_rank(value: &Value, def: &SpecDefinition) -> Option<f64> {
    let key = value.as_str()?;
    let rank_map = def.enum_rank_map.as_object()?;
    let rank = rank_map.get(key).and_then(Value::as_f64).filter(|n| n.is_finite())?;

    if def.norm_config.get("mode").and_then(Value::as_str) == Some("fixed_scale") {
        return Some(rank.clamp(0.0, 100.0));
    }

    let cfg_min = def
        .norm_config
        .get("min")
        .and_then(Value::as_f64)
        .filter(|n| n.is_finite());
    let cfg_max = def
        .norm_config
        .get("max")
        .and_then(Value::as_f64)
        .filter(|n| n.is_finite());

    let (min_rank, max_rank) = match (cfg_min, cfg_max) {
        (Some(lo), Some(hi)) => (lo, hi),
        _ => {
            let mut min_v = f64::INFINITY;
            let mut max_v = f64::NEG_INFINITY;
            for v in rank_map.values().filter_map(Value::as_f64).filter(|n| n.is_finite()) {
                min_v = min_v.min(v);
                max_v = max_v.max(v);
            }
            (min_v, max_v)
        }
    };

    if !min_rank.is_finite() || !max_rank.is_finite() || max_rank <= min_rank {
        return Some(50.0);
    }

    Some(((rank - min_rank) / (max_rank - min_rank)).clamp(0.0, 1.0) * 100.0)
}

fn normalize_numeric(x: f64, def: &SpecDefinition, pool: &[f64]) -> Option<f64> {
    let mode = def
        .norm_config
        .get("mode")
        .and_then(Value::as_str)
        .unwrap_or("percentile");

    let score = match mode {
        "min_max" => {
            let (min_v, max_v) = numeric_bounds(&def.norm_config, pool)?;
            if max_v <= min_v {
                50.0
            } else {
                let ratio = ((x - min_v) / (max_v - min_v)).clamp(0.0, 1.0) * 100.0;
                if def.polarity == SpecPolarity::LowerBetter {
                    100.0 - ratio
                } else {
                    ratio
                }
            }
        }
        "log" => {
            let (min_v, max_v) = numeric_bounds(&def.norm_config, pool)?;
            if x <= 0.0 || min_v <= 0.0 || max_v <= min_v {
                return None;
            }
            let ratio = ((x.ln() - min_v.ln()) / (max_v.ln() - min_v.ln())).clamp(0.0, 1.0) * 100.0;
            if def.polarity == SpecPolarity::LowerBetter {
                100.0 - ratio
            } else {
                ratio
            }
        }
        _ => percentile_score(x, pool, def.polarity)?,
    };

    Some(score.clamp(0.0, 100.0))
}

fn numeric_bounds(norm_config: &Value, pool: &[f64]) -> Option<(f64, f64)> {
    let cfg_min = norm_config.get("min").and_then(Value::as_f64).filter(|n| n.is_finite());
    let cfg_max = norm_config.get("max").and_then(Value::as_f64).filter(|n| n.is_finite());

    match (cfg_min, cfg_max) {
        (Some(lo), Some(hi)) => Some((lo, hi)),
        _ => {
            if pool.is_empty() {
                return None;
            }
            let mut min_v = f64::INFINITY;
            let mut max_v = f64::NEG_INFINITY;
            for &v in pool {
                min_v = min_v.min(v);
                max_v = max_v.max(v);
            }
            Some((min_v, max_v))
        }
    }
}

fn percentile_score(x: f64, pool: &[f64], polarity: SpecPolarity) -> Option<f64> {
    if pool.is_empty() {
        return None;
    }

    let tol = 1e-9_f64;
    let mut below = 0_usize;
    let mut above = 0_usize;
    let mut equal = 0_usize;

    for &value in pool {
        if (value - x).abs() <= tol * x.abs().max(value.abs()).max(1.0) {
            equal += 1;
        } else if value < x {
            below += 1;
        } else {
            above += 1;
        }
    }

    let numerator = if polarity == SpecPolarity::LowerBetter {
        above as f64 + 0.5 * equal as f64
    } else {
        below as f64 + 0.5 * equal as f64
    };

    Some((numerator / pool.len() as f64) * 100.0)
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}
