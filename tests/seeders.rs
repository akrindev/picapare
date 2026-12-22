use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::Cursor;

use app::models::{
    BlogCategory, BlogPost, BlogStatus, BlogTag, Brand, Category, Comparison, Currency, ExchangeRate, Product,
    ProductBenchmark, ProductImage, ProductReview, ProductStatus, ProductVariant, ReviewPlatform, SpecDefinition,
    SpecGroup, SpecPolarity, User, UserRole, VariantRegionalPrice,
};
use app::seeders;
use image::{ImageFormat, Rgba, RgbaImage};
use laravel::db;
use laravel::http::client;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::Value;
use sha2::{Digest, Sha256};

const LEAF_CATEGORIES: [&str; 6] = ["smartphones", "laptops", "cpus", "gpus", "smart-tvs", "refrigerators"];
const HUB_CATEGORIES: [&str; 2] = ["hardware", "home-appliances"];

fn make_deterministic_png(url: &str) -> Vec<u8> {
    let digest = Sha256::digest(url.as_bytes());
    let mut img = RgbaImage::new(64, 48);
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let r = digest[0].wrapping_add(x as u8);
        let g = digest[1].wrapping_add(y as u8);
        let b = digest[2].wrapping_add((x ^ y) as u8);
        *pixel = Rgba([r, g, b, 255]);
    }
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png)
        .expect("encode deterministic test PNG");
    out.into_inner()
}

#[derive(Debug, Eq, PartialEq)]
struct TableCounts {
    users: u64,
    exchange_rates: u64,
    categories: u64,
    spec_groups: u64,
    spec_definitions: u64,
    brands: u64,
    products: u64,
    variants: u64,
    regional_prices: u64,
    images: u64,
    reviews: u64,
    benchmarks: u64,
    comparisons: u64,
    blog_categories: u64,
    blog_tags: u64,
    blog_posts: u64,
    blog_post_tag: u64,
}

async fn snapshot_counts() -> laravel::Result<TableCounts> {
    let pivot_count = db::table("blog_post_tag").count().await?;
    Ok(TableCounts {
        users: User::query().count().await?,
        exchange_rates: ExchangeRate::query().count().await?,
        categories: Category::query().count().await?,
        spec_groups: SpecGroup::query().count().await?,
        spec_definitions: SpecDefinition::query().count().await?,
        brands: Brand::query().count().await?,
        products: Product::query().count().await?,
        variants: ProductVariant::query().count().await?,
        regional_prices: VariantRegionalPrice::query().count().await?,
        images: ProductImage::query().count().await?,
        reviews: ProductReview::query().count().await?,
        benchmarks: ProductBenchmark::query().count().await?,
        comparisons: Comparison::query().count().await?,
        blog_categories: BlogCategory::query().count().await?,
        blog_tags: BlogTag::query().count().await?,
        blog_posts: BlogPost::query().count().await?,
        blog_post_tag: pivot_count,
    })
}

