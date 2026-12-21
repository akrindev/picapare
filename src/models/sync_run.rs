use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Product;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SyncStatus {
    #[default]
    Running,
    Succeeded,
    Partial,
    Failed,
}

#[model]
pub struct ProductExternalRef {
    pub id: u64,
    pub product_id: u64,
    pub source_name: String,
    pub external_id: String,
    pub source_hash: String,
    pub last_synced_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}

#[model]
pub struct SyncRun {
    pub id: u64,
    pub connector: String,
    #[default]
    pub status: SyncStatus,
    pub started_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    #[default]
    pub items_processed: i32,
    #[default]
    pub items_created: i32,
    #[default]
    pub items_updated: i32,
    #[default]
    pub items_skipped: i32,
    pub error_summary: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(ProductExternalRef)]
pub struct ProductExternalRefFactory;

impl ProductExternalRefFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ProductExternalRef> {
        create!(ProductExternalRef {
            product: Product::factory(),
            source_name: "eprel",
            external_id: fake.unique().alphanumeric(12),
            source_hash: fake.alphanumeric(64),
            last_synced_at: laravel::now(),
        })
    }
}

#[factory(SyncRun)]
pub struct SyncRunFactory;

impl SyncRunFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<SyncRun> {
        create!(SyncRun {
            connector: "eprel",
            started_at: laravel::now(),
        })
    }
}
