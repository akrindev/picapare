use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::catalog::{blog_post_summary_dto, build_product_summaries, load_featured_comparisons};
use crate::actions::exchange_rates::load_rate_map;
use crate::actions::localization::{ResolvedPreferences, resolve_from_request};
use crate::config::picapare::Picapare;
use crate::models::{BlogPost, BlogStatus, Locale, Product, ProductStatus, ProductVariant};

pub async fn redirect_locale(request: Request) -> Redirect {
    let prefs = request.extension::<ResolvedPreferences>().copied().unwrap_or_else(|| {
        let app_config = laravel::config();
        let config = app_config.section::<Picapare>();
        resolve_from_request(&request, config)
    });

    Redirect::to(format!("/{}", prefs.locale.as_str()))
}

pub async fn show(Params(locale): Params<Locale>, request: Request) -> laravel::Result<Page> {
    let tagline = match locale {
        Locale::En => "Specification & Comparison Index",
        Locale::Id => "Indeks Spesifikasi & Perbandingan",
        Locale::Ja => "仕様・比較インデックス",
        Locale::Ar => "فهرس المواصفات والمقارنات",
    };
    head::merge(Head::new().exact_title(format!("PICAPARE — {tagline}")));
    let prefs = request.extension::<ResolvedPreferences>().copied().unwrap_or_else(|| {
        let app_config = laravel::config();
        let config = app_config.section::<Picapare>();
        resolve_from_request(&request, config)
    });
    let rates = load_rate_map().await?;

    let featured_comparisons = load_featured_comparisons(None, 6, &rates, locale, prefs.currency).await?;

    let latest_product_models = Product::query()
        .filter(Product::status.eq(ProductStatus::Published))
        .with((
            Product::brand,
            Product::category,
            Product::variants.with(ProductVariant::regional_prices),
            Product::images,
        ))
        .order_by(Product::created_at.desc())
        .order_by(Product::id.desc())
        .limit(8)
        .get()
        .await?;
    let latest_products = build_product_summaries(&latest_product_models, &rates, locale, prefs.currency).await;

    let latest_post_models = BlogPost::query()
        .filter(BlogPost::status.eq(BlogStatus::Published))
        .with((BlogPost::blog_category, BlogPost::author, BlogPost::tags))
        .order_by(BlogPost::published_at.desc())
        .order_by(BlogPost::id.desc())
        .limit(4)
        .get()
        .await?;
    let latest_posts: Vec<_> = latest_post_models
        .iter()
        .map(|post| blog_post_summary_dto(post, locale))
        .collect();

    Ok(inertia::render(
        "Home",
        props! {
            featuredComparisons => featured_comparisons,
            latestProducts => latest_products,
            latestPosts => latest_posts,
        },
    ))
}
