use laravel::db::{self, col, values};
use laravel::model::{create, update};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::models::{Currency, Product, ProductVariant, VariantRegionalPrice};

fn default_price_source() -> String {
    "manual".to_owned()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VariantRegionalPriceInput {
    pub currency: Currency,
    pub amount_minor: i64,
    #[serde(default = "default_price_source")]
    pub source: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct VariantInput {
    pub slug: String,
    pub label: String,
    #[serde(default)]
    pub sku: Option<String>,
    #[serde(default)]
    pub gtin: Option<String>,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default)]
    pub base_price_usd_cents: i64,
    #[serde(default)]
    pub spec_overrides: Value,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub regional_prices: Vec<VariantRegionalPriceInput>,
}

#[derive(Clone, Debug, Default)]
pub struct UpdateVariantByIdInput {
    pub slug: Option<String>,
    pub label: Option<String>,
    pub sku: Option<Option<String>>,
    pub gtin: Option<Option<String>>,
    pub is_default: Option<bool>,
    pub base_price_usd_cents: Option<i64>,
    pub spec_overrides: Option<Value>,
    pub sort_order: Option<i32>,
    pub regional_prices: Option<Vec<VariantRegionalPriceInput>>,
}

pub fn effective_specs(base_specs: &Value, overrides: &Value) -> Value {
    deep_merge(base_specs, overrides)
}

fn deep_merge(base: &Value, overrides: &Value) -> Value {
    let mut merged = match base {
        Value::Object(map) => map.clone(),
        _ => Map::new(),
    };

    if let Value::Object(override_map) = overrides {
        for (key, value) in override_map {
            let next = match (merged.get(key), value) {
                (Some(existing @ Value::Object(_)), incoming @ Value::Object(_)) => deep_merge(existing, incoming),
                _ => value.clone(),
            };
            merged.insert(key.clone(), next);
        }
    }

    Value::Object(merged)
}

pub async fn upsert_variant(product: &Product, input: VariantInput) -> laravel::Result<ProductVariant> {
    let slug = input.slug.trim();
    let label = input.label.trim();
    if slug.is_empty() {
        return Err(laravel::Error::msg("variant slug cannot be empty"));
    }
    if label.is_empty() {
        return Err(laravel::Error::msg("variant label cannot be empty"));
    }
    if input.base_price_usd_cents < 0 {
        return Err(laravel::Error::msg("variant base_price_usd_cents cannot be negative"));
    }

    let spec_overrides = if input.spec_overrides.is_null() {
        json!({})
    } else if input.spec_overrides.is_object() {
        input.spec_overrides
    } else {
        return Err(laravel::Error::msg("variant spec_overrides must be a JSON object"));
    };

    db::transaction(async |_| {
        let existing = ProductVariant::query()
            .filter(ProductVariant::product_id.eq(product.id) & ProductVariant::slug.eq(slug))
            .first()
            .await?;

        if input.is_default {
            let mut query =
                db::table("product_variants").filter(col("product_id").eq(product.id) & col("is_default").eq(true));
            if let Some(ref variant) = existing {
                query = query.filter(col("id").ne(variant.id));
            }
            query.update(values! { is_default: false }).await?;
        }

        let variant = if let Some(mut variant) = existing {
            update!(variant {
                label,
                sku: input.sku,
                gtin: input.gtin,
                is_default: input.is_default,
                base_price_usd_cents: input.base_price_usd_cents,
                spec_overrides,
                sort_order: input.sort_order,
            })
            .await?;
            variant
        } else {
            create!(ProductVariant {
                product_id: product.id,
                slug,
                label,
                sku: input.sku,
                gtin: input.gtin,
                is_default: input.is_default,
                base_price_usd_cents: input.base_price_usd_cents,
                spec_overrides,
                sort_order: input.sort_order,
            })
            .await?
        };

        upsert_regional_prices(variant.id, input.regional_prices, false).await?;

        Ok(variant)
    })
    .await
}

