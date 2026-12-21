use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::catalog::{build_product_summaries, category_ref};
use crate::actions::exchange_rates::load_rate_map;
use crate::actions::localization::{ResolvedPreferences, resolve_from_request};
use crate::config::picapare::Picapare;
use crate::models::{Category, Product, ProductStatus, ProductVariant};

#[laravel::query]
pub struct SearchQuery {
    pub q: Option<String>,
    pub category: Option<String>,
    pub limit: Option<u64>,
}

pub async fn index(Query(search): Query<SearchQuery>, request: Request) -> laravel::Result<Json<Value>> {
    let prefs = request.extension::<ResolvedPreferences>().copied().unwrap_or_else(|| {
        let app_config = laravel::config();
        let config = app_config.section::<Picapare>();
        resolve_from_request(&request, config)
    });
    let rates = load_rate_map().await?;
    let limit = search.limit.unwrap_or(10).clamp(1, 25);
    let term = search
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let all_categories = Category::query()
        .order_by(Category::sort_order)
        .order_by(Category::id)
        .get()
        .await?;

    let category_filter_ids: Option<Vec<u64>> =
        match search.category.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(slug) => match all_categories.iter().find(|category| category.slug == slug) {
                Some(found) => {
                    if found.is_comparable {
                        Some(vec![found.id])
                    } else {
                        let mut ids: Vec<u64> = all_categories
                            .iter()
                            .filter(|child| child.parent_id == Some(found.id))
                            .map(|child| child.id)
                            .collect();
                        ids.push(found.id);
                        Some(ids)
                    }
                }
                None => Some(Vec::new()),
            },
            None => None,
        };

    let products = if matches!(category_filter_ids.as_deref(), Some([])) {
        Vec::new()
    } else {
        let mut query = Product::query()
            .filter(Product::status.eq(ProductStatus::Published))
            .with((
                Product::brand,
                Product::category,
                Product::variants.with(ProductVariant::regional_prices),
                Product::images,
            ));

        if let Some(ids) = &category_filter_ids {
            query = query.filter(Product::category_id.is_in(ids));
        }
        if let Some(ref text) = term {
            query = query.filter(
                Product::name.contains(text) | Product::model_code.contains(text) | Product::slug.contains(text),
            );
        }

        let models = query
            .order_by(Product::data_completeness.desc())
            .order_by(Product::id.desc())
            .limit(limit)
            .get()
            .await?;

        build_product_summaries(&models, &rates, prefs.locale, prefs.currency).await
    };

    let needle = term.as_deref().map(str::to_lowercase);
    let categories: Vec<_> = all_categories
        .iter()
        .filter(|category| match &needle {
            Some(n) => {
                category.slug.to_lowercase().contains(n)
                    || category.name.resolve(prefs.locale).to_lowercase().contains(n)
            }
            None => category.is_comparable,
        })
        .take(limit as usize)
        .map(|category| category_ref(category, prefs.locale))
        .collect();

    Ok(Json(json!({
        "products": products,
        "categories": categories,
    })))
}
