use std::collections::{BTreeSet, HashMap};

use laravel::db;
use laravel::model::{create, update};
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::models::{
    Brand, Category, LocalizedText, Product, ProductBenchmark, ProductImage, ProductStatus, ProductVariant,
    SpecDataType, SpecDefinition,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BenchmarkInput {
    #[serde(default)]
    pub variant_slug: Option<String>,
    pub suite: String,
    pub metric: String,
    pub score: f64,
    #[serde(default)]
    pub unit: Option<String>,
    pub source: String,
    #[serde(default)]
    pub tested_at: Option<Timestamp>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpsertProductInput {
    pub category_slug: String,
    pub brand_slug: String,
    #[serde(default)]
    pub brand_name: Option<String>,
    #[serde(default)]
    pub slug: Option<String>,
    pub canonical_key: String,
    #[serde(default)]
    pub gtin: Option<String>,
    pub model_code: String,
    pub name: String,
    #[serde(default)]
    pub summary: LocalizedText,
    #[serde(default)]
    pub release_date: Option<Date>,
    #[serde(default)]
    pub status: Option<ProductStatus>,
    #[serde(default)]
    pub base_specs: Value,
    #[serde(default)]
    pub spec_provenance: Value,
    #[serde(default)]
    pub benchmarks: Vec<BenchmarkInput>,
    #[serde(default)]
    pub lock_edited_fields: bool,
}

#[derive(Clone, Debug, Default)]
pub struct UpdateProductByIdInput {
    pub category_slug: Option<String>,
    pub brand_slug: Option<String>,
    pub brand_name: Option<String>,
    pub slug: Option<String>,
    pub canonical_key: Option<String>,
    pub gtin: Option<Option<String>>,
    pub model_code: Option<String>,
    pub name: Option<String>,
    pub summary: Option<LocalizedText>,
    pub release_date: Option<Option<Date>>,
    pub status: Option<ProductStatus>,
    pub base_specs: Value,
    pub spec_provenance: Value,
    pub lock_edited_fields: bool,
}

#[derive(Clone, Debug, Default)]
pub struct UpdateBenchmarkByIdInput {
    pub variant_slug: Option<Option<String>>,
    pub suite: Option<String>,
    pub metric: Option<String>,
    pub score: Option<f64>,
    pub unit: Option<Option<String>>,
    pub source: Option<String>,
    pub tested_at: Option<Option<Timestamp>>,
}

pub async fn upsert_product(input: UpsertProductInput) -> laravel::Result<Product> {
    let category_slug = input.category_slug.trim().to_owned();
    let brand_slug = input.brand_slug.trim().to_owned();
    let canonical_key = input.canonical_key.trim().to_owned();
    let model_code = input.model_code.trim().to_owned();
    let name = input.name.trim().to_owned();

    if category_slug.is_empty() || brand_slug.is_empty() || canonical_key.is_empty() || model_code.is_empty() {
        return Err(laravel::Error::msg(
            "category_slug, brand_slug, canonical_key, and model_code are required",
        ));
    }
    if name.is_empty() {
        return Err(laravel::Error::msg("product name cannot be empty"));
    }

    let incoming_specs = normalize_object(input.base_specs, "base_specs")?;
    let incoming_provenance = normalize_object(input.spec_provenance, "spec_provenance")?;

    let category = Category::query()
        .filter(Category::slug.eq(&category_slug))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("unknown category `{category_slug}`")))?;

    let definitions = SpecDefinition::query()
        .filter(SpecDefinition::category_id.eq(category.id))
        .get()
        .await?;
    validate_specs_against_definitions(&incoming_specs, &definitions, &category.slug)?;

    let brand_name = input
        .brand_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| titleize_slug(&brand_slug));

    db::transaction(async |_| {
        let brand = Brand::first_or_create(
            Brand::slug.eq(&brand_slug),
            create!(Brand {
                slug: &brand_slug,
                name: &brand_name,
            }),
        )
        .await?;

        let existing = find_existing_product(input.gtin.as_deref(), &canonical_key).await?;
        let target_status = input
            .status
            .unwrap_or_else(|| existing.as_ref().map_or(ProductStatus::Draft, |p| p.status));

        if target_status == ProductStatus::Published {
            let image_count = match &existing {
                Some(product) => {
                    ProductImage::query()
                        .filter(ProductImage::product_id.eq(product.id))
                        .count()
                        .await?
                }
                None => 0,
            };
            if image_count == 0 {
                return Err(laravel::Error::msg("cannot publish product without at least one image"));
            }
        }

        let product = if let Some(mut product) = existing {
            let mut locked = read_locked_fields(&product.locked_fields);
            let mut merged_specs = value_to_map(&product.base_specs);
            let mut merged_provenance = value_to_map(&product.spec_provenance);

            let (next_brand_id, next_model_code, next_name, next_summary, next_gtin, next_release_date, next_status) =
                if input.lock_edited_fields {
                    if product.brand_id != brand.id {
                        locked.insert("brand_id".to_owned());
                    }
                    if product.model_code != model_code {
                        locked.insert("model_code".to_owned());
                    }
                    if product.name != name {
                        locked.insert("name".to_owned());
                    }
                    if input.summary != LocalizedText::default() && product.summary != input.summary {
                        locked.insert("summary".to_owned());
                    }
                    if input.gtin.is_some() && product.gtin != input.gtin {
                        locked.insert("gtin".to_owned());
                    }
                    if input.release_date.is_some() && product.release_date != input.release_date {
                        locked.insert("release_date".to_owned());
                    }
                    if input.status.is_some() && product.status != target_status {
                        locked.insert("status".to_owned());
                    }

                    for (key, value) in &incoming_specs {
                        if merged_specs.get(key) != Some(value) {
                            locked.insert(format!("specs.{key}"));
                        }
                        merged_specs.insert(key.clone(), value.clone());
                        if let Some(prov) = incoming_provenance.get(key) {
                            merged_provenance.insert(key.clone(), prov.clone());
                        }
                    }

                    (
                        brand.id,
                        model_code.clone(),
                        name.clone(),
                        if input.summary != LocalizedText::default() {
                            input.summary.clone()
                        } else {
                            product.summary.clone()
                        },
                        input.gtin.clone().or_else(|| product.gtin.clone()),
                        input.release_date.or(product.release_date),
                        target_status,
                    )
                } else {
                    for (key, value) in &incoming_specs {
                        if !locked.contains(&format!("specs.{key}")) {
                            merged_specs.insert(key.clone(), value.clone());
                            if let Some(prov) = incoming_provenance.get(key) {
                                merged_provenance.insert(key.clone(), prov.clone());
                            }
                        }
                    }

                    (
                        if locked.contains("brand_id") {
                            product.brand_id
                        } else {
                            brand.id
                        },
                        if locked.contains("model_code") {
                            product.model_code.clone()
                        } else {
                            model_code.clone()
                        },
                        if locked.contains("name") {
                            product.name.clone()
                        } else {
                            name.clone()
                        },
                        if locked.contains("summary") || input.summary == LocalizedText::default() {
                            product.summary.clone()
                        } else {
                            input.summary.clone()
                        },
                        if locked.contains("gtin") {
                            product.gtin.clone()
                        } else {
                            input.gtin.clone().or_else(|| product.gtin.clone())
                        },
                        if locked.contains("release_date") {
                            product.release_date
                        } else {
                            input.release_date.or(product.release_date)
                        },
                        if locked.contains("status") {
                            product.status
                        } else {
                            target_status
                        },
                    )
                };

            let next_slug = input
                .slug
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| product.slug.clone());

            update!(product {
                category_id: category.id,
                brand_id: next_brand_id,
                slug: next_slug,
                gtin: next_gtin,
                model_code: next_model_code,
                name: next_name,
                summary: next_summary,
                release_date: next_release_date,
                status: next_status,
                base_specs: Value::Object(merged_specs),
                spec_provenance: Value::Object(merged_provenance),
                locked_fields: write_locked_fields(&locked),
            })
            .await?;

            product
        } else {
            let slug = input
                .slug
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| slugify(&name));

            let mut locked = BTreeSet::new();
            if input.lock_edited_fields {
                locked.insert("name".to_owned());
                locked.insert("model_code".to_owned());
                if input.summary != LocalizedText::default() {
                    locked.insert("summary".to_owned());
                }
                if input.gtin.is_some() {
                    locked.insert("gtin".to_owned());
                }
                if input.release_date.is_some() {
                    locked.insert("release_date".to_owned());
                }
                for key in incoming_specs.keys() {
                    locked.insert(format!("specs.{key}"));
                }
            }

            create!(Product {
                category_id: category.id,
                brand_id: brand.id,
                slug,
                canonical_key,
                gtin: input.gtin,
                model_code,
                name,
                summary: input.summary,
                release_date: input.release_date,
                status: target_status,
                base_specs: Value::Object(incoming_specs),
                spec_provenance: Value::Object(incoming_provenance),
                locked_fields: write_locked_fields(&locked),
            })
            .await?
        };

        for benchmark in input.benchmarks {
            upsert_benchmark(product.id, benchmark).await?;
        }

        Ok(product)
    })
    .await
}

