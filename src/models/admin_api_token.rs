use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::User;

#[model]
pub struct AdminApiToken {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    #[default]
    pub abilities: Value,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(AdminApiToken)]
pub struct AdminApiTokenFactory;

impl AdminApiTokenFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AdminApiToken> {
        create!(AdminApiToken {
            user: User::factory().admin(),
            name: fake.words(2),
            token_hash: fake.unique().alphanumeric(64),
            abilities: serde_json::json!(["mcp:admin"]),
        })
    }
}
