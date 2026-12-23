use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Product;

#[model]
pub struct Brand {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub logo_url: Option<String>,
    pub website_url: Option<String>,
    pub country_code: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub products: HasMany<Product>,
}

#[factory(Brand)]
pub struct BrandFactory;

impl BrandFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Brand> {
        create!(Brand {
            slug: fake.unique().slug(),
            name: fake.company(),
        })
    }
}