pub async fn update_product_by_id(product_id: u64, input: UpdateProductByIdInput) -> laravel::Result<Product> {
    let incoming_specs = normalize_object(input.base_specs, "base_specs")?;
    let incoming_provenance = normalize_object(input.spec_provenance, "spec_provenance")?;

    db::transaction(async |_| {
        let mut product = Product::find_or_fail(product_id).await?;

        if let Some(requested_key) = input.canonical_key.as_deref().map(str::trim).filter(|s| !s.is_empty())
            && requested_key != product.canonical_key
        {
            return Err(laravel::Error::msg(
                "Canonical key cannot be changed on an existing product.",
            ));
        }

        let category = match input.category_slug.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(slug) => Category::query()
                .filter(Category::slug.eq(slug))
                .first()
                .await?
                .ok_or_else(|| laravel::Error::msg(format!("unknown category `{slug}`")))?,
            None => Category::find_or_fail(product.category_id).await?,
        };

        let definitions = SpecDefinition::query()
            .filter(SpecDefinition::category_id.eq(category.id))
            .get()
            .await?;
        validate_specs_against_definitions(&incoming_specs, &definitions, &category.slug)?;

        let current_brand = Brand::find_or_fail(product.brand_id).await?;
        let brand_slug = input
            .brand_slug
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| current_brand.slug.clone());
        let brand_name = input
            .brand_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| {
                if brand_slug == current_brand.slug {
                    current_brand.name.clone()
                } else {
                    titleize_slug(&brand_slug)
                }
            });
        let brand = Brand::first_or_create(
            Brand::slug.eq(&brand_slug),
            create!(Brand {
                slug: &brand_slug,
                name: &brand_name,
            }),
        )
        .await?;

        let next_gtin = match input.gtin {
            Some(value) => value.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()),
            None => product.gtin.clone(),
        };
        if let Some(ref gtin_val) = next_gtin
            && product.gtin.as_deref() != Some(gtin_val.as_str())
        {
            let conflict = Product::query()
                .filter(Product::gtin.eq(gtin_val) & Product::id.ne(product.id))
                .exists()
                .await?;
            if conflict {
                return Err(laravel::Error::msg("GTIN is already assigned to another product."));
            }
        }

        let target_status = input.status.unwrap_or(product.status);
        if target_status == ProductStatus::Published {
            let image_count = ProductImage::query()
                .filter(ProductImage::product_id.eq(product.id))
                .count()
                .await?;
            if image_count == 0 {
                return Err(laravel::Error::msg("cannot publish product without at least one image"));
            }
        }

        let next_model_code = input
            .model_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| product.model_code.clone());
        let next_name = input
            .name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| product.name.clone());
        let next_slug = input
            .slug
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| product.slug.clone());
        if next_slug != product.slug {
            let slug_conflict = Product::query()
                .filter(Product::slug.eq(&next_slug) & Product::id.ne(product.id))
                .exists()
                .await?;
            if slug_conflict {
                return Err(laravel::Error::msg("A product with this slug already exists."));
            }
        }
        let next_summary = input.summary.unwrap_or_else(|| product.summary.clone());
        let next_release_date = match input.release_date {
            Some(value) => value,
            None => product.release_date,
        };

        let mut locked = read_locked_fields(&product.locked_fields);
        let mut merged_specs = value_to_map(&product.base_specs);
        let mut merged_provenance = value_to_map(&product.spec_provenance);

        if input.lock_edited_fields {
            if product.brand_id != brand.id {
                locked.insert("brand_id".to_owned());
            }
            if product.model_code != next_model_code {
                locked.insert("model_code".to_owned());
            }
            if product.name != next_name {
                locked.insert("name".to_owned());
            }
            if product.summary != next_summary {
                locked.insert("summary".to_owned());
            }
            if product.gtin != next_gtin {
                locked.insert("gtin".to_owned());
            }
            if product.release_date != next_release_date {
                locked.insert("release_date".to_owned());
            }
            if product.status != target_status {
                locked.insert("status".to_owned());
            }
            for (key, value) in &incoming_specs {
                if merged_specs.get(key) != Some(value) {
                    locked.insert(format!("specs.{key}"));
                }
                merged_specs.insert(key.clone(), value.clone());
                if let Some(prov) = incoming_provenance.get(key) {
                    merged_provenance.insert(key.clone(), prov.clone());
                }
            }
        } else {
            for (key, value) in &incoming_specs {
                if !locked.contains(&format!("specs.{key}")) {
                    merged_specs.insert(key.clone(), value.clone());
                    if let Some(prov) = incoming_provenance.get(key) {
                        merged_provenance.insert(key.clone(), prov.clone());
                    }
                }
            }
        }

        update!(product {
            category_id: category.id,
            brand_id: brand.id,
            slug: next_slug,
            gtin: next_gtin,
            model_code: next_model_code,
            name: next_name,
            summary: next_summary,
            release_date: next_release_date,
            status: target_status,
            base_specs: Value::Object(merged_specs),
            spec_provenance: Value::Object(merged_provenance),
            locked_fields: write_locked_fields(&locked),
        })
        .await?;

        Ok(product)
    })
    .await
}