pub async fn update_variant_by_id(
    product: &Product,
    variant_id: u64,
    input: UpdateVariantByIdInput,
) -> laravel::Result<ProductVariant> {
    db::transaction(async |_| {
        let mut variant = ProductVariant::query()
            .filter(ProductVariant::id.eq(variant_id) & ProductVariant::product_id.eq(product.id))
            .first_or_fail()
            .await?;

        let next_slug = match input.slug {
            Some(raw) => {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    return Err(laravel::Error::msg("variant slug cannot be empty"));
                }
                trimmed.to_owned()
            }
            None => variant.slug.clone(),
        };

        let next_label = match input.label {
            Some(raw) => {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    return Err(laravel::Error::msg("variant label cannot be empty"));
                }
                trimmed.to_owned()
            }
            None => variant.label.clone(),
        };

        let next_price = input.base_price_usd_cents.unwrap_or(variant.base_price_usd_cents);
        if next_price < 0 {
            return Err(laravel::Error::msg("variant base_price_usd_cents cannot be negative"));
        }

        let next_overrides = match input.spec_overrides {
            Some(Value::Null) => json!({}),
            Some(value) if value.is_object() => value,
            Some(_) => return Err(laravel::Error::msg("variant spec_overrides must be a JSON object")),
            None => variant.spec_overrides.clone(),
        };

        if next_slug != variant.slug {
            let exists = ProductVariant::query()
                .filter(
                    ProductVariant::product_id.eq(product.id)
                        & ProductVariant::slug.eq(&next_slug)
                        & ProductVariant::id.ne(variant.id),
                )
                .exists()
                .await?;
            if exists {
                return Err(laravel::Error::msg("Variant slug already exists for this product."));
            }
        }

        let next_gtin = match input.gtin {
            Some(value) => value.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()),
            None => variant.gtin.clone(),
        };
        if let Some(ref gtin_val) = next_gtin
            && variant.gtin.as_deref() != Some(gtin_val.as_str())
        {
            let gtin_exists = ProductVariant::query()
                .filter(ProductVariant::gtin.eq(gtin_val) & ProductVariant::id.ne(variant.id))
                .exists()
                .await?;
            if gtin_exists {
                return Err(laravel::Error::msg(
                    "Variant GTIN is already assigned to another variant.",
                ));
            }
        }

        let next_sku = match input.sku {
            Some(value) => value.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()),
            None => variant.sku.clone(),
        };
        let next_is_default = input.is_default.unwrap_or(variant.is_default);
        let next_sort_order = input.sort_order.unwrap_or(variant.sort_order);

        if next_is_default {
            db::table("product_variants")
                .filter(col("product_id").eq(product.id) & col("is_default").eq(true) & col("id").ne(variant.id))
                .update(values! { is_default: false })
                .await?;
        }

        update!(variant {
            slug: next_slug,
            label: next_label,
            sku: next_sku,
            gtin: next_gtin,
            is_default: next_is_default,
            base_price_usd_cents: next_price,
            spec_overrides: next_overrides,
            sort_order: next_sort_order,
        })
        .await?;

        if let Some(regional_prices) = input.regional_prices {
            upsert_regional_prices(variant.id, regional_prices, true).await?;
        }

        Ok(variant)
    })
    .await
}

async fn upsert_regional_prices(
    variant_id: u64,
    prices: Vec<VariantRegionalPriceInput>,
    replace_missing: bool,
) -> laravel::Result<()> {
    if replace_missing {
        let kept_currencies: Vec<Currency> = prices.iter().map(|price| price.currency).collect();
        let existing_rows = VariantRegionalPrice::query()
            .filter(VariantRegionalPrice::variant_id.eq(variant_id))
            .get()
            .await?;
        for row in existing_rows {
            if !kept_currencies.contains(&row.currency) {
                row.delete().await?;
            }
        }
    }

    let now = laravel::now();
    for price in prices {
        if price.amount_minor < 0 {
            return Err(laravel::Error::msg(format!(
                "regional price for `{}` cannot be negative",
                price.currency.as_str()
            )));
        }

        let source = if price.source.trim().is_empty() {
            default_price_source()
        } else {
            price.source.trim().to_owned()
        };

        let existing_price = VariantRegionalPrice::query()
            .filter(VariantRegionalPrice::variant_id.eq(variant_id) & VariantRegionalPrice::currency.eq(price.currency))
            .first()
            .await?;

        if let Some(mut row) = existing_price {
            update!(row {
                amount_minor: price.amount_minor,
                source,
                updated_at: now.clone(),
            })
            .await?;
        } else {
            create!(VariantRegionalPrice {
                variant_id,
                currency: price.currency,
                amount_minor: price.amount_minor,
                source,
                updated_at: now.clone(),
            })
            .await?;
        }
    }

    Ok(())
}
