use std::collections::BTreeSet;

use laravel::db;
use laravel::model::{create, update};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::models::{Category, Comparison, LocalizedText, Product, ProductVariant};

pub const MIN_COMPARISON_ITEMS: usize = 2;
pub const MAX_COMPARISON_ITEMS: usize = 10;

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

pub async fn resolve_items(
    category_id: u64,
    raw_items: &[ComparisonItemInput],
) -> laravel::Result<Vec<ComparisonItem>> {
    let mut resolved = Vec::with_capacity(raw_items.len());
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

        if product.category_id != category_id {
            return Err(laravel::Error::msg(format!(
                "product `{}` does not belong to category `{category_id}`",
                product.slug
            )));
        }

        let variant_id = if let Some(vid) = raw.variant_id {
            let exists = ProductVariant::query()
                .filter(ProductVariant::id.eq(vid) & ProductVariant::product_id.eq(product.id))
                .exists()
                .await?;
            if !exists {
                return Err(laravel::Error::msg(format!(
                    "variant id `{vid}` does not belong to product `{}`",
                    product.slug
                )));
            }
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

        resolved.push(ComparisonItem {
            product_id: product.id,
            variant_id,
        });
    }

    Ok(resolved)
}

pub async fn upsert_featured(input: UpsertFeaturedComparisonInput) -> laravel::Result<Comparison> {
    let category_slug = input.category_slug.trim();
    if category_slug.is_empty() {
        return Err(laravel::Error::msg("category_slug is required"));
    }

    if !(MIN_COMPARISON_ITEMS..=MAX_COMPARISON_ITEMS).contains(&input.items.len()) {
        return Err(laravel::Error::msg(format!(
            "comparison must contain between {MIN_COMPARISON_ITEMS} and {MAX_COMPARISON_ITEMS} items"
        )));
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
                "product `{}` does not belong to category `{category_slug}`",
                product.slug
            )));
        }

        if let Some(vid) = item.variant_id {
            let exists = ProductVariant::query()
                .filter(ProductVariant::id.eq(vid) & ProductVariant::product_id.eq(product.id))
                .exists()
                .await?;
            if !exists {
                return Err(laravel::Error::msg(format!(
                    "variant id `{vid}` does not belong to product `{}`",
                    product.slug
                )));
            }
        }
    }

    let items_hash = compute_items_hash(category.id, &input.items);
    let requested_slug = input
        .short_slug
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let serialized_items = serde_json::to_value(&input.items)
        .map_err(|err| laravel::Error::msg(format!("failed to serialize comparison items: {err}")))?;

    db::transaction(async |_| {
        let existing_by_hash = Comparison::query()
            .filter(Comparison::items_hash.eq(&items_hash))
            .first()
            .await?;

        let existing = match existing_by_hash {
            Some(row) => Some(row),
            None => match &requested_slug {
                Some(slug) => {
                    Comparison::query()
                        .filter(Comparison::short_slug.eq(slug))
                        .first()
                        .await?
                }
                None => None,
            },
        };

        if let Some(mut row) = existing {
            let next_slug = requested_slug.clone().unwrap_or_else(|| row.short_slug.clone());
            let next_title = input.title.clone().or_else(|| row.title.clone());
            update!(row {
                category_id: category.id,
                short_slug: next_slug,
                items_hash: &items_hash,
                items: serialized_items,
                title: next_title,
                is_featured: input.is_featured,
            })
            .await?;
            return Ok(row);
        }

        let short_slug = requested_slug.unwrap_or_else(|| format!("cmp-{}", &items_hash[..10]));
        create!(Comparison {
            category_id: category.id,
            short_slug,
            items_hash,
            items: serialized_items,
            title: input.title,
            is_featured: input.is_featured,
        })
        .await
    })
    .await
}
