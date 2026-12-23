use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{
    Brand, Category, Currency, LocalizedText, ProductBenchmark, ProductExternalRef, ProductImage, ProductReview,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ProductStatus {
    #[default]
    Draft,
    Published,
    Archived,
}

#[model]
pub struct Product {
    pub id: u64,
    pub category_id: u64,
    pub brand_id: u64,
    pub slug: String,
    pub canonical_key: String,
    pub gtin: Option<String>,
    pub model_code: String,
    pub name: String,
    #[default]
    pub summary: LocalizedText,
    pub release_date: Option<Date>,
    #[default]
    pub status: ProductStatus,
    #[default]
    pub base_specs: Value,
    #[default]
    pub spec_provenance: Value,
    #[default]
    pub locked_fields: Value,
    #[default]
    pub computed_scores: Value,
    #[default]
    pub data_completeness: f64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[belongs_to]
    pub brand: BelongsTo<Brand>,
    #[has_many]
    pub variants: HasMany<ProductVariant>,
    #[has_many]
    pub images: HasMany<ProductImage>,
    #[has_many]
    pub reviews: HasMany<ProductReview>,
    #[has_many]
    pub benchmarks: HasMany<ProductBenchmark>,
    #[has_many]
    pub external_refs: HasMany<ProductExternalRef>,
}

#[model]
pub struct ProductVariant {
    pub id: u64,
    pub product_id: u64,
    pub slug: String,
    pub label: String,
    pub sku: Option<String>,
    pub gtin: Option<String>,
    #[default]
    pub is_default: bool,
    #[default]
    pub base_price_usd_cents: i64,
    #[default]
    pub spec_overrides: Value,
    #[default]
    pub computed_scores: Value,
    #[default]
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[has_many(foreign_key = "variant_id")]
    pub regional_prices: HasMany<VariantRegionalPrice>,
    #[has_many(foreign_key = "variant_id")]
    pub images: HasMany<ProductImage>,
    #[has_many(foreign_key = "variant_id")]
    pub benchmarks: HasMany<ProductBenchmark>,
}

#[model]
pub struct VariantRegionalPrice {
    pub id: u64,
    pub variant_id: u64,
    pub currency: Currency,
    pub amount_minor: i64,
    #[default]
    pub source: String,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to]
    pub variant: BelongsTo<ProductVariant>,
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        let model_code = fake.unique().alphanumeric(8).to_ascii_uppercase();
        let slug = fake.unique().slug();

        create!(Product {
            category: Category::factory(),
            brand: Brand::factory(),
            slug: slug.clone(),
            canonical_key: format!("brand:{model_code}"),
            model_code,
            name: fake.words(3),
        })
    }

    pub fn published(self) -> Self {
        self.state(|product, _| product.status(ProductStatus::Published))
    }
}

#[factory(ProductVariant)]
pub struct ProductVariantFactory;

impl ProductVariantFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ProductVariant> {
        create!(ProductVariant {
            product: Product::factory(),
            slug: fake.unique().slug(),
            label: fake.words(2),
            base_price_usd_cents: 49_900,
        })
    }

    pub fn default_variant(self) -> Self {
        self.state(|variant, _| variant.is_default(true))
    }
}

#[factory(VariantRegionalPrice)]
pub struct VariantRegionalPriceFactory;

impl VariantRegionalPriceFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<VariantRegionalPrice> {
        create!(VariantRegionalPrice {
            variant: ProductVariant::factory(),
            currency: Currency::Usd,
            amount_minor: fake.number(10_000..=200_000),
        })
    }
}
