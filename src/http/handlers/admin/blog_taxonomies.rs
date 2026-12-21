use laravel::inertia::{self, Page, props};
use laravel::model::update as update_model;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::actions::blog::{UpsertBlogCategoryInput, UpsertBlogTagInput, upsert_category, upsert_tag};
use crate::http::handlers::admin::{LocalizedTextInput, clean_opt, error_on_field, invalid_field};
use crate::models::{AdminPolicy, BlogCategory, BlogPost, BlogTag, Locale};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TaxonomyKind {
    Category,
    Tag,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct StoreTaxonomyInput {
    pub taxonomy: TaxonomyKind,
    #[validate(required, max_length(120))]
    pub slug: String,
    #[serde(default)]
    pub name: LocalizedTextInput,
    #[serde(default)]
    pub description: LocalizedTextInput,
    #[serde(default)]
    pub sort_order: i32,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct UpdateTaxonomyInput {
    #[validate(max_length(120))]
    pub slug: Option<String>,
    pub name: Option<LocalizedTextInput>,
    pub description: Option<LocalizedTextInput>,
    pub sort_order: Option<i32>,
}

pub async fn index() -> laravel::Result<Page> {
    let categories = BlogCategory::query()
        .order_by(BlogCategory::sort_order)
        .order_by(BlogCategory::id)
        .get()
        .await?;
    let mut blog_categories = Vec::with_capacity(categories.len());
    for category in categories {
        let post_count = BlogPost::query()
            .filter(BlogPost::blog_category_id.eq(category.id))
            .count()
            .await?;
        blog_categories.push(json!({
            "id": category.id,
            "slug": category.slug,
            "name": category.name,
            "nameEn": category.name.resolve(Locale::En),
            "description": category.description,
            "sortOrder": category.sort_order,
            "postCount": post_count,
        }));
    }

    let tags = BlogTag::query().order_by(BlogTag::slug.asc()).get().await?;
    let blog_tags: Vec<_> = tags
        .into_iter()
        .map(|tag| {
            json!({
                "id": tag.id,
                "slug": tag.slug,
                "name": tag.name,
                "nameEn": tag.name.resolve(Locale::En),
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Blog/Taxonomies",
        props! {
            blogCategories => blog_categories,
            blogTags => blog_tags,
        },
    ))
}

pub async fn store(Valid(form): Valid<StoreTaxonomyInput>) -> laravel::Result<Redirect> {
    match form.taxonomy {
        TaxonomyKind::Category => {
            upsert_category(UpsertBlogCategoryInput {
                slug: form.slug,
                name: form.name.into_localized(),
                description: form.description.into_localized(),
                sort_order: form.sort_order,
            })
            .await
            .map_err(|err| error_on_field("name", err))?;
            inertia::flash("toast", "Blog category saved.")?;
        }
        TaxonomyKind::Tag => {
            upsert_tag(UpsertBlogTagInput {
                slug: form.slug,
                name: form.name.into_localized(),
            })
            .await
            .map_err(|err| error_on_field("name", err))?;
            inertia::flash("toast", "Blog tag saved.")?;
        }
    }

    Ok(redirect!(index))
}

pub async fn update(
    Params((taxonomy, id)): Params<(TaxonomyKind, u64)>,
    Valid(form): Valid<UpdateTaxonomyInput>,
) -> laravel::Result<Redirect> {
    match taxonomy {
        TaxonomyKind::Category => {
            let mut category = BlogCategory::find_or_fail(id).await?;
            let target_slug = match clean_opt(form.slug) {
                Some(new_slug) if new_slug != category.slug => {
                    let exists = BlogCategory::query()
                        .filter(BlogCategory::slug.eq(&new_slug) & BlogCategory::id.ne(category.id))
                        .exists()
                        .await?;
                    if exists {
                        return Err(invalid_field("slug", "Blog category slug is already taken."));
                    }
                    update_model!(category { slug: &new_slug }).await?;
                    new_slug
                }
                _ => category.slug.clone(),
            };

            upsert_category(UpsertBlogCategoryInput {
                slug: target_slug,
                name: form.name.map(Into::into).unwrap_or(category.name),
                description: form.description.map(Into::into).unwrap_or(category.description),
                sort_order: form.sort_order.unwrap_or(category.sort_order),
            })
            .await
            .map_err(|err| error_on_field("name", err))?;
            inertia::flash("toast", "Blog category updated.")?;
        }
        TaxonomyKind::Tag => {
            let mut tag = BlogTag::find_or_fail(id).await?;
            let target_slug = match clean_opt(form.slug) {
                Some(new_slug) if new_slug != tag.slug => {
                    let exists = BlogTag::query()
                        .filter(BlogTag::slug.eq(&new_slug) & BlogTag::id.ne(tag.id))
                        .exists()
                        .await?;
                    if exists {
                        return Err(invalid_field("slug", "Blog tag slug is already taken."));
                    }
                    update_model!(tag { slug: &new_slug }).await?;
                    new_slug
                }
                _ => tag.slug.clone(),
            };

            upsert_tag(UpsertBlogTagInput {
                slug: target_slug,
                name: form.name.map(Into::into).unwrap_or(tag.name),
            })
            .await
            .map_err(|err| error_on_field("name", err))?;
            inertia::flash("toast", "Blog tag updated.")?;
        }
    }

    Ok(redirect!(index))
}

pub async fn destroy(Params((taxonomy, id)): Params<(TaxonomyKind, u64)>) -> laravel::Result<Redirect> {
    match taxonomy {
        TaxonomyKind::Category => {
            let category = BlogCategory::find_or_fail(id).await?;
            let post_count = BlogPost::query()
                .filter(BlogPost::blog_category_id.eq(category.id))
                .count()
                .await?;
            if post_count > 0 {
                return Err(invalid_field(
                    "category",
                    "Cannot delete a blog category that still has posts.",
                ));
            }
            category.delete().await?;
            inertia::flash("toast", "Blog category deleted.")?;
        }
        TaxonomyKind::Tag => {
            let tag = BlogTag::find_or_fail(id).await?;
            tag.delete().await?;
            inertia::flash("toast", "Blog tag deleted.")?;
        }
    }

    Ok(redirect!(index))
}
