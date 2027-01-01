use laravel::db::{self, col};
use laravel::head::{self, Head, OgImage, OgType, schema};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::catalog::{
    BlogAuthorDto, BlogCategoryDto, BlogTagDto, blog_post_summary_dto, build_comparison_summaries,
    build_product_summaries, category_ref,
};
use crate::actions::exchange_rates::load_rate_map;
use crate::actions::localization::{ResolvedPreferences, resolve_from_request};
use crate::actions::site_settings::SiteSettings;
use crate::config::picapare::Picapare;
use crate::models::{
    BlogCategory, BlogPost, BlogStatus, BlogTag, Comparison, Locale, Product, ProductStatus, ProductVariant,
};

const POSTS_PER_PAGE: u64 = 12;

pub async fn index(Params(locale): Params<Locale>) -> laravel::Result<Page> {
    render_blog_index(locale, None, None).await
}

pub async fn by_category(Params((locale, slug)): Params<(Locale, String)>) -> laravel::Result<Page> {
    let category = BlogCategory::query()
        .filter(BlogCategory::slug.eq(&slug))
        .first_or_fail()
        .await?;

    render_blog_index(locale, Some(category), None).await
}

pub async fn by_tag(Params((locale, slug)): Params<(Locale, String)>) -> laravel::Result<Page> {
    let tag = BlogTag::query().filter(BlogTag::slug.eq(&slug)).first_or_fail().await?;

    render_blog_index(locale, None, Some(tag)).await
}

pub async fn show(Params((locale, slug)): Params<(Locale, String)>, request: Request) -> laravel::Result<Page> {
    let prefs = request.extension::<ResolvedPreferences>().copied().unwrap_or_else(|| {
        let app_config = laravel::config();
        let config = app_config.section::<Picapare>();
        resolve_from_request(&request, config)
    });
    let rates = load_rate_map().await?;

    let post = BlogPost::query()
        .filter(BlogPost::slug.eq(&slug) & BlogPost::status.eq(BlogStatus::Published))
        .with((
            BlogPost::blog_category,
            BlogPost::author,
            BlogPost::tags,
            BlogPost::related_category,
        ))
        .first_or_fail()
        .await?;

    let title = post.title.resolve(locale);
    let excerpt = post.excerpt.resolve(locale);
    let mut metadata = Head::new().title(title).og_type(OgType::Article);
    if let Some(url) = post.cover_image_url.as_deref().filter(|url| !url.is_empty()) {
        metadata = metadata.og_image(OgImage::new(url).alt(title));
    }
    if !excerpt.is_empty() {
        metadata = metadata.description(excerpt);
    }
    if request.extension::<SiteSettings>().is_some_and(|s| s.structured_data) && !title.is_empty() {
        let mut article = schema::BlogPosting::new()
            .headline(title)
            .author(schema::Person::new().name(&post.author.name));
        if let Some(date) = post.published_at {
            article = article.date_published(date);
        }
        if let Some(url) = post.cover_image_url.as_deref().filter(|url| !url.is_empty()) {
            article = article.image(url);
        }
        metadata = metadata.schema(article);
    }
    head::merge(metadata);

    let mut tags: Vec<BlogTagDto> = post
        .tags
        .iter()
        .map(|tag| BlogTagDto {
            id: tag.id,
            slug: tag.slug.clone(),
            name: tag.name.resolve(locale).to_owned(),
        })
        .collect();
    tags.sort_by(|a, b| a.slug.cmp(&b.slug).then_with(|| a.id.cmp(&b.id)));

    let post_dto = json!({
        "id": post.id,
        "slug": post.slug,
        "title": post.title.resolve(locale),
        "excerpt": post.excerpt.resolve(locale),
        "bodyMarkdown": post.body_markdown.resolve(locale),
        "coverImageUrl": post.cover_image_url,
        "publishedAt": post.published_at.map(|ts| ts.to_string()),
        "readingTimeMin": post.reading_time_min,
        "category": BlogCategoryDto {
            id: post.blog_category.id,
            slug: post.blog_category.slug.clone(),
            name: post.blog_category.name.resolve(locale).to_owned(),
            description: post.blog_category.description.resolve(locale).to_owned(),
        },
        "author": BlogAuthorDto {
            id: post.author.id,
            name: post.author.name.clone(),
        },
        "tags": tags,
    });

    let related_category = post
        .related_category
        .as_ref()
        .map(|category| category_ref(category, locale));

    let related_ids: Vec<u64> = post
        .related_product_ids
        .as_array()
        .map(|items| items.iter().filter_map(serde_json::Value::as_u64).collect())
        .unwrap_or_default();
    let related_products = if related_ids.is_empty() {
        Vec::new()
    } else {
        let models = Product::query()
            .filter(Product::id.is_in(&related_ids) & Product::status.eq(ProductStatus::Published))
            .with((
                Product::brand,
                Product::category,
                Product::variants.with(ProductVariant::regional_prices),
                Product::images,
            ))
            .order_by(Product::id.asc())
            .get()
            .await?;
        build_product_summaries(&models, &rates, locale, prefs.currency).await
    };

    let related_comparison = match post.related_comparison_slug.as_deref() {
        Some(comp_slug) => {
            let found = Comparison::query()
                .filter(Comparison::short_slug.eq(comp_slug))
                .with(Comparison::category)
                .first()
                .await?;
            match found {
                Some(comparison) => build_comparison_summaries(vec![comparison], &rates, locale, prefs.currency)
                    .await?
                    .into_iter()
                    .next(),
                None => None,
            }
        }
        None => None,
    };

    Ok(inertia::render(
        "Blog/Show",
        props! {
            post => post_dto,
            relatedCategory => related_category,
            relatedProducts => related_products,
            relatedComparison => related_comparison,
        },
    ))
}

