use std::collections::BTreeSet;

use laravel::db::{self, col, values};
use laravel::model::{create, update};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::models::{BlogCategory, BlogPost, BlogStatus, BlogTag, Category, Locale, LocalizedText, Product};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpsertBlogCategoryInput {
    pub slug: String,
    pub name: LocalizedText,
    #[serde(default)]
    pub description: LocalizedText,
    #[serde(default)]
    pub sort_order: i32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpsertBlogTagInput {
    pub slug: String,
    pub name: LocalizedText,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UpsertBlogPostInput {
    pub slug: String,
    pub blog_category_slug: String,
    pub title: LocalizedText,
    #[serde(default)]
    pub excerpt: LocalizedText,
    pub body_markdown: LocalizedText,
    #[serde(default)]
    pub cover_image_url: Option<String>,
    #[serde(default)]
    pub status: Option<BlogStatus>,
    #[serde(default)]
    pub published_at: Option<Timestamp>,
    #[serde(default)]
    pub reading_time_min: Option<i32>,
    #[serde(default)]
    pub related_category_slug: Option<String>,
    #[serde(default)]
    pub related_product_ids: Vec<u64>,
    #[serde(default)]
    pub related_comparison_slug: Option<String>,
    #[serde(default)]
    pub tag_slugs: Option<Vec<String>>,
}

pub async fn upsert_category(input: UpsertBlogCategoryInput) -> laravel::Result<BlogCategory> {
    let slug = input.slug.trim();
    if slug.is_empty() {
        return Err(laravel::Error::msg("blog category slug cannot be empty"));
    }
    if input.name.resolve(Locale::En).is_empty() {
        return Err(laravel::Error::msg("blog category name cannot be empty"));
    }

    let existing = BlogCategory::query()
        .filter(BlogCategory::slug.eq(slug))
        .first()
        .await?;

    if let Some(mut row) = existing {
        update!(row {
            name: input.name,
            description: input.description,
            sort_order: input.sort_order,
        })
        .await?;
        Ok(row)
    } else {
        create!(BlogCategory {
            slug,
            name: input.name,
            description: input.description,
            sort_order: input.sort_order,
        })
        .await
    }
}

pub async fn upsert_tag(input: UpsertBlogTagInput) -> laravel::Result<BlogTag> {
    let slug = input.slug.trim();
    if slug.is_empty() {
        return Err(laravel::Error::msg("blog tag slug cannot be empty"));
    }
    if input.name.resolve(Locale::En).is_empty() {
        return Err(laravel::Error::msg("blog tag name cannot be empty"));
    }

    let existing = BlogTag::query().filter(BlogTag::slug.eq(slug)).first().await?;

    if let Some(mut row) = existing {
        update!(row { name: input.name }).await?;
        Ok(row)
    } else {
        create!(BlogTag { slug, name: input.name }).await
    }
}

pub async fn update_category_by_id(
    id: u64,
    slug: Option<String>,
    name: Option<LocalizedText>,
    description: Option<LocalizedText>,
    sort_order: Option<i32>,
) -> laravel::Result<BlogCategory> {
    db::transaction(async |_| {
        let mut category = BlogCategory::find_or_fail(id).await?;
        let next_slug = slug
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| category.slug.clone());
        let next_name = name.unwrap_or_else(|| category.name.clone());
        let next_description = description.unwrap_or_else(|| category.description.clone());
        let next_sort_order = sort_order.unwrap_or(category.sort_order);

        if next_name.resolve(Locale::En).is_empty() {
            return Err(laravel::Error::msg("blog category name cannot be empty"));
        }

        if next_slug != category.slug {
            let exists = BlogCategory::query()
                .filter(BlogCategory::slug.eq(&next_slug) & BlogCategory::id.ne(category.id))
                .exists()
                .await?;
            if exists {
                return Err(laravel::Error::msg("Blog category slug is already taken."));
            }
        }

        update!(category {
            slug: next_slug,
            name: next_name,
            description: next_description,
            sort_order: next_sort_order,
        })
        .await?;

        Ok(category)
    })
    .await
}

pub async fn update_tag_by_id(id: u64, slug: Option<String>, name: Option<LocalizedText>) -> laravel::Result<BlogTag> {
    db::transaction(async |_| {
        let mut tag = BlogTag::find_or_fail(id).await?;
        let next_slug = slug
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| tag.slug.clone());
        let next_name = name.unwrap_or_else(|| tag.name.clone());

        if next_name.resolve(Locale::En).is_empty() {
            return Err(laravel::Error::msg("blog tag name cannot be empty"));
        }

        if next_slug != tag.slug {
            let exists = BlogTag::query()
                .filter(BlogTag::slug.eq(&next_slug) & BlogTag::id.ne(tag.id))
                .exists()
                .await?;
            if exists {
                return Err(laravel::Error::msg("Blog tag slug is already taken."));
            }
        }

        update!(tag {
            slug: next_slug,
            name: next_name,
        })
        .await?;

        Ok(tag)
    })
    .await
}

