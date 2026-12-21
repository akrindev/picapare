use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{Category, LocalizedText};

#[model]
pub struct Comparison {
    pub id: u64,
    pub category_id: u64,
    pub short_slug: String,
    pub items_hash: String,
    pub items: Value,
    pub title: Option<LocalizedText>,
    #[default]
    pub is_featured: bool,
    #[default]
    pub views_count: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
}

#[factory(Comparison)]
pub struct ComparisonFactory;

impl ComparisonFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Comparison> {
        create!(Comparison {
            category: Category::factory(),
            short_slug: fake.unique().slug(),
            items_hash: fake.unique().alphanumeric(64),
            items: serde_json::json!([]),
        })
    }
}
