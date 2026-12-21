use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{Category, LocalizedText, User};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BlogStatus {
    #[default]
    Draft,
    Published,
    Archived,
}

#[model]
pub struct BlogCategory {
    pub id: u64,
    pub slug: String,
    pub name: LocalizedText,
    #[default]
    pub description: LocalizedText,
    #[default]
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub posts: HasMany<BlogPost>,
}

#[model]
pub struct BlogTag {
    pub id: u64,
    pub slug: String,
    pub name: LocalizedText,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(
        table = "blog_post_tag",
        foreign_join_key = "blog_tag_id",
        related_join_key = "blog_post_id"
    )]
    pub posts: BelongsToMany<BlogPost>,
}

#[model]
pub struct BlogPost {
    pub id: u64,
    pub blog_category_id: u64,
    pub author_id: u64,
    pub slug: String,
    pub title: LocalizedText,
    #[default]
    pub excerpt: LocalizedText,
    pub body_markdown: LocalizedText,
    pub cover_image_url: Option<String>,
    #[default]
    pub status: BlogStatus,
    pub published_at: Option<Timestamp>,
    #[default]
    pub reading_time_min: i32,
    pub related_category_id: Option<u64>,
    #[default]
    pub related_product_ids: Value,
    pub related_comparison_slug: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub blog_category: BelongsTo<BlogCategory>,
    #[belongs_to]
    pub author: BelongsTo<User>,
    #[belongs_to]
    pub related_category: BelongsTo<Option<Category>>,
    #[belongs_to_many(
        table = "blog_post_tag",
        foreign_join_key = "blog_post_id",
        related_join_key = "blog_tag_id"
    )]
    pub tags: BelongsToMany<BlogTag>,
}

#[factory(BlogCategory)]
pub struct BlogCategoryFactory;

impl BlogCategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<BlogCategory> {
        let name = LocalizedText {
            en: Some(fake.words(2)),
            ..Default::default()
        };

        create!(BlogCategory {
            slug: fake.unique().slug(),
            name,
        })
    }
}

#[factory(BlogTag)]
pub struct BlogTagFactory;

impl BlogTagFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<BlogTag> {
        let name = LocalizedText {
            en: Some(fake.word()),
            ..Default::default()
        };

        create!(BlogTag {
            slug: fake.unique().slug(),
            name,
        })
    }
}

#[factory(BlogPost)]
pub struct BlogPostFactory;

impl BlogPostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<BlogPost> {
        let title = LocalizedText {
            en: Some(fake.sentence()),
            ..Default::default()
        };
        let body_markdown = LocalizedText {
            en: Some(fake.paragraph()),
            ..Default::default()
        };

        create!(BlogPost {
            blog_category: BlogCategory::factory(),
            author: User::factory().admin(),
            slug: fake.unique().slug(),
            title,
            body_markdown,
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, _| post.status(BlogStatus::Published).published_at(laravel::now()))
    }
}