pub async fn upsert_post(author_id: u64, input: UpsertBlogPostInput) -> laravel::Result<BlogPost> {
    let slug = input.slug.trim();
    let blog_category_slug = input.blog_category_slug.trim();
    if slug.is_empty() {
        return Err(laravel::Error::msg("blog post slug cannot be empty"));
    }
    if blog_category_slug.is_empty() {
        return Err(laravel::Error::msg("blog_category_slug is required"));
    }
    if input.title.resolve(Locale::En).is_empty() {
        return Err(laravel::Error::msg("blog post title cannot be empty"));
    }
    if input.body_markdown.resolve(Locale::En).is_empty() {
        return Err(laravel::Error::msg("blog post body_markdown cannot be empty"));
    }

    let blog_category = BlogCategory::query()
        .filter(BlogCategory::slug.eq(blog_category_slug))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("unknown blog category `{blog_category_slug}`")))?;

    let related_category_id = match input
        .related_category_slug
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(cat_slug) => {
            let category = Category::query()
                .filter(Category::slug.eq(cat_slug))
                .first()
                .await?
                .ok_or_else(|| laravel::Error::msg(format!("unknown related category `{cat_slug}`")))?;
            Some(category.id)
        }
        None => None,
    };

    let mut unique_product_ids = Vec::new();
    let mut seen_products = BTreeSet::new();
    for pid in input.related_product_ids {
        if seen_products.insert(pid) {
            if !Product::query().filter(Product::id.eq(pid)).exists().await? {
                return Err(laravel::Error::msg(format!("unknown related product id `{pid}`")));
            }
            unique_product_ids.push(pid);
        }
    }

    let tag_ids = match &input.tag_slugs {
        Some(raw_tags) => {
            let mut ids = Vec::new();
            let mut seen_tags = BTreeSet::new();
            for raw_tag in raw_tags {
                let tag_slug = raw_tag.trim();
                if tag_slug.is_empty() || !seen_tags.insert(tag_slug.to_owned()) {
                    continue;
                }
                let tag = BlogTag::query()
                    .filter(BlogTag::slug.eq(tag_slug))
                    .first()
                    .await?
                    .ok_or_else(|| laravel::Error::msg(format!("unknown blog tag `{tag_slug}`")))?;
                ids.push(tag.id);
            }
            Some(ids)
        }
        None => None,
    };

    let cover_image_url = input
        .cover_image_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let related_comparison_slug = input
        .related_comparison_slug
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let reading_time_min = input
        .reading_time_min
        .filter(|m| *m > 0)
        .unwrap_or_else(|| estimate_reading_time(&input.body_markdown));

    db::transaction(async |_| {
        let existing = BlogPost::query().filter(BlogPost::slug.eq(slug)).first().await?;
        let target_status = input
            .status
            .unwrap_or_else(|| existing.as_ref().map_or(BlogStatus::Draft, |p| p.status));
        let published_at = match target_status {
            BlogStatus::Published => input
                .published_at
                .or_else(|| existing.as_ref().and_then(|p| p.published_at))
                .or_else(|| Some(laravel::now().timestamp())),
            BlogStatus::Draft | BlogStatus::Archived => input
                .published_at
                .or_else(|| existing.as_ref().and_then(|p| p.published_at)),
        };

        let post = if let Some(mut row) = existing {
            update!(row {
                blog_category_id: blog_category.id,
                title: input.title,
                excerpt: input.excerpt,
                body_markdown: input.body_markdown,
                cover_image_url,
                status: target_status,
                published_at,
                reading_time_min,
                related_category_id,
                related_product_ids: json!(unique_product_ids),
                related_comparison_slug,
            })
            .await?;
            row
        } else {
            create!(BlogPost {
                blog_category_id: blog_category.id,
                author_id,
                slug,
                title: input.title,
                excerpt: input.excerpt,
                body_markdown: input.body_markdown,
                cover_image_url,
                status: target_status,
                published_at,
                reading_time_min,
                related_category_id,
                related_product_ids: json!(unique_product_ids),
                related_comparison_slug,
            })
            .await?
        };

        if let Some(ids) = tag_ids {
            db::table("blog_post_tag")
                .filter(col("blog_post_id").eq(post.id))
                .delete()
                .await?;
            for tag_id in ids {
                db::table("blog_post_tag")
                    .insert(values! {
                        blog_post_id: post.id,
                        blog_tag_id: tag_id,
                    })
                    .await?;
            }
        }

        Ok(post)
    })
    .await
}

fn estimate_reading_time(body: &LocalizedText) -> i32 {
    let words = body.resolve(Locale::En).split_whitespace().count();
    ((words.saturating_add(199)) / 200).max(1) as i32
}
