use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{LocalizedText, Product, SpecDefinition, SpecGroup};

#[model]
pub struct Category {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub slug: String,
    pub name: LocalizedText,
    #[default]
    pub tagline: LocalizedText,
    #[default]
    pub landing_config: Value,
    #[default]
    pub is_comparable: bool,
    #[default]
    pub scoring_presets: Value,
    #[default]
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub parent: BelongsTo<Option<Category>>,
    #[has_many(foreign_key = "parent_id")]
    pub children: HasMany<Category>,
    #[has_many]
    pub spec_groups: HasMany<SpecGroup>,
    #[has_many]
    pub spec_definitions: HasMany<SpecDefinition>,
    #[has_many]
    pub products: HasMany<Product>,
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        let name = LocalizedText {
            en: Some(fake.words(2)),
            ..Default::default()
        };

        create!(Category {
            slug: fake.unique().slug(),
            name,
        })
    }
}
