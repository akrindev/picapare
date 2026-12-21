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

        let now = laravel::now();
        for price in input.regional_prices {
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
                .filter(
                    VariantRegionalPrice::variant_id.eq(variant.id) & VariantRegionalPrice::currency.eq(price.currency),
                )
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
                    variant_id: variant.id,
                    currency: price.currency,
                    amount_minor: price.amount_minor,
                    source,
                    updated_at: now.clone(),
                })
                .await?;
            }
        }

        Ok(variant)
    })
    .await
}
