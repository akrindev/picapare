use std::collections::HashSet;

use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::actions::catalog::load_last_fx_sync;
use crate::models::{
    AdminApiToken, BlogPost, BlogStatus, Comparison, ExchangeRate, Locale, Product, ProductImage, ProductStatus,
    ProductVariant, SyncRun,
};

pub async fn show() -> laravel::Result<Page> {
    let total_products = Product::query().count().await?;
    let published_products = Product::query()
        .filter(Product::status.eq(ProductStatus::Published))
        .count()
        .await?;
    let draft_products = Product::query()
        .filter(Product::status.eq(ProductStatus::Draft))
        .count()
        .await?;
    let archived_products = Product::query()
        .filter(Product::status.eq(ProductStatus::Archived))
        .count()
        .await?;
    let total_variants = ProductVariant::query().count().await?;
    let total_blog_posts = BlogPost::query().count().await?;
    let published_blog_posts = BlogPost::query()
        .filter(BlogPost::status.eq(BlogStatus::Published))
        .count()
        .await?;
    let featured_comparisons = Comparison::query()
        .filter(Comparison::is_featured.eq(true))
        .count()
        .await?;

    let image_product_ids: HashSet<u64> = ProductImage::query()
        .get()
        .await?
        .into_iter()
        .map(|image| image.product_id)
        .collect();
    let draft_rows = Product::query()
        .filter(Product::status.eq(ProductStatus::Draft))
        .with(Product::category)
        .order_by(Product::updated_at.desc())
        .order_by(Product::id.desc())
        .get()
        .await?;
    let missing_image_drafts: Vec<_> = draft_rows
        .into_iter()
        .filter(|product| !image_product_ids.contains(&product.id))
        .collect();
    let draft_without_images = missing_image_drafts.len() as u64;
    let drafts_without_images_dto: Vec<_> = missing_image_drafts
        .into_iter()
        .take(10)
        .map(|product| {
            json!({
                "id": product.id,
                "slug": product.slug,
                "name": product.name,
                "categorySlug": product.category.slug,
                "categoryName": product.category.name.resolve(Locale::En),
                "status": product.status,
            })
        })
        .collect();

    let recent_sync_runs: Vec<_> = SyncRun::query()
        .order_by(SyncRun::started_at.desc())
        .order_by(SyncRun::id.desc())
        .limit(10)
        .get()
        .await?
        .into_iter()
        .map(|run| {
            json!({
                "id": run.id,
                "connector": run.connector,
                "status": run.status,
                "startedAt": run.started_at.to_string(),
                "finishedAt": run.finished_at.map(|ts| ts.to_string()),
                "itemsProcessed": run.items_processed,
                "itemsCreated": run.items_created,
                "itemsUpdated": run.items_updated,
                "itemsSkipped": run.items_skipped,
                "errorSummary": run.error_summary,
            })
        })
        .collect();

    let exchange_rates: Vec<_> = ExchangeRate::query()
        .order_by(ExchangeRate::target_currency.asc())
        .get()
        .await?
        .into_iter()
        .map(|row| {
            json!({
                "baseCurrency": row.base_currency,
                "targetCurrency": row.target_currency,
                "rate": row.rate.normalized().to_string(),
                "source": row.source,
                "fetchedAt": row.fetched_at.to_string(),
            })
        })
        .collect();
    let last_fx_sync = load_last_fx_sync().await?;

    let now = laravel::now().timestamp();
    let active_tokens: Vec<_> = AdminApiToken::query()
        .order_by(AdminApiToken::created_at.desc())
        .order_by(AdminApiToken::id.desc())
        .get()
        .await?
        .into_iter()
        .filter(|token| token.expires_at.is_none_or(|exp| exp > now))
        .map(|token| {
            json!({
                "id": token.id,
                "name": token.name,
                "abilities": token.abilities,
                "lastUsedAt": token.last_used_at.map(|ts| ts.to_string()),
                "expiresAt": token.expires_at.map(|ts| ts.to_string()),
                "createdAt": token.created_at.to_string(),
            })
        })
        .collect();

    let stats = json!({
        "totalProducts": total_products,
        "publishedProducts": published_products,
        "draftProducts": draft_products,
        "archivedProducts": archived_products,
        "draftWithoutImages": draft_without_images,
        "totalVariants": total_variants,
        "totalBlogPosts": total_blog_posts,
        "publishedBlogPosts": published_blog_posts,
        "featuredComparisons": featured_comparisons,
        "activeMcpTokens": active_tokens.len(),
    });

    Ok(inertia::render(
        "Admin/Dashboard",
        props! {
            stats => stats,
            draftsWithoutImages => drafts_without_images_dto,
            recentSyncRuns => recent_sync_runs,
            exchangeRates => exchange_rates,
            lastFxSync => last_fx_sync,
            activeTokens => active_tokens,
        },
    ))
}
