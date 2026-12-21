use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{Category, LocalizedText};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SpecDataType {
    Number,
    Integer,
    Boolean,
    String,
    Enum,
    MultiEnum,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SpecPolarity {
    HigherBetter,
    LowerBetter,
    EnumRank,
    BooleanYes,
    InfoOnly,
}

#[model]
pub struct SpecGroup {
    pub id: u64,
    pub category_id: u64,
    pub slug: String,
    pub name: LocalizedText,
    #[default]
    pub score_weight: f64,
    #[default]
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[has_many]
    pub definitions: HasMany<SpecDefinition>,
}

#[model]
pub struct SpecDefinition {
    pub id: u64,
    pub category_id: u64,
    pub spec_group_id: u64,
    pub key: String,
    pub label: LocalizedText,
    #[default]
    pub tooltip: LocalizedText,
    pub data_type: SpecDataType,
    pub unit: Option<String>,
    pub polarity: SpecPolarity,
    #[default]
    pub enum_rank_map: Value,
    #[default]
    pub scoring_weight: f64,
    #[default]
    pub norm_config: Value,
    #[default]
    pub is_key_spec: bool,
    #[default]
    pub is_chartable: bool,
    #[default]
    pub is_filterable: bool,
    #[default]
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[belongs_to]
    pub spec_group: BelongsTo<SpecGroup>,
}

#[factory(SpecGroup)]
pub struct SpecGroupFactory;

impl SpecGroupFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<SpecGroup> {
        let name = LocalizedText {
            en: Some(fake.words(2)),
            ..Default::default()
        };

        create!(SpecGroup {
            category: Category::factory(),
            slug: fake.unique().slug(),
            name,
        })
    }
}

#[factory(SpecDefinition)]
pub struct SpecDefinitionFactory;

impl SpecDefinitionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<SpecDefinition> {
        let label = LocalizedText {
            en: Some(fake.words(2)),
            ..Default::default()
        };

        create!(SpecDefinition {
            category: Category::factory(),
            spec_group: SpecGroup::factory(),
            key: fake.unique().slug(),
            label,
            data_type: SpecDataType::Number,
            polarity: SpecPolarity::HigherBetter,
        })
    }
}
