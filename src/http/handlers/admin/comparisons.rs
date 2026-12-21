use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::comparisons::{ComparisonItem, ComparisonItemInput, resolve_and_upsert_featured};
use crate::http::handlers::admin::{LocalizedTextInput, clean_opt, error_on_field};
use crate::models::{AdminPolicy, Category, Comparison, Locale, Product, ProductVariant};

fn default_true() -> bool {
    true
}

#[laravel::input]
pub struct ComparisonItemFormInput {
    pub product_id: Option<u64>,
    pub product_slug: Option<String>,
    pub variant_id: Option<u64>,
    pub variant_slug: Option<String>,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct StoreComparisonInput {
    #[validate(required, max_length(120))]
    pub category_slug: String,
    #[validate(max_length(120))]
    pub short_slug: Option<String>,
    pub title: Option<LocalizedTextInput>,
    #[validate(required, min_items(2), max_items(10))]
    pub items: Vec<ComparisonItemFormInput>,
    #[serde(default = "default_true")]
    pub is_featured: bool,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct UpdateComparisonInput {
    #[validate(max_length(120))]
    pub category_slug: Option<String>,
    #[validate(max_length(120))]
    pub short_slug: Option<String>,
    pub title: Option<LocalizedTextInput>,
    #[serde(default)]
    pub items: Vec<ComparisonItemFormInput>,
    pub is_featured: Option<bool>,
}

pub async fn index() -> laravel::Result<Page> {
    let categories = Category::query()
        .filter(Category::is_comparable.eq(true))
        .order_by(Category::sort_order)
        .order_by(Category::id)
        .get()
        .await?;
    let cat_by_id: HashMap<u64, &Category> = categories.iter().map(|c| (c.id, c)).collect();

    let all_products = Product::query()
        .with(Product::variants)
        .order_by(Product::name.asc())
        .order_by(Product::id.asc())
        .get()
        .await?;
    let product_by_id: HashMap<u64, &Product> = all_products.iter().map(|p| (p.id, p)).collect();
    let variant_by_id: HashMap<u64, &ProductVariant> = all_products
        .iter()
        .flat_map(|p| p.variants.iter())
        .map(|v| (v.id, v))
        .collect();

    let rows = Comparison::query()
        .order_by(Comparison::is_featured.desc())
        .order_by(Comparison::views_count.desc())
        .order_by(Comparison::id.desc())
        .get()
        .await?;

    let comparisons: Vec<_> = rows
        .into_iter()
        .map(|comp| {
            let parsed_items: Vec<ComparisonItem> = serde_json::from_value(comp.items.clone()).unwrap_or_default();
            let items_dto: Vec<_> = parsed_items
                .into_iter()
                .map(|item| {
                    let product = product_by_id.get(&item.product_id).copied();
                    let variant = item.variant_id.and_then(|vid| variant_by_id.get(&vid).copied());
                    json!({
                        "productId": item.product_id,
                        "productSlug": product.map(|p| p.slug.as_str()),
                        "productName": product.map(|p| p.name.as_str()),
                        "variantId": item.variant_id,
                        "variantSlug": variant.map(|v| v.slug.as_str()),
                        "variantLabel": variant.map(|v| v.label.as_str()),
                    })
                })
                .collect();
            let cat = cat_by_id.get(&comp.category_id).copied();

            json!({
                "id": comp.id,
                "categoryId": comp.category_id,
                "categorySlug": cat.map(|c| c.slug.as_str()).unwrap_or(""),
                "categoryName": cat.map(|c| c.name.resolve(Locale::En)).unwrap_or(""),
                "shortSlug": comp.short_slug,
                "title": comp.title,
                "titleEn": comp.title.as_ref().map(|t| t.resolve(Locale::En)).unwrap_or(""),
                "isFeatured": comp.is_featured,
                "viewsCount": comp.views_count,
                "items": items_dto,
            })
        })
        .collect();

    let category_options: Vec<_> = categories
        .iter()
        .map(|cat| {
            json!({
                "id": cat.id,
                "slug": cat.slug,
                "nameEn": cat.name.resolve(Locale::En),
            })
        })
        .collect();

    let product_options: Vec<_> = all_products
        .iter()
        .map(|product| {
            let mut variants: Vec<_> = product.variants.iter().collect();
            variants.sort_by_key(|v| (v.sort_order, v.id));
            let variant_dtos: Vec<_> = variants
                .into_iter()
                .map(|v| {
                    json!({
                        "id": v.id,
                        "slug": v.slug,
                        "label": v.label,
                    })
                })
                .collect();
            json!({
                "id": product.id,
                "categoryId": product.category_id,
                "slug": product.slug,
                "name": product.name,
                "status": product.status,
                "variants": variant_dtos,
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Comparisons/Index",
        props! {
            comparisons => comparisons,
            categories => category_options,
            products => product_options,
        },
    ))
}

pub async fn store(Valid(form): Valid<StoreComparisonInput>) -> laravel::Result<Redirect> {
    let items = map_items(form.items);

    resolve_and_upsert_featured(
        &form.category_slug,
        clean_opt(form.short_slug),
        form.title.map(Into::into),
        &items,
        form.is_featured,
    )
    .await
    .map_err(|err| error_on_field("items", err))?;

    inertia::flash("toast", "Comparison saved.")?;

    Ok(redirect!(index))
}

pub async fn update(comparison: Comparison, Valid(form): Valid<UpdateComparisonInput>) -> laravel::Result<Redirect> {
    let current_category = Category::find_or_fail(comparison.category_id).await?;
    let category_slug = clean_opt(form.category_slug).unwrap_or(current_category.slug);
    let short_slug = clean_opt(form.short_slug).or(Some(comparison.short_slug));
    let title = form.title.map(Into::into).or(comparison.title);
    let is_featured = form.is_featured.unwrap_or(comparison.is_featured);

    let items: Vec<ComparisonItemInput> = if form.items.is_empty() {
        let existing: Vec<ComparisonItem> = serde_json::from_value(comparison.items).unwrap_or_default();
        existing
            .into_iter()
            .map(|item| ComparisonItemInput {
                product_id: Some(item.product_id),
                product_slug: None,
                variant_id: item.variant_id,
                variant_slug: None,
            })
            .collect()
    } else {
        map_items(form.items)
    };

    resolve_and_upsert_featured(&category_slug, short_slug, title, &items, is_featured)
        .await
        .map_err(|err| error_on_field("items", err))?;

    inertia::flash("toast", "Comparison updated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(comparison: Comparison) -> laravel::Result<Redirect> {
    comparison.delete().await?;
    inertia::flash("toast", "Comparison deleted.")?;

    Ok(redirect!(index))
}

fn map_items(items: Vec<ComparisonItemFormInput>) -> Vec<ComparisonItemInput> {
    items
        .into_iter()
        .map(|item| ComparisonItemInput {
            product_id: item.product_id,
            product_slug: clean_opt(item.product_slug),
            variant_id: item.variant_id,
            variant_slug: clean_opt(item.variant_slug),
        })
        .collect()
}