#[laravel::test]
async fn seeders_are_idempotent_and_populate_all_six_mvp_categories(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let _http = client::fake()
        .with("https://*", |req: &client::Request| {
            let png = make_deterministic_png(req.url());
            client::response()
                .status(200)
                .header("content-type", "image/png")
                .body(png)
        })
        .prevent_stray_requests();

    seeders::database().await?;
    let first_counts = snapshot_counts().await?;

    // Baseline admin + all 5 FX targets from USD
    let admin_count = User::query().filter(User::role.eq(UserRole::Admin)).count().await?;
    assert!(admin_count >= 1, "expected at least 1 admin user");

    let rates = ExchangeRate::query()
        .filter(ExchangeRate::base_currency.eq(Currency::Usd))
        .get()
        .await?;
    let rate_targets: HashSet<Currency> = rates.iter().map(|r| r.target_currency).collect();
    for target in [
        Currency::Idr,
        Currency::Eur,
        Currency::Jpy,
        Currency::Sar,
        Currency::Aed,
    ] {
        assert!(rate_targets.contains(&target), "missing FX target {target:?}");
    }
    assert_eq!(first_counts.exchange_rates, 5);

    // 2 parent hubs + 6 comparable leaf categories
    let categories = Category::all().await?;
    let cat_by_slug: HashMap<&str, &Category> = categories.iter().map(|c| (c.slug.as_str(), c)).collect();
    assert_eq!(categories.len(), 8, "expected 2 hubs + 6 leaf categories");

    for hub_slug in HUB_CATEGORIES {
        let hub = cat_by_slug
            .get(hub_slug)
            .copied()
            .unwrap_or_else(|| panic!("missing hub category `{hub_slug}`"));
        assert!(!hub.is_comparable, "hub `{hub_slug}` must not be comparable");
    }

    let mut leaf_ids = Vec::new();
    for leaf_slug in LEAF_CATEGORIES {
        let leaf = cat_by_slug
            .get(leaf_slug)
            .copied()
            .unwrap_or_else(|| panic!("missing leaf category `{leaf_slug}`"));
        assert!(leaf.is_comparable, "leaf `{leaf_slug}` must be comparable");
        leaf_ids.push(leaf.id);

        let group_count = SpecGroup::query()
            .filter(SpecGroup::category_id.eq(leaf.id))
            .count()
            .await?;
        assert!(group_count >= 4, "leaf `{leaf_slug}` needs >= 4 spec groups");

        let defs = SpecDefinition::query()
            .filter(SpecDefinition::category_id.eq(leaf.id))
            .get()
            .await?;
        assert!(defs.len() >= 12, "leaf `{leaf_slug}` needs >= 12 spec definitions");

        let presets = leaf
            .scoring_presets
            .as_array()
            .expect("scoring_presets must be an array");
        assert!(presets.len() >= 3, "leaf `{leaf_slug}` needs >= 3 scoring presets");

        if matches!(leaf_slug, "smart-tvs" | "refrigerators") {
            let keys: BTreeSet<&str> = defs.iter().map(|d| d.key.as_str()).collect();
            for eprel_key in [
                "eprel_registration_number",
                "energy_class",
                "energy_kwh_year",
                "noise_dba",
            ] {
                assert!(keys.contains(eprel_key), "leaf `{leaf_slug}` missing `{eprel_key}`");
            }
            if leaf_slug == "smart-tvs" {
                let noise_def = defs
                    .iter()
                    .find(|d| d.key == "noise_dba")
                    .expect("smart-tvs must define noise_dba");
                assert_eq!(noise_def.polarity, SpecPolarity::InfoOnly);
                assert_eq!(noise_def.scoring_weight, 0.0);
            }
            if leaf_slug == "refrigerators" {
                for extra in ["net_capacity_l", "fridge_capacity_l", "freezer_capacity_l"] {
                    assert!(keys.contains(extra), "refrigerators missing `{extra}`");
                }
            }
        }
    }

    // >= 6 published products per leaf category (>= 36 total)
    assert!(first_counts.products >= 36, "expected >= 36 products");
    let mut published_product_ids = BTreeSet::new();
    for leaf_slug in LEAF_CATEGORIES {
        let leaf = cat_by_slug[leaf_slug];
        let products = Product::query()
            .filter(Product::category_id.eq(leaf.id) & Product::status.eq(ProductStatus::Published))
            .get()
            .await?;
        assert!(
            products.len() >= 6,
            "leaf `{leaf_slug}` expected >= 6 published products, got {}",
            products.len()
        );

        for product in &products {
            published_product_ids.insert(product.id);
            let overall = product
                .computed_scores
                .get("overall")
                .and_then(Value::as_f64)
                .filter(|n| n.is_finite());
            assert!(
                overall.is_some(),
                "product `{}` missing computed_scores.overall",
                product.slug
            );
            assert!(
                product.data_completeness > 0.0,
                "product `{}` has zero data_completeness",
                product.slug
            );

            let variants = ProductVariant::query()
                .filter(ProductVariant::product_id.eq(product.id))
                .get()
                .await?;
            assert!(
                variants.len() >= 2,
                "product `{}` expected >= 2 variants, got {}",
                product.slug,
                variants.len()
            );
            let default_count = variants.iter().filter(|v| v.is_default).count();
            assert_eq!(
                default_count, 1,
                "product `{}` must have exactly 1 default variant",
                product.slug
            );
            for variant in &variants {
                assert!(
                    variant
                        .computed_scores
                        .get("overall")
                        .and_then(Value::as_f64)
                        .is_some_and(f64::is_finite),
                    "variant `{}/{}` missing computed_scores.overall",
                    product.slug,
                    variant.slug
                );
                let rp_count = VariantRegionalPrice::query()
                    .filter(VariantRegionalPrice::variant_id.eq(variant.id))
                    .count()
                    .await?;
                assert!(
                    rp_count >= 1,
                    "variant `{}/{}` missing regional prices",
                    product.slug,
                    variant.slug
                );
            }

            let images = ProductImage::query()
                .filter(ProductImage::product_id.eq(product.id))
                .get()
                .await?;
            assert!(
                !images.is_empty(),
                "product `{}` must have >= 1 product_images row",
                product.slug
            );
            assert!(
                images.len() >= 2,
                "product `{}` expected >= 2 mirrored images, got {}",
                product.slug,
                images.len()
            );
            for image in &images {
                assert_eq!(image.storage_disk, "public");
                assert!(
                    image.path_or_url.ends_with(".webp") || image.path_or_url.ends_with(".jpg"),
                    "unexpected image key `{}`",
                    image.path_or_url
                );
                assert!(
                    image.alt_text.ja.is_none() && image.alt_text.ar.is_none(),
                    "product `{}` alt_text must not copy English into ja/ar",
                    product.slug
                );
                disk.assert_exists(&image.path_or_url).await;
            }

            let reviews = ProductReview::query()
                .filter(ProductReview::product_id.eq(product.id))
                .get()
                .await?;
            assert!(
                !reviews.is_empty(),
                "product `{}` must have >= 1 product_reviews row",
                product.slug
            );
            assert!(
                reviews.iter().any(|r| matches!(
                    r.platform,
                    ReviewPlatform::Youtube | ReviewPlatform::Tiktok | ReviewPlatform::Instagram
                )),
                "product `{}` expected a YT/TikTok/IG review",
                product.slug
            );
            for review in &reviews {
                assert!(
                    !review.url.contains("v=pcp"),
                    "product `{}` still has placeholder review URL `{}`",
                    product.slug,
                    review.url
                );
                assert!(
                    review.verdict_summary.ja.is_none() && review.verdict_summary.ar.is_none(),
                    "product `{}` verdict_summary must not copy English into ja/ar",
                    product.slug
                );
            }
        }
    }

    assert!(first_counts.benchmarks > 0, "expected seeded benchmarks");

    // Surface Laptop 7 base_specs and product-level benchmark must match default xplus variant.
    let surface = Product::query()
        .filter(Product::slug.eq("microsoft-surface-laptop-7"))
        .first_or_fail()
        .await?;
    assert_eq!(
        surface.base_specs.get("geekbench_multi").and_then(Value::as_i64),
        Some(13200)
    );
    let surface_benches = ProductBenchmark::query()
        .filter(ProductBenchmark::product_id.eq(surface.id))
        .get()
        .await?;
    let base_bench = surface_benches
        .iter()
        .find(|b| b.variant_id.is_none())
        .expect("expected product-level benchmark on Surface Laptop 7");
    assert_eq!(base_bench.score, 13200.0);
    let elite_variant = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(surface.id) & ProductVariant::slug.eq("xelite-16-1tb"))
        .first_or_fail()
        .await?;
    let elite_bench = surface_benches
        .iter()
        .find(|b| b.variant_id == Some(elite_variant.id))
        .expect("expected xelite variant benchmark on Surface Laptop 7");
    assert_eq!(elite_bench.score, 14600.0);

    // Featured comparisons: >= 6 (at least 1 per leaf category)
    let featured = Comparison::query()
        .filter(Comparison::is_featured.eq(true))
        .get()
        .await?;
    assert!(featured.len() >= 6, "expected >= 6 featured comparisons");
    let featured_cat_ids: BTreeSet<u64> = featured.iter().map(|c| c.category_id).collect();
    for leaf_id in leaf_ids {
        assert!(
            featured_cat_ids.contains(&leaf_id),
            "missing featured comparison for category_id={leaf_id}"
        );
    }

    // Blog taxonomy + localized posts linked to products and featured comparisons
    assert_eq!(first_counts.blog_categories, 3, "expected 3 blog categories");
    assert_eq!(first_counts.blog_tags, 8, "expected 8 blog tags");
    assert_eq!(first_counts.blog_posts, 6, "expected 6 blog posts");
    assert!(first_counts.blog_post_tag >= 6, "expected blog post tags");

    let featured_slugs: BTreeSet<&str> = featured.iter().map(|c| c.short_slug.as_str()).collect();
    let posts = BlogPost::all().await?;
    for post in &posts {
        assert_eq!(post.status, BlogStatus::Published);
        assert!(
            post.title.id.is_some() && post.title.en.is_some() && post.title.ja.is_some() && post.title.ar.is_some()
        );
        assert!(
            post.body_markdown.id.is_some()
                && post.body_markdown.en.is_some()
                && post.body_markdown.ja.is_some()
                && post.body_markdown.ar.is_some()
        );
        let rel_products = post
            .related_product_ids
            .as_array()
            .expect("related_product_ids must be an array");
        assert!(!rel_products.is_empty(), "post `{}` must link products", post.slug);
        for pid in rel_products {
            let id = pid.as_u64().expect("product id must be u64");
            assert!(
                published_product_ids.contains(&id),
                "post `{}` links unknown product {id}",
                post.slug
            );
        }
        let cmp_slug = post
            .related_comparison_slug
            .as_deref()
            .expect("post must link a featured comparison");
        assert!(
            featured_slugs.contains(cmp_slug),
            "post `{}` links unknown comparison `{cmp_slug}`",
            post.slug
        );
    }

    // Manually drafting an existing product must be preserved on re-seed.
    let mut drafted = Product::query()
        .filter(Product::slug.eq("oneplus-13"))
        .first_or_fail()
        .await?;
    laravel::model::update!(drafted {
        status: ProductStatus::Draft,
    })
    .await?;

    // Idempotency: run full seeder a second time and confirm exact zero duplicates.
    seeders::database().await?;
    let second_counts = snapshot_counts().await?;
    assert_eq!(
        second_counts, first_counts,
        "re-running seeders created duplicate or divergent rows"
    );
    let reloaded = Product::find_or_fail(drafted.id).await?;
    assert_eq!(
        reloaded.status,
        ProductStatus::Draft,
        "re-seeding must not republish a manually drafted product"
    );

    Ok(())
}