pub async fn upsert_benchmark(product_id: u64, input: BenchmarkInput) -> laravel::Result<()> {
    let suite = input.suite.trim();
    let metric = input.metric.trim();
    let source = input.source.trim();
    if suite.is_empty() || metric.is_empty() || source.is_empty() {
        return Err(laravel::Error::msg("benchmark suite, metric, and source are required"));
    }
    if !input.score.is_finite() {
        return Err(laravel::Error::msg("benchmark score must be finite"));
    }

    let variant_id = match input.variant_slug.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(variant_slug) => {
            let variant = ProductVariant::query()
                .filter(ProductVariant::product_id.eq(product_id) & ProductVariant::slug.eq(variant_slug))
                .first()
                .await?
                .ok_or_else(|| {
                    laravel::Error::msg(format!("unknown variant `{variant_slug}` for product `{product_id}`"))
                })?;
            Some(variant.id)
        }
        None => None,
    };

    let base_query = ProductBenchmark::query()
        .filter(ProductBenchmark::product_id.eq(product_id))
        .filter(ProductBenchmark::suite.eq(suite))
        .filter(ProductBenchmark::metric.eq(metric))
        .filter(ProductBenchmark::source.eq(source));

    let existing = match variant_id {
        Some(vid) => base_query.filter(ProductBenchmark::variant_id.eq(vid)).first().await?,
        None => {
            base_query
                .filter(ProductBenchmark::variant_id.is_null())
                .first()
                .await?
        }
    };

    if let Some(mut row) = existing {
        update!(row {
            score: input.score,
            unit: input.unit,
            tested_at: input.tested_at,
        })
        .await?;
    } else {
        create!(ProductBenchmark {
            product_id,
            variant_id,
            suite,
            metric,
            score: input.score,
            unit: input.unit,
            source,
            tested_at: input.tested_at,
        })
        .await?;
    }

    Ok(())
}

