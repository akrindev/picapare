use std::collections::BTreeSet;

use laravel::db;
use laravel::model::{create, update};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::models::{Category, Comparison, LocalizedText, Product, ProductStatus, ProductVariant};

pub const MIN_COMPARISON_ITEMS: usize = 2;
pub const MAX_COMPARISON_ITEMS: usize = 10;

#[derive(Debug, thiserror::Error, laravel::errors::Status)]
#[error("{0}")]
#[status(422)]
pub struct ComparisonInputError(pub String);

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ComparisonItem {
    pub product_id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<u64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ComparisonItemInput {
    #[serde(default)]
    pub product_id: Option<u64>,
    #[serde(default)]
    pub product_slug: Option<String>,
    #[serde(default)]
    pub variant_id: Option<u64>,
    #[serde(default)]
    pub variant_slug: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UpsertFeaturedComparisonInput {
    pub category_slug: String,
    #[serde(default)]
    pub short_slug: Option<String>,
    #[serde(default)]
    pub title: Option<LocalizedText>,
    pub items: Vec<ComparisonItem>,
    #[serde(default = "default_true")]
    pub is_featured: bool,
}

pub fn compute_items_hash(category_id: u64, items: &[ComparisonItem]) -> String {
    let mut keys: Vec<(u64, u64)> = items
        .iter()
        .map(|item| (item.product_id, item.variant_id.unwrap_or(0)))
        .collect();
    keys.sort_unstable();

    let joined = keys
        .into_iter()
        .map(|(pid, vid)| format!("{pid}:{vid}"))
        .collect::<Vec<_>>()
        .join(",");
    let canonical = format!("{category_id}:{joined}");
    hex::encode(Sha256::digest(canonical.as_bytes()))
}

pub async fn resolve_and_upsert_featured(
    category_slug: &str,
    short_slug: Option<String>,
    title: Option<LocalizedText>,
    raw_items: &[ComparisonItemInput],
    is_featured: bool,
) -> laravel::Result<Comparison> {
    let category = load_comparable_category(category_slug).await?;
    let items = resolve_items_for_category(&category, raw_items).await?;

    save_comparison(category.id, &items, short_slug, title, is_featured).await
}

pub async fn update_featured_by_id(
    comparison_id: u64,
    category_slug: Option<&str>,
    short_slug: Option<String>,
    title: Option<Option<LocalizedText>>,
    raw_items: Option<&[ComparisonItemInput]>,
    is_featured: Option<bool>,
) -> laravel::Result<Comparison> {
    db::transaction(async |_| {
        let mut row = Comparison::find_or_fail(comparison_id).await?;
        let category = match category_slug.map(str::trim).filter(|s| !s.is_empty()) {
            Some(slug) => load_comparable_category(slug).await?,
            None => {
                let current = Category::find_or_fail(row.category_id).await?;
                if !current.is_comparable {
                    return Err(laravel::Error::msg(format!(
                        "category `{}` is not a comparable leaf category",
                        current.slug
                    )));
                }
                current
            }
        };

        let resolved_items = match raw_items {
            Some(raw) => resolve_items_for_category(&category, raw).await?,
            None => {
                let existing: Vec<ComparisonItem> = serde_json::from_value(row.items.clone()).unwrap_or_default();
                let mapped: Vec<ComparisonItemInput> = existing
                    .into_iter()
                    .map(|item| ComparisonItemInput {
                        product_id: Some(item.product_id),
                        product_slug: None,
                        variant_id: item.variant_id,
                        variant_slug: None,
                    })
                    .collect();
                resolve_items_for_category(&category, &mapped).await?
            }
        };

        let items_hash = compute_items_hash(category.id, &resolved_items);
        let hash_conflict = Comparison::query()
            .filter(Comparison::items_hash.eq(&items_hash) & Comparison::id.ne(row.id))
            .exists()
            .await?;
        if hash_conflict {
            return Err(laravel::Error::msg(
                "Another comparison already exists for these items.",
            ));
        }

        let next_slug = short_slug
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| row.short_slug.clone());
        if next_slug != row.short_slug {
            let slug_conflict = Comparison::query()
                .filter(Comparison::short_slug.eq(&next_slug) & Comparison::id.ne(row.id))
                .exists()
                .await?;
            if slug_conflict {
                return Err(laravel::Error::msg(format!(
                    "short_slug `{next_slug}` is already assigned to another comparison"
                )));
            }
        }

        let next_title = match title {
            Some(value) => value,
            None => row.title.clone(),
        };
        let next_featured = is_featured.unwrap_or(row.is_featured);
        let serialized_items = serde_json::to_value(&resolved_items)
            .map_err(|err| laravel::Error::msg(format!("failed to serialize comparison items: {err}")))?;

        update!(row {
            category_id: category.id,
            short_slug: next_slug,
            items_hash,
            items: serialized_items,
            title: next_title,
            is_featured: next_featured,
        })
        .await?;

        Ok(row)
    })
    .await
}

async fn resolve_items_for_category(
    category: &Category,
    raw_items: &[ComparisonItemInput],
) -> laravel::Result<Vec<ComparisonItem>> {
    validate_item_count(raw_items.len())?;

    let mut items = Vec::with_capacity(raw_items.len());
    let mut seen_products = BTreeSet::new();
    for raw in raw_items {
        let product = if let Some(pid) = raw.product_id {
            Product::find(pid)
                .await?
                .ok_or_else(|| laravel::Error::msg(format!("unknown product id `{pid}`")))?
        } else if let Some(slug) = raw.product_slug.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Product::query()
                .filter(Product::slug.eq(slug))
                .first()
                .await?
                .ok_or_else(|| laravel::Error::msg(format!("unknown product slug `{slug}`")))?
        } else {
            return Err(laravel::Error::msg(
                "each comparison item requires product_id or product_slug",
            ));
        };

        if product.category_id != category.id {
            return Err(laravel::Error::msg(format!(
                "product `{}` does not belong to category `{}`",
                product.slug, category.slug
            )));
        }

        if !seen_products.insert(product.id) {
            return Err(laravel::Error::msg(format!(
                "duplicate product id `{}` in comparison items",
                product.id
            )));
        }

        let variant_id = if let Some(vid) = raw.variant_id {
            ensure_variant_belongs(vid, &product).await?;
            Some(vid)
        } else if let Some(vslug) = raw.variant_slug.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let variant = ProductVariant::query()
                .filter(ProductVariant::product_id.eq(product.id) & ProductVariant::slug.eq(vslug))
                .first()
                .await?
                .ok_or_else(|| {
                    laravel::Error::msg(format!("unknown variant `{vslug}` for product `{}`", product.slug))
                })?;
            Some(variant.id)
        } else {
            None
        };

        items.push(ComparisonItem {
            product_id: product.id,
            variant_id,
        });
    }

    Ok(items)
}

