use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::Value;

use crate::actions::scoring::recompute_category_scores;
use crate::actions::variants::{
    UpdateVariantByIdInput, VariantInput, VariantRegionalPriceInput, update_variant_by_id, upsert_variant,
};
use crate::http::handlers::admin::{clean_opt, error_on_field, parse_json_object, products};
use crate::models::{AdminPolicy, Currency, Product, ProductVariant};

#[laravel::input]
pub struct RegionalPriceFormInput {
    pub currency: Currency,
    #[validate(min_value(0))]
    pub amount_minor: i64,
    #[serde(default)]
    pub source: Option<String>,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct StoreVariantInput {
    #[validate(required, max_length(160))]
    pub slug: String,
    #[validate(required, max_length(200))]
    pub label: String,
    #[validate(max_length(120))]
    pub sku: Option<String>,
    #[validate(max_length(64))]
    pub gtin: Option<String>,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default)]
    #[validate(min_value(0))]
    pub base_price_usd_cents: i64,
    #[serde(default)]
    pub spec_overrides: Value,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub regional_prices: Vec<RegionalPriceFormInput>,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct UpdateVariantInput {
    #[validate(max_length(160))]
    pub slug: Option<String>,
    #[validate(max_length(200))]
    pub label: Option<String>,
    #[serde(default)]
    pub sku: Sometimes<Option<String>>,
    #[serde(default)]
    pub gtin: Sometimes<Option<String>>,
    pub is_default: Option<bool>,
    #[validate(min_value(0))]
    pub base_price_usd_cents: Option<i64>,
    pub spec_overrides: Option<Value>,
    pub sort_order: Option<i32>,
    #[serde(default)]
    pub regional_prices: Sometimes<Vec<RegionalPriceFormInput>>,
}

pub async fn store(product: Product, Valid(form): Valid<StoreVariantInput>) -> laravel::Result<Redirect> {
    let spec_overrides = parse_json_object(form.spec_overrides, "spec_overrides")?;
    let regional_prices = map_regional_prices(form.regional_prices);

    upsert_variant(
        &product,
        VariantInput {
            slug: form.slug,
            label: form.label,
            sku: clean_opt(form.sku),
            gtin: clean_opt(form.gtin),
            is_default: form.is_default,
            base_price_usd_cents: form.base_price_usd_cents,
            spec_overrides,
            sort_order: form.sort_order,
            regional_prices,
        },
    )
    .await
    .map_err(|err| error_on_field("slug", err))?;

    recompute_category_scores(product.category_id).await?;
    inertia::flash("toast", "Variant saved.")?;

    Ok(redirect!(products::edit, &product))
}

pub async fn update(
    product: Product,
    variant: ProductVariant,
    Valid(form): Valid<UpdateVariantInput>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(variant.product_id == product.id, 404)?;

    let spec_overrides = match form.spec_overrides {
        Some(raw) => Some(parse_json_object(raw, "spec_overrides")?),
        None => None,
    };

    let sku = match form.sku {
        Sometimes::Missing => None,
        Sometimes::Present(value) => Some(clean_opt(value)),
    };
    let gtin = match form.gtin {
        Sometimes::Missing => None,
        Sometimes::Present(value) => Some(clean_opt(value)),
    };

    let regional_prices = match form.regional_prices {
        Sometimes::Missing => None,
        Sometimes::Present(prices) => Some(map_regional_prices(prices)),
    };

    update_variant_by_id(
        &product,
        variant.id,
        UpdateVariantByIdInput {
            slug: clean_opt(form.slug),
            label: clean_opt(form.label),
            sku,
            gtin,
            is_default: form.is_default,
            base_price_usd_cents: form.base_price_usd_cents,
            spec_overrides,
            sort_order: form.sort_order,
            regional_prices,
        },
    )
    .await
    .map_err(|err| error_on_field("slug", err))?;

    recompute_category_scores(product.category_id).await?;
    inertia::flash("toast", "Variant updated.")?;

    Ok(redirect!(products::edit, &product))
}

pub async fn destroy(product: Product, variant: ProductVariant) -> laravel::Result<Redirect> {
    laravel::abort_unless(variant.product_id == product.id, 404)?;

    variant.delete().await?;
    recompute_category_scores(product.category_id).await?;
    inertia::flash("toast", "Variant deleted.")?;

    Ok(redirect!(products::edit, &product))
}

fn map_regional_prices(prices: Vec<RegionalPriceFormInput>) -> Vec<VariantRegionalPriceInput> {
    prices
        .into_iter()
        .map(|price| VariantRegionalPriceInput {
            currency: price.currency,
            amount_minor: price.amount_minor,
            source: clean_opt(price.source).unwrap_or_else(|| "manual".to_owned()),
        })
        .collect()
}