pub async fn update_benchmark(
    product_id: u64,
    benchmark_id: u64,
    input: UpdateBenchmarkByIdInput,
) -> laravel::Result<ProductBenchmark> {
    db::transaction(async |_| {
        let mut benchmark = ProductBenchmark::query()
            .filter(ProductBenchmark::id.eq(benchmark_id) & ProductBenchmark::product_id.eq(product_id))
            .first_or_fail()
            .await?;

        let next_score = input.score.unwrap_or(benchmark.score);
        if !next_score.is_finite() {
            return Err(laravel::Error::msg("benchmark score must be finite"));
        }

        let next_variant_id = match input.variant_slug {
            Some(Some(raw)) => {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    None
                } else {
                    let variant = ProductVariant::query()
                        .filter(ProductVariant::product_id.eq(product_id) & ProductVariant::slug.eq(trimmed))
                        .first()
                        .await?
                        .ok_or_else(|| {
                            laravel::Error::msg(format!("unknown variant `{trimmed}` for product `{product_id}`"))
                        })?;
                    Some(variant.id)
                }
            }
            Some(None) => None,
            None => benchmark.variant_id,
        };

        let next_suite = input
            .suite
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| benchmark.suite.clone());
        let next_metric = input
            .metric
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| benchmark.metric.clone());
        let next_source = input
            .source
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| benchmark.source.clone());
        let next_unit = match input.unit {
            Some(value) => value.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()),
            None => benchmark.unit.clone(),
        };
        let next_tested_at = match input.tested_at {
            Some(value) => value,
            None => benchmark.tested_at,
        };

        let key_changed = next_variant_id != benchmark.variant_id
            || next_suite != benchmark.suite
            || next_metric != benchmark.metric
            || next_source != benchmark.source;
        if key_changed {
            let base_query = ProductBenchmark::query()
                .filter(ProductBenchmark::product_id.eq(product_id))
                .filter(ProductBenchmark::suite.eq(&next_suite))
                .filter(ProductBenchmark::metric.eq(&next_metric))
                .filter(ProductBenchmark::source.eq(&next_source))
                .filter(ProductBenchmark::id.ne(benchmark.id));
            let conflict = match next_variant_id {
                Some(vid) => base_query.filter(ProductBenchmark::variant_id.eq(vid)).exists().await?,
                None => {
                    base_query
                        .filter(ProductBenchmark::variant_id.is_null())
                        .exists()
                        .await?
                }
            };
            if conflict {
                return Err(laravel::Error::msg(
                    "Another benchmark already exists for this suite, metric, source, and variant.",
                ));
            }
        }

        update!(benchmark {
            variant_id: next_variant_id,
            suite: next_suite,
            metric: next_metric,
            score: next_score,
            unit: next_unit,
            source: next_source,
            tested_at: next_tested_at,
        })
        .await?;

        Ok(benchmark)
    })
    .await
}