pub async fn find_or_create_shared(
    category_slug: &str,
    title: Option<LocalizedText>,
    raw_items: &[ComparisonItemInput],
) -> laravel::Result<Comparison> {
    if raw_items.len() > MAX_COMPARISON_ITEMS * 2 {
        return Err(ComparisonInputError(format!(
            "too many comparison items supplied (maximum {})",
            MAX_COMPARISON_ITEMS * 2
        ))
        .into());
    }
    if raw_items.len() < MIN_COMPARISON_ITEMS {
        return Err(ComparisonInputError(format!(
            "comparison must contain between {MIN_COMPARISON_ITEMS} and {MAX_COMPARISON_ITEMS} items"
        ))
        .into());
    }

    let category = load_comparable_category(category_slug)
        .await
        .map_err(|err| ComparisonInputError(err.to_string()))?;

    let mut items = Vec::new();
    let mut seen_products = BTreeSet::new();
    for raw in raw_items {
        let product = if let Some(pid) = raw.product_id {
            Product::query()
                .filter(Product::id.eq(pid) & Product::status.eq(ProductStatus::Published))
                .first()
                .await?
                .ok_or_else(|| ComparisonInputError(format!("unknown published product id `{pid}`")))?
        } else if let Some(slug) = raw.product_slug.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Product::query()
                .filter(Product::slug.eq(slug) & Product::status.eq(ProductStatus::Published))
                .first()
                .await?
                .ok_or_else(|| ComparisonInputError(format!("unknown published product slug `{slug}`")))?
        } else {
            return Err(
                ComparisonInputError("each comparison item requires product_id or product_slug".to_owned()).into(),
            );
        };

        if product.category_id != category.id {
            return Err(ComparisonInputError(format!(
                "product `{}` does not belong to category `{}`",
                product.slug, category.slug
            ))
            .into());
        }

        if !seen_products.insert(product.id) {
            continue;
        }

        let variant_id = if let Some(vid) = raw.variant_id {
            ensure_variant_belongs(vid, &product)
                .await
                .map_err(|err| ComparisonInputError(err.to_string()))?;
            Some(vid)
        } else if let Some(vslug) = raw.variant_slug.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let variant = ProductVariant::query()
                .filter(ProductVariant::product_id.eq(product.id) & ProductVariant::slug.eq(vslug))
                .first()
                .await?
                .ok_or_else(|| {
                    ComparisonInputError(format!("unknown variant `{vslug}` for product `{}`", product.slug))
                })?;
            Some(variant.id)
        } else {
            None
        };

        items.push(ComparisonItem {
            product_id: product.id,
            variant_id,
        });
    }

    validate_item_count(items.len()).map_err(|err| ComparisonInputError(err.to_string()))?;

    let items_hash = compute_items_hash(category.id, &items);
    let serialized_items = serde_json::to_value(&items)
        .map_err(|err| laravel::Error::msg(format!("failed to serialize comparison items: {err}")))?;

    db::transaction(async |_| {
        if let Some(existing) = Comparison::query()
            .filter(Comparison::items_hash.eq(&items_hash))
            .first()
            .await?
        {
            return Ok(existing);
        }

        let short_slug = format!("cmp-{}", &items_hash[..10]);
        create!(Comparison {
            category_id: category.id,
            short_slug,
            items_hash,
            items: serialized_items,
            title,
            is_featured: false,
        })
        .await
    })
    .await
}

