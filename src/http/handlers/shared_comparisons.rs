use std::collections::{HashMap, HashSet};

use laravel::db::{self, col};
use laravel::inertia::Page;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::actions::comparisons::{ComparisonItem, ComparisonItemInput, MAX_COMPARISON_ITEMS, find_or_create_shared};
use crate::actions::localization::{ResolvedPreferences, resolve_from_request};
use crate::config::picapare::Picapare;
use crate::http::handlers::comparisons::render_comparison_page;
use crate::models::{Comparison, Locale, LocalizedText, Product, ProductStatus, ProductVariant};

#[derive(Debug, Deserialize)]
pub struct ShareComparisonInput {
    pub category_slug: String,
    pub items: Vec<ComparisonItemInput>,
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub title: Option<LocalizedText>,
}

pub async fn show(Params((locale, short_slug)): Params<(Locale, String)>, request: Request) -> laravel::Result<Page> {
    let prefs = request.extension::<ResolvedPreferences>().copied().unwrap_or_else(|| {
        let app_config = laravel::config();
        let config = app_config.section::<Picapare>();
        resolve_from_request(&request, config)
    });

    let comparison = Comparison::query()
        .filter(Comparison::short_slug.eq(&short_slug))
        .with(Comparison::category)
        .first_or_fail()
        .await?;

    db::table("comparisons")
        .filter(col("id").eq(comparison.id))
        .increment("views_count", 1_i64)
        .await?;

    let raw_items: Vec<ComparisonItem> = serde_json::from_value(comparison.items.clone()).unwrap_or_default();
    let product_ids: Vec<u64> = raw_items.iter().map(|item| item.product_id).collect();

    let mut products_by_id: HashMap<u64, Product> = if product_ids.is_empty() {
        HashMap::new()
    } else {
        Product::query()
            .filter(
                Product::id.is_in(product_ids)
                    & Product::category_id.eq(comparison.category_id)
                    & Product::status.eq(ProductStatus::Published),
            )
            .with((
                Product::brand,
                Product::variants.with(ProductVariant::regional_prices),
                Product::images,
                Product::benchmarks,
            ))
            .get()
            .await?
            .into_iter()
            .map(|product| (product.id, product))
            .collect()
    };

    let mut seen = HashSet::new();
    let mut ordered_items = Vec::new();
    for item in raw_items {
        if !seen.insert(item.product_id) {
            continue;
        }
        if let Some(product) = products_by_id.remove(&item.product_id) {
            ordered_items.push((product, item.variant_id));
        }
    }
    let capped = ordered_items.len() > MAX_COMPARISON_ITEMS;
    if capped {
        ordered_items.truncate(MAX_COMPARISON_ITEMS);
    }

    render_comparison_page(
        &comparison.category,
        ordered_items,
        capped,
        Some(comparison.short_slug),
        Some(comparison.views_count.saturating_add(1)),
        locale,
        prefs.currency,
    )
    .await
}

pub async fn store(request: Request) -> laravel::Result<Json<Value>> {
    let raw_body = request.content().map(AsRef::as_ref).unwrap_or(&[][..]);
    let input: ShareComparisonInput = serde_json::from_slice(raw_body)
        .map_err(|err| laravel::abort_with(422, format!("Invalid share request payload: {err}")))?;

    let locale = input
        .locale
        .as_deref()
        .and_then(Locale::from_str_opt)
        .unwrap_or_else(|| {
            request
                .extension::<ResolvedPreferences>()
                .map(|prefs| prefs.locale)
                .unwrap_or_else(|| {
                    let app_config = laravel::config();
                    let config = app_config.section::<Picapare>();
                    resolve_from_request(&request, config).locale
                })
        });

    let comparison = find_or_create_shared(&input.category_slug, input.title, &input.items).await?;
    let url = format!("/{}/compare/s/{}", locale.as_str(), comparison.short_slug);

    Ok(Json(json!({
        "short_slug": comparison.short_slug,
        "url": url,
    })))
}