async fn find_existing_product(gtin: Option<&str>, canonical_key: &str) -> laravel::Result<Option<Product>> {
    if let Some(gtin_val) = gtin.map(str::trim).filter(|s| !s.is_empty())
        && let Some(product) = Product::query().filter(Product::gtin.eq(gtin_val)).first().await?
    {
        return Ok(Some(product));
    }

    Product::query()
        .filter(Product::canonical_key.eq(canonical_key))
        .first()
        .await
}

fn validate_specs_against_definitions(
    specs: &Map<String, Value>,
    definitions: &[SpecDefinition],
    category_slug: &str,
) -> laravel::Result<()> {
    let by_key: HashMap<&str, &SpecDefinition> = definitions.iter().map(|def| (def.key.as_str(), def)).collect();

    for (key, value) in specs {
        let def = by_key
            .get(key.as_str())
            .ok_or_else(|| laravel::Error::msg(format!("unknown spec key `{key}` for category `{category_slug}`")))?;

        if value.is_null() {
            continue;
        }

        let valid = match def.data_type {
            SpecDataType::Number => value.is_number(),
            SpecDataType::Integer => value.as_i64().is_some() || value.as_u64().is_some(),
            SpecDataType::Boolean => value.is_boolean(),
            SpecDataType::String | SpecDataType::Enum => value.is_string(),
            SpecDataType::MultiEnum => value.as_array().is_some_and(|items| items.iter().all(Value::is_string)),
        };

        if !valid {
            return Err(laravel::Error::msg(format!(
                "spec `{key}` does not match expected type `{:?}`",
                def.data_type
            )));
        }
    }

    Ok(())
}

fn normalize_object(value: Value, field_name: &str) -> laravel::Result<Map<String, Value>> {
    match value {
        Value::Null => Ok(Map::new()),
        Value::Object(map) => Ok(map),
        _ => Err(laravel::Error::msg(format!("{field_name} must be a JSON object"))),
    }
}

fn value_to_map(value: &Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map.clone(),
        _ => Map::new(),
    }
}

pub fn read_locked_fields(value: &Value) -> BTreeSet<String> {
    value
        .as_array()
        .map(|items| items.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default()
}

fn write_locked_fields(locked: &BTreeSet<String>) -> Value {
    json!(locked.iter().collect::<Vec<_>>())
}

fn titleize_slug(slug: &str) -> String {
    slug.split('-')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn slugify(value: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
    }
    slug.trim_end_matches('-').to_owned()
}