pub async fn upsert_featured(input: UpsertFeaturedComparisonInput) -> laravel::Result<Comparison> {
    let category = load_comparable_category(&input.category_slug).await?;
    validate_item_count(input.items.len())?;

    let mut seen_products = BTreeSet::new();
    for item in &input.items {
        if !seen_products.insert(item.product_id) {
            return Err(laravel::Error::msg(format!(
                "duplicate product id `{}` in comparison items",
                item.product_id
            )));
        }

        let product = Product::find(item.product_id)
            .await?
            .ok_or_else(|| laravel::Error::msg(format!("unknown product id `{}`", item.product_id)))?;
        if product.category_id != category.id {
            return Err(laravel::Error::msg(format!(
                "product `{}` does not belong to category `{}`",
                product.slug, category.slug
            )));
        }

        if let Some(vid) = item.variant_id {
            ensure_variant_belongs(vid, &product).await?;
        }
    }

    save_comparison(
        category.id,
        &input.items,
        input.short_slug,
        input.title,
        input.is_featured,
    )
    .await
}

async fn load_comparable_category(raw_slug: &str) -> laravel::Result<Category> {
    let category_slug = raw_slug.trim();
    if category_slug.is_empty() {
        return Err(laravel::Error::msg("category_slug is required"));
    }

    let category = Category::query()
        .filter(Category::slug.eq(category_slug))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("unknown category `{category_slug}`")))?;

    if !category.is_comparable {
        return Err(laravel::Error::msg(format!(
            "category `{category_slug}` is not a comparable leaf category"
        )));
    }

    Ok(category)
}

fn validate_item_count(len: usize) -> laravel::Result<()> {
    if !(MIN_COMPARISON_ITEMS..=MAX_COMPARISON_ITEMS).contains(&len) {
        return Err(laravel::Error::msg(format!(
            "comparison must contain between {MIN_COMPARISON_ITEMS} and {MAX_COMPARISON_ITEMS} items"
        )));
    }
    Ok(())
}

async fn ensure_variant_belongs(variant_id: u64, product: &Product) -> laravel::Result<()> {
    let exists = ProductVariant::query()
        .filter(ProductVariant::id.eq(variant_id) & ProductVariant::product_id.eq(product.id))
        .exists()
        .await?;
    if !exists {
        return Err(laravel::Error::msg(format!(
            "variant id `{variant_id}` does not belong to product `{}`",
            product.slug
        )));
    }
    Ok(())
}

async fn save_comparison(
    category_id: u64,
    items: &[ComparisonItem],
    short_slug: Option<String>,
    title: Option<LocalizedText>,
    is_featured: bool,
) -> laravel::Result<Comparison> {
    let items_hash = compute_items_hash(category_id, items);
    let requested_slug = short_slug
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let serialized_items = serde_json::to_value(items)
        .map_err(|err| laravel::Error::msg(format!("failed to serialize comparison items: {err}")))?;

    db::transaction(async |_| {
        let existing_by_hash = Comparison::query()
            .filter(Comparison::items_hash.eq(&items_hash))
            .first()
            .await?;

        let existing_by_slug = match &requested_slug {
            Some(slug) => {
                Comparison::query()
                    .filter(Comparison::short_slug.eq(slug))
                    .first()
                    .await?
            }
            None => None,
        };

        if let (Some(hash_row), Some(slug_row)) = (&existing_by_hash, &existing_by_slug)
            && hash_row.id != slug_row.id
        {
            let slug = requested_slug.as_deref().unwrap_or("");
            return Err(laravel::Error::msg(format!(
                "short_slug `{slug}` is already assigned to another comparison"
            )));
        }

        if let Some(mut row) = existing_by_hash.or(existing_by_slug) {
            let next_slug = requested_slug.clone().unwrap_or_else(|| row.short_slug.clone());
            let next_title = title.clone().or_else(|| row.title.clone());
            update!(row {
                category_id,
                short_slug: next_slug,
                items_hash: &items_hash,
                items: serialized_items,
                title: next_title,
                is_featured,
            })
            .await?;
            return Ok(row);
        }

        let short_slug = requested_slug.unwrap_or_else(|| format!("cmp-{}", &items_hash[..10]));
        create!(Comparison {
            category_id,
            short_slug,
            items_hash,
            items: serialized_items,
            title,
            is_featured,
        })
        .await
    })
    .await
}
