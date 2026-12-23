use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::Sometimes;
use serde_json::{Value, json};

use crate::actions::blog::{UpsertBlogPostInput, upsert_post};
use crate::actions::media::{HttpClient, image_url, mirror_blog_cover, store_blog_cover_bytes};
use crate::config::picapare::Picapare;
use crate::http::handlers::admin::{LocalizedTextInput, clean_opt, error_on_field, invalid_field};
use crate::models::{
    AdminPolicy, BlogCategory, BlogPost, BlogStatus, BlogTag, Category, Comparison, Locale, Product, User,
};

const PER_PAGE: u64 = 20;

#[laravel::query]
pub struct BlogFilters {
    pub status: Option<BlogStatus>,
    #[default]
    #[validate(max_length(100))]
    pub q: String,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct StoreBlogPostInput {
    #[validate(required, max_length(180))]
    pub slug: String,
    #[validate(required, max_length(120))]
    pub blog_category_slug: String,
    #[serde(default)]
    pub title: LocalizedTextInput,
    #[serde(default)]
    pub excerpt: LocalizedTextInput,
    #[serde(default)]
    pub body_markdown: LocalizedTextInput,
    #[validate(max_length(2048))]
    pub cover_image_url: Option<String>,
    #[validate(image, max_kilobytes(5120))]
    pub cover_file: Option<UploadedFile>,
    #[validate(url("https"), max_length(2048))]
    pub cover_source_url: Option<String>,
    pub status: Option<BlogStatus>,
    pub published_at: Option<Timestamp>,
    #[validate(min_value(1))]
    pub reading_time_min: Option<i32>,
    pub related_category_slug: Option<String>,
    #[serde(default)]
    pub related_product_ids: Vec<u64>,
    pub related_comparison_slug: Option<String>,
    #[serde(default)]
    pub tag_slugs: Vec<String>,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct UpdateBlogPostInput {
    #[validate(max_length(120))]
    pub blog_category_slug: Option<String>,
    pub title: Option<LocalizedTextInput>,
    pub excerpt: Option<LocalizedTextInput>,
    pub body_markdown: Option<LocalizedTextInput>,
    #[serde(default)]
    pub cover_image_url: Sometimes<Option<String>>,
    #[validate(image, max_kilobytes(5120))]
    pub cover_file: Option<UploadedFile>,
    #[validate(url("https"), max_length(2048))]
    pub cover_source_url: Option<String>,
    pub status: Option<BlogStatus>,
    pub published_at: Option<Timestamp>,
    #[validate(min_value(1))]
    pub reading_time_min: Option<i32>,
    #[serde(default)]
    pub related_category_slug: Sometimes<Option<String>>,
    pub related_product_ids: Option<Vec<u64>>,
    #[serde(default)]
    pub related_comparison_slug: Sometimes<Option<String>>,
    #[serde(default)]
    pub tag_slugs: Sometimes<Vec<String>>,
}

pub async fn index(Query(filters): Query<BlogFilters>) -> laravel::Result<Page> {
    let disk = laravel::config().section::<Picapare>().media_disk.clone();
    let mut query = BlogPost::query().with((BlogPost::blog_category, BlogPost::author, BlogPost::tags));

    if let Some(status) = filters.status {
        query = query.filter(BlogPost::status.eq(status));
    }

    let search = filters.q.trim().to_owned();
    if !search.is_empty() {
        let pattern = format!("%{search}%");
        query = query.filter(BlogPost::slug.like(&pattern));
    }

    let page_num = u64::from(filters.page.max(1));
    let total = query.clone().count().await?;
    let last_page = total.div_ceil(PER_PAGE).max(1);
    let current_page = page_num.min(last_page);
    let offset = (current_page - 1) * PER_PAGE;

    let rows = query
        .order_by(BlogPost::updated_at.desc())
        .order_by(BlogPost::id.desc())
        .limit(PER_PAGE)
        .offset(offset)
        .get()
        .await?;

    let mut posts = Vec::with_capacity(rows.len());
    for post in rows {
        let cover_preview_url = match post.cover_image_url.as_deref() {
            Some(path) => image_url(&disk, path).await,
            None => None,
        };
        let tags: Vec<_> = post
            .tags
            .iter()
            .map(|tag| {
                json!({
                    "id": tag.id,
                    "slug": tag.slug,
                    "name": tag.name.resolve(Locale::En),
                })
            })
            .collect();

        posts.push(json!({
            "id": post.id,
            "slug": post.slug,
            "title": post.title.resolve(Locale::En),
            "status": post.status,
            "coverImageUrl": post.cover_image_url,
            "coverPreviewUrl": cover_preview_url,
            "readingTimeMin": post.reading_time_min,
            "publishedAt": post.published_at.map(|ts| ts.to_string()),
            "updatedAt": post.updated_at.to_string(),
            "authorName": post.author.name,
            "category": {
                "id": post.blog_category.id,
                "slug": post.blog_category.slug,
                "name": post.blog_category.name.resolve(Locale::En),
            },
            "tags": tags,
        }));
    }

    Ok(inertia::render(
        "Admin/Blog/Index",
        props! {
            posts => posts,
            pagination => json!({
                "currentPage": current_page,
                "perPage": PER_PAGE,
                "total": total,
                "lastPage": last_page,
            }),
            filters => json!({
                "status": filters.status,
                "q": search,
                "page": current_page,
            }),
        },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    let options = load_blog_form_options().await?;

    Ok(inertia::render(
        "Admin/Blog/Form",
        props! {
            mode => "create",
            post => Value::Null,
            blogCategories => options.blog_categories,
            blogTags => options.blog_tags,
            catalogCategories => options.catalog_categories,
            products => options.products,
            comparisons => options.comparisons,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreBlogPostInput>,
) -> laravel::Result<Redirect> {
    let slug = form.slug.trim().to_owned();
    if BlogPost::query().filter(BlogPost::slug.eq(&slug)).exists().await? {
        return Err(invalid_field("slug", "A blog post with this slug already exists."));
    }

    let disk = laravel::config().section::<Picapare>().media_disk.clone();
    let cover_image_url = resolve_cover_url(
        &slug,
        form.cover_file,
        form.cover_source_url,
        clean_opt(form.cover_image_url),
        &disk,
    )
    .await?;

    let post = upsert_post(
        user.id,
        UpsertBlogPostInput {
            slug,
            blog_category_slug: form.blog_category_slug,
            title: form.title.into_localized(),
            excerpt: form.excerpt.into_localized(),
            body_markdown: form.body_markdown.into_localized(),
            cover_image_url,
            status: form.status,
            published_at: form.published_at,
            reading_time_min: form.reading_time_min,
            related_category_slug: clean_opt(form.related_category_slug),
            related_product_ids: form.related_product_ids,
            related_comparison_slug: clean_opt(form.related_comparison_slug),
            tag_slugs: Some(form.tag_slugs),
        },
    )
    .await
    .map_err(|err| error_on_field(blog_error_field(&err), err))?;

    inertia::flash("toast", "Blog post saved.")?;

    Ok(redirect!(edit, &post))
}

pub async fn edit(post: BlogPost) -> laravel::Result<Page> {
    let disk = laravel::config().section::<Picapare>().media_disk.clone();
    let loaded = BlogPost::query()
        .filter(BlogPost::id.eq(post.id))
        .with((BlogPost::blog_category, BlogPost::tags, BlogPost::related_category))
        .first_or_fail()
        .await?;
    let options = load_blog_form_options().await?;

    let cover_preview_url = match loaded.cover_image_url.as_deref() {
        Some(path) => image_url(&disk, path).await,
        None => None,
    };
    let tag_slugs: Vec<_> = loaded.tags.iter().map(|tag| tag.slug.clone()).collect();
    let related_category_slug = loaded.related_category.as_ref().map(|cat| cat.slug.clone());

    let post_dto = json!({
        "id": loaded.id,
        "slug": loaded.slug,
        "blogCategorySlug": loaded.blog_category.slug,
        "title": loaded.title,
        "excerpt": loaded.excerpt,
        "bodyMarkdown": loaded.body_markdown,
        "coverImageUrl": loaded.cover_image_url,
        "coverPreviewUrl": cover_preview_url,
        "status": loaded.status,
        "publishedAt": loaded.published_at.map(|ts| ts.to_string()),
        "readingTimeMin": loaded.reading_time_min,
        "relatedCategorySlug": related_category_slug,
        "relatedProductIds": loaded.related_product_ids,
        "relatedComparisonSlug": loaded.related_comparison_slug,
        "tagSlugs": tag_slugs,
    });

    Ok(inertia::render(
        "Admin/Blog/Form",
        props! {
            mode => "edit",
            post => post_dto,
            blogCategories => options.blog_categories,
            blogTags => options.blog_tags,
            catalogCategories => options.catalog_categories,
            products => options.products,
            comparisons => options.comparisons,
        },
    ))
}

pub async fn update(post: BlogPost, Valid(form): Valid<UpdateBlogPostInput>) -> laravel::Result<Redirect> {
    let disk = laravel::config().section::<Picapare>().media_disk.clone();
    let current_category = BlogCategory::find_or_fail(post.blog_category_id).await?;
    let current_related_category_slug = match post.related_category_id {
        Some(cid) => Category::find(cid).await?.map(|c| c.slug),
        None => None,
    };
    let current_related_product_ids: Vec<u64> =
        serde_json::from_value(post.related_product_ids.clone()).unwrap_or_default();

    let fallback_cover = match form.cover_image_url {
        Sometimes::Missing => post.cover_image_url.clone(),
        Sometimes::Present(value) => clean_opt(value),
    };
    let cover_image_url = resolve_cover_url(
        &post.slug,
        form.cover_file,
        form.cover_source_url,
        fallback_cover,
        &disk,
    )
    .await?;

    let related_category_slug = match form.related_category_slug {
        Sometimes::Missing => current_related_category_slug,
        Sometimes::Present(value) => clean_opt(value),
    };
    let related_comparison_slug = match form.related_comparison_slug {
        Sometimes::Missing => post.related_comparison_slug.clone(),
        Sometimes::Present(value) => clean_opt(value),
    };

    let tag_slugs = match form.tag_slugs {
        Sometimes::Missing => None,
        Sometimes::Present(tags) => Some(tags),
    };

    let updated = upsert_post(
        post.author_id,
        UpsertBlogPostInput {
            slug: post.slug,
            blog_category_slug: clean_opt(form.blog_category_slug).unwrap_or(current_category.slug),
            title: form.title.map(Into::into).unwrap_or(post.title),
            excerpt: form.excerpt.map(Into::into).unwrap_or(post.excerpt),
            body_markdown: form.body_markdown.map(Into::into).unwrap_or(post.body_markdown),
            cover_image_url,
            status: form.status.or(Some(post.status)),
            published_at: form.published_at.or(post.published_at),
            reading_time_min: form.reading_time_min.or(Some(post.reading_time_min)),
            related_category_slug,
            related_product_ids: form.related_product_ids.unwrap_or(current_related_product_ids),
            related_comparison_slug,
            tag_slugs,
        },
    )
    .await
    .map_err(|err| error_on_field(blog_error_field(&err), err))?;

    inertia::flash("toast", "Blog post updated.")?;

    Ok(redirect!(edit, &updated))
}

pub async fn destroy(post: BlogPost) -> laravel::Result<Redirect> {
    post.delete().await?;
    inertia::flash("toast", "Blog post deleted.")?;

    Ok(redirect!(index))
}

async fn resolve_cover_url(
    post_slug: &str,
    cover_file: Option<UploadedFile>,
    cover_source_url: Option<String>,
    fallback_url: Option<String>,
    disk: &str,
) -> laravel::Result<Option<String>> {
    match (cover_file, clean_opt(cover_source_url)) {
        (Some(_), Some(_)) => Err(invalid_field(
            "cover_file",
            "Provide either cover_file or cover_source_url, not both.",
        )),
        (Some(upload), None) => {
            let bytes = upload.bytes().await?;
            let path = store_blog_cover_bytes(post_slug, &bytes, disk)
                .await
                .map_err(|err| error_on_field("cover_file", err))?;
            Ok(Some(path))
        }
        (None, Some(url)) => {
            // Fetch and compress outside any DB transaction to avoid holding SQLite write locks.
            let client = HttpClient::new();
            let path = mirror_blog_cover(post_slug, &url, &client, disk)
                .await
                .map_err(|err| error_on_field("cover_source_url", err))?;
            Ok(Some(path))
        }
        (None, None) => Ok(fallback_url),
    }
}

struct BlogFormOptions {
    blog_categories: Vec<Value>,
    blog_tags: Vec<Value>,
    catalog_categories: Vec<Value>,
    products: Vec<Value>,
    comparisons: Vec<Value>,
}

async fn load_blog_form_options() -> laravel::Result<BlogFormOptions> {
    let blog_categories = BlogCategory::query()
        .order_by(BlogCategory::sort_order)
        .order_by(BlogCategory::id)
        .get()
        .await?
        .into_iter()
        .map(|cat| {
            json!({
                "id": cat.id,
                "slug": cat.slug,
                "name": cat.name,
                "nameEn": cat.name.resolve(Locale::En),
            })
        })
        .collect();

    let blog_tags = BlogTag::query()
        .order_by(BlogTag::slug.asc())
        .get()
        .await?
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

    let catalog_categories = Category::query()
        .order_by(Category::sort_order)
        .order_by(Category::id)
        .get()
        .await?
        .into_iter()
        .map(|cat| {
            json!({
                "id": cat.id,
                "slug": cat.slug,
                "nameEn": cat.name.resolve(Locale::En),
            })
        })
        .collect();

    let products = Product::query()
        .order_by(Product::name.asc())
        .order_by(Product::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|product| {
            json!({
                "id": product.id,
                "slug": product.slug,
                "name": product.name,
                "status": product.status,
            })
        })
        .collect();

    let comparisons = Comparison::query()
        .order_by(Comparison::is_featured.desc())
        .order_by(Comparison::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|comp| {
            json!({
                "id": comp.id,
                "shortSlug": comp.short_slug,
                "titleEn": comp.title.as_ref().map(|t| t.resolve(Locale::En)).unwrap_or(""),
                "isFeatured": comp.is_featured,
            })
        })
        .collect();

    Ok(BlogFormOptions {
        blog_categories,
        blog_tags,
        catalog_categories,
        products,
        comparisons,
    })
}

fn blog_error_field(err: &laravel::Error) -> &'static str {
    let msg = err.to_string().to_ascii_lowercase();
    if msg.contains("category") {
        "blog_category_slug"
    } else if msg.contains("tag") {
        "tag_slugs"
    } else if msg.contains("body") {
        "body_markdown"
    } else if msg.contains("product") {
        "related_product_ids"
    } else {
        "title"
    }
}
