use std::collections::{HashMap, HashSet};

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions::catalog::{
    BenchmarkDto, ImageDto, VariantDetailDto, active_scores_for, benchmark_dtos, brand_dto, build_gallery,
    build_spec_groups, overall_score, select_active_variant, sorted_variants, variant_detail_dto,
};
use crate::actions::comparisons::{ComparisonItem, MAX_COMPARISON_ITEMS, compute_items_hash};
use crate::actions::exchange_rates::load_rate_map;
use crate::actions::localization::{ResolvedPreferences, resolve_from_request};
use crate::actions::variants::effective_specs;
use crate::config::picapare::Picapare;
use crate::models::{Category, Currency, Locale, Product, ProductStatus, ProductVariant, SpecDefinition, SpecGroup};

#[laravel::query]
pub struct CompareQuery {
    pub items: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CompareSlotDto {
    product_id: u64,
    slug: String,
    name: String,
    model_code: String,
    brand: crate::actions::catalog::BrandDto,
    primary_image: Option<ImageDto>,
    gallery: Vec<ImageDto>,
    variants: Vec<VariantDetailDto>,
    active_variant: Option<VariantDetailDto>,
    effective_specs: Value,
    spec_provenance: Value,
    computed_scores: Value,
    overall_score: Option<f64>,
    data_completeness: f64,
    benchmarks: Vec<BenchmarkDto>,
}

#[derive(Clone, Debug)]
struct ParsedSlot {
    product_slug: String,
    variant_slug: Option<String>,
}

pub async fn show(
    Params((locale, category_slug)): Params<(Locale, String)>,
    Query(query): Query<CompareQuery>,
    request: Request,
) -> laravel::Result<Page> {
    let prefs = request.extension::<ResolvedPreferences>().copied().unwrap_or_else(|| {
        let app_config = laravel::config();
        let config = app_config.section::<Picapare>();
        resolve_from_request(&request, config)
    });

    let category = Category::query()
        .filter(Category::slug.eq(&category_slug))
        .first_or_fail()
        .await?;

    if !category.is_comparable {
        return Err(laravel::abort_with(
            422,
            format!("Category `{}` is not comparable.", category.slug),
        ));
    }

    let (parsed_slots, capped) = parse_item_tokens(query.items.as_deref().unwrap_or(""));
    if parsed_slots.is_empty() {
        return render_comparison_page(&category, Vec::new(), capped, None, None, locale, prefs.currency).await;
    }

    let slugs: Vec<String> = parsed_slots.iter().map(|slot| slot.product_slug.clone()).collect();
    let fetched = Product::query()
        .filter(Product::slug.is_in(&slugs) & Product::status.eq(ProductStatus::Published))
        .with((
            Product::brand,
            Product::variants.with(ProductVariant::regional_prices),
            Product::images,
            Product::benchmarks,
        ))
        .get()
        .await?;

    let mut by_slug: HashMap<String, Product> = fetched
        .into_iter()
        .map(|product| (product.slug.clone(), product))
        .collect();

    let mut ordered_items = Vec::with_capacity(parsed_slots.len());
    for slot in parsed_slots {
        let product = by_slug
            .remove(&slot.product_slug)
            .ok_or_else(|| laravel::abort_with(404, format!("Product `{}` was not found.", slot.product_slug)))?;

        if product.category_id != category.id {
            return Err(laravel::abort_with(
                422,
                format!(
                    "Product `{}` does not belong to category `{}`.",
                    product.slug, category.slug
                ),
            ));
        }

        let hash_variant_id = match slot.variant_slug.as_deref() {
            Some(vslug) => product
                .variants
                .iter()
                .find(|variant| variant.slug == vslug)
                .map(|variant| variant.id),
            None => None,
        };
        ordered_items.push((product, hash_variant_id));
    }

    render_comparison_page(&category, ordered_items, capped, None, None, locale, prefs.currency).await
}

pub(crate) async fn render_comparison_page(
    category: &Category,
    ordered_items: Vec<(Product, Option<u64>)>,
    capped: bool,
    short_slug: Option<String>,
    views_count: Option<i64>,
    locale: Locale,
    currency: Currency,
) -> laravel::Result<Page> {
    let rates = load_rate_map().await?;

    let groups = SpecGroup::query()
        .filter(SpecGroup::category_id.eq(category.id))
        .order_by(SpecGroup::sort_order)
        .order_by(SpecGroup::id)
        .get()
        .await?;
    let definitions = SpecDefinition::query()
        .filter(SpecDefinition::category_id.eq(category.id))
        .order_by(SpecDefinition::sort_order)
        .order_by(SpecDefinition::id)
        .get()
        .await?;
    let spec_groups = build_spec_groups(&groups, &definitions, None, None, None, locale);

    let mut slots = Vec::with_capacity(ordered_items.len());
    let mut hash_items = Vec::with_capacity(ordered_items.len());

    for (product, requested_variant_id) in ordered_items {
        let active_variant_model = requested_variant_id
            .and_then(|vid| product.variants.iter().find(|v| v.id == vid))
            .or_else(|| select_active_variant(&product.variants, None));
        let active_variant_id = active_variant_model.map(|variant| variant.id);

        hash_items.push(ComparisonItem {
            product_id: product.id,
            variant_id: requested_variant_id,
        });

        let active_specs = match active_variant_model {
            Some(variant) => effective_specs(&product.base_specs, &variant.spec_overrides),
            None => product.base_specs.clone(),
        };
        let active_scores = active_scores_for(&product, active_variant_model);
        let variants: Vec<VariantDetailDto> = sorted_variants(&product.variants)
            .into_iter()
            .map(|variant| variant_detail_dto(&product, variant, &rates, currency))
            .collect();
        let active_variant =
            active_variant_model.map(|variant| variant_detail_dto(&product, variant, &rates, currency));
        let gallery = build_gallery(&product.images, active_variant_id, locale).await;
        let primary_image = gallery.first().cloned();
        let benchmarks = benchmark_dtos(&product.benchmarks, active_variant_id);

        slots.push(CompareSlotDto {
            product_id: product.id,
            slug: product.slug,
            name: product.name,
            model_code: product.model_code,
            brand: brand_dto(&product.brand),
            primary_image,
            gallery,
            variants,
            active_variant,
            effective_specs: active_specs,
            spec_provenance: product.spec_provenance,
            overall_score: overall_score(&active_scores),
            computed_scores: active_scores,
            data_completeness: product.data_completeness,
            benchmarks,
        });
    }

    let items_hash = (hash_items.len() >= 2).then(|| compute_items_hash(category.id, &hash_items));
    let needs_slot_two = slots.len() == 1;
    let title = if let [first, second, rest @ ..] = slots.as_slice() {
        let suffix = if rest.is_empty() {
            String::new()
        } else {
            format!(" +{}", rest.len())
        };
        format!("{} vs {}{suffix}", first.name, second.name)
    } else {
        let compare = match locale {
            Locale::En => "Compare",
            Locale::Id => "Bandingkan",
            Locale::Ja => "比較",
            Locale::Ar => "مقارنة",
        };
        format!("{compare} {}", category.name.resolve(locale))
    };
    laravel::head::merge(laravel::head::Head::new().title(title));
    let category_dto = json!({
        "id": category.id,
        "slug": category.slug,
        "name": category.name.resolve(locale),
        "tagline": category.tagline.resolve(locale),
        "isComparable": category.is_comparable,
        "scoringPresets": category.scoring_presets,
    });

    Ok(inertia::render(
        "Compare/Show",
        props! {
            category => category_dto,
            specGroups => spec_groups,
            scoringPresets => category.scoring_presets.clone(),
            items => slots,
            needsSlotTwo => needs_slot_two,
            capped => capped,
            maxItems => MAX_COMPARISON_ITEMS,
            itemsHash => items_hash,
            shortSlug => short_slug,
            viewsCount => views_count,
        },
    ))
}

fn parse_item_tokens(raw: &str) -> (Vec<ParsedSlot>, bool) {
    let mut seen = HashSet::new();
    let mut unique = Vec::new();

    for token in raw.split(',') {
        let trimmed = token.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (product_slug, variant_slug) = match trimmed.split_once(':') {
            Some((prod, var)) => {
                let var = var.trim();
                (prod.trim(), (!var.is_empty()).then(|| var.to_owned()))
            }
            None => (trimmed, None),
        };
        if product_slug.is_empty() {
            continue;
        }
        if seen.insert(product_slug.to_owned()) {
            unique.push(ParsedSlot {
                product_slug: product_slug.to_owned(),
                variant_slug,
            });
        }
    }

    let capped = unique.len() > MAX_COMPARISON_ITEMS;
    if capped {
        unique.truncate(MAX_COMPARISON_ITEMS);
    }

    (unique, capped)
}
