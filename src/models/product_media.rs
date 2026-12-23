use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{LocalizedText, Product, ProductVariant};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReviewPlatform {
    Youtube,
    Tiktok,
    Instagram,
    Article,
    Other,
}

#[model]
pub struct ProductImage {
    pub id: u64,
    pub product_id: u64,
    pub variant_id: Option<u64>,
    #[default]
    pub storage_disk: String,
    pub path_or_url: String,
    pub source_url: Option<String>,
    pub content_hash: String,
    #[default]
    pub alt_text: LocalizedText,
    #[default]
    pub is_primary: bool,
    #[default]
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub variant: BelongsTo<Option<ProductVariant>>,
}

#[model]
pub struct ProductReview {
    pub id: u64,
    pub product_id: u64,
    pub platform: ReviewPlatform,
    pub url: String,
    pub canonical_url: String,
    pub embed_id: Option<String>,
    pub title: String,
    pub creator_name: Option<String>,
    pub thumbnail_url: Option<String>,
    pub locale: Option<String>,
    #[default]
    pub verdict_summary: LocalizedText,
    #[default]
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}

#[model]
pub struct ProductBenchmark {
    pub id: u64,
    pub product_id: u64,
    pub variant_id: Option<u64>,
    pub suite: String,
    pub metric: String,
    pub score: f64,
    pub unit: Option<String>,
    pub source: String,
    pub tested_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub variant: BelongsTo<Option<ProductVariant>>,
}

#[factory(ProductImage)]
pub struct ProductImageFactory;

impl ProductImageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ProductImage> {
        let content_hash = fake.unique().alphanumeric(32).to_ascii_lowercase();

        create!(ProductImage {
            product: Product::factory(),
            storage_disk: "public",
            path_or_url: format!("products/sample/{content_hash}.webp"),
            content_hash,
        })
    }

    pub fn primary(self) -> Self {
        self.state(|image, _| image.is_primary(true))
    }
}

#[factory(ProductReview)]
pub struct ProductReviewFactory;

impl ProductReviewFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ProductReview> {
        let id = fake.unique().alphanumeric(11);
        let url = format!("https://www.youtube.com/watch?v={id}");

        create!(ProductReview {
            product: Product::factory(),
            platform: ReviewPlatform::Youtube,
            url: url.clone(),
            canonical_url: url,
            embed_id: id,
            title: fake.sentence(),
        })
    }
}

#[factory(ProductBenchmark)]
pub struct ProductBenchmarkFactory;

impl ProductBenchmarkFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ProductBenchmark> {
        create!(ProductBenchmark {
            product: Product::factory(),
            suite: "geekbench6",
            metric: fake.unique().slug(),
            score: fake.float(100.0..=10_000.0),
            source: "official",
        })
    }
}