async fn render_blog_index(
    locale: Locale,
    active_category: Option<BlogCategory>,
    active_tag: Option<BlogTag>,
) -> laravel::Result<Page> {
    let mut query = BlogPost::query()
        .filter(BlogPost::status.eq(BlogStatus::Published))
        .with((BlogPost::blog_category, BlogPost::author, BlogPost::tags));

    if let Some(ref category) = active_category {
        query = query.filter(BlogPost::blog_category_id.eq(category.id));
    }

    if let Some(ref tag) = active_tag {
        let post_ids = db::table("blog_post_tag")
            .select(["blog_post_id"])
            .filter(col("blog_tag_id").eq(tag.id));
        query = query.filter(BlogPost::id.is_in(post_ids));
    }

    let posts = query
        .order_by(BlogPost::published_at.desc())
        .order_by(BlogPost::id.desc())
        .paginate(POSTS_PER_PAGE)
        .await?
        .with_query_string()
        .map(|post| blog_post_summary_dto(&post, locale));

    let blog_categories: Vec<BlogCategoryDto> = BlogCategory::query()
        .order_by(BlogCategory::sort_order)
        .order_by(BlogCategory::id)
        .get()
        .await?
        .into_iter()
        .map(|category| BlogCategoryDto {
            id: category.id,
            slug: category.slug,
            name: category.name.resolve(locale).to_owned(),
            description: category.description.resolve(locale).to_owned(),
        })
        .collect();

    let blog_tags: Vec<BlogTagDto> = BlogTag::query()
        .order_by(BlogTag::slug)
        .order_by(BlogTag::id)
        .get()
        .await?
        .into_iter()
        .map(|tag| BlogTagDto {
            id: tag.id,
            slug: tag.slug,
            name: tag.name.resolve(locale).to_owned(),
        })
        .collect();

    let active_category_dto = active_category.map(|category| BlogCategoryDto {
        id: category.id,
        slug: category.slug,
        name: category.name.resolve(locale).to_owned(),
        description: category.description.resolve(locale).to_owned(),
    });
    let active_tag_dto = active_tag.map(|tag| BlogTagDto {
        id: tag.id,
        slug: tag.slug,
        name: tag.name.resolve(locale).to_owned(),
    });

    let title = match locale {
        Locale::En => "Guides & Analysis",
        Locale::Id => "Panduan & Analisis",
        Locale::Ja => "ガイドと解説",
        Locale::Ar => "الأدلة والتحليلات",
    };
    let title = match (&active_category_dto, &active_tag_dto) {
        (Some(category), _) => format!("{} — {title}", category.name),
        (_, Some(tag)) => format!("#{} — {title}", tag.name),
        _ => title.to_owned(),
    };
    head::merge(Head::new().title(title));
    Ok(inertia::render(
        "Blog/Index",
        props! {
            posts => posts,
            blogCategories => blog_categories,
            blogTags => blog_tags,
            activeCategory => active_category_dto,
            activeTag => active_tag_dto,
        },
    ))
}
