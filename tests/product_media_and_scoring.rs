use std::io::Cursor;

use app::actions::media::{
    MAX_IMAGE_BYTES, assert_safe_public_url, compress_image, delete_image, mirror_blog_cover, mirror_from_url,
    store_blog_cover_bytes,
};
use app::actions::products::{BenchmarkInput, UpsertProductInput, upsert_product};
use app::actions::reviews::{ReviewInput, parse_review_url, upsert_review};
use app::actions::scoring::recompute_category_scores;
use app::actions::variants::{VariantInput, VariantRegionalPriceInput, effective_specs, upsert_variant};
use app::jobs::MirrorProductImageJob;
use app::models::{
    Brand, Category, Currency, LocalizedText, Product, ProductBenchmark, ProductImage, ProductReview, ProductStatus,
    ProductVariant, ReviewPlatform, SpecDataType, SpecDefinition, SpecGroup, SpecPolarity,
};
use image::{ImageFormat, Rgba, RgbaImage};
use laravel::http::client;
use laravel::model::create;
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;
use serde_json::json;
use sha2::{Digest, Sha256};

fn make_png(width: u32, height: u32, seed: u8) -> Vec<u8> {
    let mut img = RgbaImage::new(width, height);
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let r = ((x as u32).wrapping_add(seed as u32) % 256) as u8;
        let g = ((y as u32).wrapping_mul(3).wrapping_add(seed as u32) % 256) as u8;
        let b = ((x as u32 ^ y as u32).wrapping_add(seed as u32) % 256) as u8;
        *pixel = Rgba([r, g, b, 255]);
    }

    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png).expect("encode test PNG");
    out.into_inner()
}

#[test]
fn compress_image_downscales_oversized_png_to_webp_under_1600px() {
    let oversized_png = make_png(2400, 1200, 17);
    let compressed = compress_image(&oversized_png).expect("compress oversized PNG");

    assert_eq!(compressed.ext, "webp");
    assert_eq!(compressed.mime_type, "image/webp");
    assert_eq!(compressed.content_hash, hex::encode(Sha256::digest(&compressed.bytes)));

    let decoded = image::load_from_memory(&compressed.bytes).expect("decode compressed WebP");
    assert_eq!(decoded.width(), 1600);
    assert_eq!(decoded.height(), 800);

    let small_png = make_png(640, 480, 99);
    let small_compressed = compress_image(&small_png).expect("compress small PNG");
    let small_decoded = image::load_from_memory(&small_compressed.bytes).expect("decode small WebP");
    assert_eq!(small_decoded.width(), 640);
    assert_eq!(small_decoded.height(), 480);

    assert!(compress_image(b"not-an-image").is_err());
    assert!(compress_image(&vec![0_u8; MAX_IMAGE_BYTES + 1]).is_err());
}

#[laravel::test]
async fn mirror_from_url_rejects_ssrf_non_https_bad_mime_and_oversized_payload_without_writing_storage(
    _app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let product = Product::factory().create().await?;
    let huge_body = vec![0_u8; MAX_IMAGE_BYTES + 1];

    let http = client::fake()
        .with(
            "example.com/bad-mime.png",
            client::response()
                .status(200)
                .header("content-type", "text/html; charset=utf-8")
                .body("<html>not an image</html>"),
        )
        .with(
            "example.com/unsupported-avif.avif",
            client::response()
                .status(200)
                .header("content-type", "image/avif")
                .body(vec![0_u8; 64]),
        )
        .with(
            "example.com/too-large.png",
            client::response()
                .status(200)
                .header("content-type", "image/png")
                .body(huge_body),
        )
        .with(
            "example.com/redirect-ssrf.png",
            client::response()
                .status(302)
                .header("location", "https://169.254.169.254/latest/meta-data"),
        )
        .prevent_stray_requests();

    let blocked_urls = [
        "http://example.com/photo.png",
        "https://127.0.0.1/x.png",
        "https://169.254.169.254/x.png",
        "https://10.0.0.5/x.png",
        "https://0.1.2.3/x.png",
        "https://240.0.0.1/x.png",
        "https://[::1]/x.png",
        "https://[::ffff:127.0.0.1]/x.png",
        "https://[64:ff9b::127.0.0.1]/x.png",
        "https://[2002:7f00:0001::]/x.png",
        "https://[2001:0::1]/x.png",
        "https://localhost/x.png",
        "https://example.com/redirect-ssrf.png",
        "https://example.com/bad-mime.png",
        "https://example.com/unsupported-avif.avif",
        "https://example.com/too-large.png",
    ];

    let client = client::Client::new();
    for url in blocked_urls {
        let result = mirror_from_url(
            &product,
            None,
            url,
            LocalizedText::default(),
            false,
            0,
            &client,
            "public",
        )
        .await;
        assert!(result.is_err(), "expected rejection for URL: {url}");
    }

    assert!(assert_safe_public_url("https://example.com/ok.png").await.is_ok());
    assert!(assert_safe_public_url("https://169.254.169.254/meta").await.is_err());

    let stored_files: Vec<String> = disk.all_files("").try_collect().await?;
    assert!(
        stored_files.is_empty(),
        "expected empty storage disk after rejected fetches, got {stored_files:?}"
    );
    assert_eq!(ProductImage::query().count().await?, 0);

    // Ensure SSRF URLs never triggered outgoing HTTP requests
    http.assert_not_sent(|req| req.url().contains("127.0.0.1"));
    http.assert_not_sent(|req| req.url().contains("169.254.169.254"));
    http.assert_not_sent(|req| req.url().starts_with("http://"));

    Ok(())
}

#[laravel::test]
async fn mirror_from_url_compresses_deduplicates_by_content_hash_and_stores_canonical_key(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let product = Product::factory().create().await?;
    let category = Category::find_or_fail(product.category_id).await?;
    let png = make_png(1800, 900, 42);
    let expected = compress_image(&png).expect("pre-compress expected PNG");
    let expected_key = format!(
        "products/{}/{}/{}.{}",
        category.slug, product.slug, expected.content_hash, expected.ext
    );

    let _http = client::fake()
        .with(
            "example.com/product-a.png",
            client::response()
                .status(200)
                .header("content-type", "image/png")
                .body(png.clone()),
        )
        .with(
            "example.com/product-a-copy.png",
            client::response()
                .status(200)
                .header("content-type", "image/png")
                .body(png.clone()),
        )
        .with(
            "example.com/blog-cover.png",
            client::response()
                .status(200)
                .header("content-type", "image/png")
                .body(png.clone()),
        )
        .prevent_stray_requests();

    let client = client::Client::new();
    let alt = LocalizedText {
        en: Some("Front view".to_owned()),
        ..Default::default()
    };

    let first = mirror_from_url(
        &product,
        None,
        "https://example.com/product-a.png",
        alt.clone(),
        true,
        0,
        &client,
        "public",
    )
    .await?;

    assert_eq!(first.storage_disk, "public");
    assert_eq!(first.content_hash, expected.content_hash);
    assert_eq!(first.path_or_url, expected_key);
    assert!(first.is_primary);
    disk.assert_exists(&expected_key).await;

    let duplicate = mirror_from_url(
        &product,
        None,
        "https://example.com/product-a-copy.png",
        alt,
        false,
        1,
        &client,
        "public",
    )
    .await?;

    assert_eq!(duplicate.id, first.id);
    assert_eq!(
        ProductImage::query()
            .filter(ProductImage::product_id.eq(product.id))
            .count()
            .await?,
        1
    );

    let stored_files: Vec<String> = disk.all_files("products").try_collect().await?;
    assert_eq!(stored_files, vec![expected_key]);

    // Blog cover storage & mirroring
    let cover_key = store_blog_cover_bytes("launch-guide", &png, "public").await?;
    let expected_cover_key = format!("blog/launch-guide/{}.{}", expected.content_hash, expected.ext);
    assert_eq!(cover_key, expected_cover_key);
    disk.assert_exists(&expected_cover_key).await;

    let mirrored_cover_key = mirror_blog_cover(
        "launch-guide-mirror",
        "https://example.com/blog-cover.png",
        &client,
        "public",
    )
    .await?;
    assert_eq!(
        mirrored_cover_key,
        format!("blog/launch-guide-mirror/{}.{}", expected.content_hash, expected.ext)
    );
    disk.assert_exists(&mirrored_cover_key).await;

    // Job dispatches cleanly and deduplicates
    app.job(MirrorProductImageJob {
        product_id: product.id,
        variant_id: None,
        source_url: "https://example.com/product-a.png".to_owned(),
        alt_text: LocalizedText::default(),
        is_primary: false,
        sort_order: 2,
    })
    .await
    .assert_succeeded();
    assert_eq!(
        ProductImage::query()
            .filter(ProductImage::product_id.eq(product.id))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn product_cannot_publish_without_images_and_cannot_delete_last_published_image(
    _app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let category = create!(Category {
        slug: "smartphones",
        name: (LocalizedText {
            en: Some("Smartphones".to_owned()),
            ..Default::default()
        }),
    })
    .await?;
    let group = create!(SpecGroup {
        category: &category,
        slug: "battery",
        name: (LocalizedText {
            en: Some("Battery".to_owned()),
            ..Default::default()
        }),
        score_weight: 1.0,
    })
    .await?;
    create!(SpecDefinition {
        category: &category,
        spec_group: &group,
        key: "battery_mah",
        label: (LocalizedText {
            en: Some("Battery".to_owned()),
            ..Default::default()
        }),
        data_type: SpecDataType::Integer,
        polarity: SpecPolarity::HigherBetter,
        scoring_weight: 1.0,
    })
    .await?;

    // Reject publishing a new product without images
    let publish_new_err = upsert_product(UpsertProductInput {
        category_slug: "smartphones".to_owned(),
        brand_slug: "acme".to_owned(),
        brand_name: Some("Acme".to_owned()),
        slug: Some("acme-one".to_owned()),
        canonical_key: "acme:one".to_owned(),
        model_code: "ONE".to_owned(),
        name: "Acme One".to_owned(),
        status: Some(ProductStatus::Published),
        base_specs: json!({ "battery_mah": 5000 }),
        ..Default::default()
    })
    .await;
    assert!(publish_new_err.is_err());

    // Reject unknown spec key
    let unknown_spec_err = upsert_product(UpsertProductInput {
        category_slug: "smartphones".to_owned(),
        brand_slug: "acme".to_owned(),
        brand_name: Some("Acme".to_owned()),
        slug: Some("acme-bad".to_owned()),
        canonical_key: "acme:bad".to_owned(),
        model_code: "BAD".to_owned(),
        name: "Acme Bad".to_owned(),
        base_specs: json!({ "does_not_exist": 42 }),
        ..Default::default()
    })
    .await;
    assert!(unknown_spec_err.is_err());

    // Create draft product (auto-upserts Brand), lock edited fields, upsert benchmark
    let draft = upsert_product(UpsertProductInput {
        category_slug: "smartphones".to_owned(),
        brand_slug: "acme".to_owned(),
        brand_name: Some("Acme Corp".to_owned()),
        slug: Some("acme-one".to_owned()),
        canonical_key: "acme:one".to_owned(),
        model_code: "ONE".to_owned(),
        name: "Acme One".to_owned(),
        status: Some(ProductStatus::Draft),
        base_specs: json!({ "battery_mah": 5000 }),
        spec_provenance: json!({ "battery_mah": "official" }),
        benchmarks: vec![BenchmarkInput {
            variant_slug: None,
            suite: "geekbench6".to_owned(),
            metric: "single_core".to_owned(),
            score: 2100.0,
            unit: Some("pts".to_owned()),
            source: "lab".to_owned(),
            tested_at: None,
        }],
        lock_edited_fields: true,
        ..Default::default()
    })
    .await?;

    assert_eq!(Brand::query().filter(Brand::slug.eq("acme")).count().await?, 1);
    assert_eq!(
        ProductBenchmark::query()
            .filter(ProductBenchmark::product_id.eq(draft.id))
            .count()
            .await?,
        1
    );
    let locked: Vec<String> = serde_json::from_value(draft.locked_fields.clone())?;
    assert!(locked.contains(&"name".to_owned()));
    assert!(locked.contains(&"specs.battery_mah".to_owned()));

    // Still cannot publish draft without image
    let publish_draft_err = upsert_product(UpsertProductInput {
        category_slug: "smartphones".to_owned(),
        brand_slug: "acme".to_owned(),
        canonical_key: "acme:one".to_owned(),
        model_code: "ONE".to_owned(),
        name: "Acme One".to_owned(),
        status: Some(ProductStatus::Published),
        ..Default::default()
    })
    .await;
    assert!(publish_draft_err.is_err());

    // Mirror two images, publish, then verify last image cannot be deleted
    let png1 = make_png(800, 600, 1);
    let png2 = make_png(800, 600, 2);
    let _http = client::fake()
        .with(
            "example.com/img1.png",
            client::response()
                .status(200)
                .header("content-type", "image/png")
                .body(png1),
        )
        .with(
            "example.com/img2.png",
            client::response()
                .status(200)
                .header("content-type", "image/png")
                .body(png2),
        )
        .prevent_stray_requests();
    let client = client::Client::new();

    let img1 = mirror_from_url(
        &draft,
        None,
        "https://example.com/img1.png",
        LocalizedText::default(),
        true,
        0,
        &client,
        "public",
    )
    .await?;
    let img2 = mirror_from_url(
        &draft,
        None,
        "https://example.com/img2.png",
        LocalizedText::default(),
        false,
        1,
        &client,
        "public",
    )
    .await?;

    let published = upsert_product(UpsertProductInput {
        category_slug: "smartphones".to_owned(),
        brand_slug: "acme".to_owned(),
        canonical_key: "acme:one".to_owned(),
        model_code: "ONE".to_owned(),
        name: "Acme One".to_owned(),
        status: Some(ProductStatus::Published),
        ..Default::default()
    })
    .await?;
    assert_eq!(published.status, ProductStatus::Published);

    // Deleting second image succeeds and removes file from disk
    delete_image(img2.id).await?;
    disk.assert_missing(&img2.path_or_url).await;

    // Deleting the last image of a published product is rejected
    assert!(delete_image(img1.id).await.is_err());
    disk.assert_exists(&img1.path_or_url).await;
    assert_eq!(
        ProductImage::query()
            .filter(ProductImage::product_id.eq(published.id))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn review_parser_normalizes_youtube_tiktok_instagram_urls_and_deduplicates(
    _app: Application,
) -> laravel::Result<()> {
    let yt_watch = parse_review_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ&utm_source=x&si=abc&fbclid=zzz")?;
    let yt_short = parse_review_url("https://youtu.be/dQw4w9WgXcQ?si=share123")?;
    assert_eq!(yt_watch.platform, ReviewPlatform::Youtube);
    assert_eq!(yt_watch.canonical_url, "https://www.youtube.com/watch?v=dQw4w9WgXcQ");
    assert_eq!(yt_watch.embed_id.as_deref(), Some("dQw4w9WgXcQ"));
    assert_eq!(
        yt_watch.thumbnail_url.as_deref(),
        Some("https://img.youtube.com/vi/dQw4w9WgXcQ/hqdefault.jpg")
    );
    assert_eq!(yt_watch, yt_short);

    let tt = parse_review_url("https://www.tiktok.com/@reviewer/video/7345678901234567890?utm_medium=social&si=1")?;
    assert_eq!(tt.platform, ReviewPlatform::Tiktok);
    assert_eq!(
        tt.canonical_url,
        "https://www.tiktok.com/@reviewer/video/7345678901234567890"
    );
    assert_eq!(tt.embed_id.as_deref(), Some("7345678901234567890"));

    let ig = parse_review_url("https://www.instagram.com/reels/C5xyz123AbC/?igsh=abc&utm_source=ig&fbclid=9")?;
    assert_eq!(ig.platform, ReviewPlatform::Instagram);
    assert_eq!(ig.canonical_url, "https://www.instagram.com/reel/C5xyz123AbC/");
    assert_eq!(ig.embed_id.as_deref(), Some("C5xyz123AbC"));

    let product = Product::factory().create().await?;
    let first = upsert_review(
        product.id,
        ReviewInput {
            url: "https://www.youtube.com/watch?v=dQw4w9WgXcQ&utm_source=twitter".to_owned(),
            title: "Initial Review".to_owned(),
            creator_name: Some("TechLab".to_owned()),
            ..Default::default()
        },
    )
    .await?;
    let second = upsert_review(
        product.id,
        ReviewInput {
            url: "https://youtu.be/dQw4w9WgXcQ?si=copy".to_owned(),
            title: "Updated Review Title".to_owned(),
            creator_name: Some("TechLab".to_owned()),
            ..Default::default()
        },
    )
    .await?;

    assert_eq!(first.id, second.id);
    assert_eq!(second.title, "Updated Review Title");
    assert_eq!(
        second.thumbnail_url.as_deref(),
        Some("https://img.youtube.com/vi/dQw4w9WgXcQ/hqdefault.jpg")
    );
    assert_eq!(
        ProductReview::query()
            .filter(ProductReview::product_id.eq(product.id))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn variant_merge_overrides_base_specs_without_mutating_product_base(_app: Application) -> laravel::Result<()> {
    let base = json!({
        "ram_gb": 8,
        "storage_gb": 128,
        "battery_mah": 5000,
        "display": {
            "panel": "oled",
            "refresh_hz": 60,
            "nits": 1000,
        },
    });
    let overrides = json!({
        "ram_gb": 16,
        "storage_gb": 512,
        "display": {
            "refresh_hz": 120,
        },
    });

    let merged = effective_specs(&base, &overrides);
    assert_eq!(merged["ram_gb"], 16);
    assert_eq!(merged["storage_gb"], 512);
    assert_eq!(merged["battery_mah"], 5000);
    assert_eq!(merged["display"]["panel"], "oled");
    assert_eq!(merged["display"]["refresh_hz"], 120);
    assert_eq!(merged["display"]["nits"], 1000);
    assert_eq!(base["ram_gb"], 8);
    assert_eq!(base["storage_gb"], 128);
    assert_eq!(base["display"]["refresh_hz"], 60);

    let base_for_factory = base.clone();
    let product = Product::factory()
        .state(move |p, _| p.base_specs(base_for_factory.clone()))
        .create()
        .await?;

    let v1 = upsert_variant(
        &product,
        VariantInput {
            slug: "8-128".to_owned(),
            label: "8GB / 128GB".to_owned(),
            is_default: true,
            base_price_usd_cents: 69_900,
            spec_overrides: json!({}),
            sort_order: 0,
            regional_prices: vec![VariantRegionalPriceInput {
                currency: Currency::Idr,
                amount_minor: 10_999_000,
                source: "manual".to_owned(),
            }],
            ..Default::default()
        },
    )
    .await?;
    assert!(v1.is_default);

    let v2 = upsert_variant(
        &product,
        VariantInput {
            slug: "16-512".to_owned(),
            label: "16GB / 512GB".to_owned(),
            is_default: true,
            base_price_usd_cents: 89_900,
            spec_overrides: overrides.clone(),
            sort_order: 1,
            ..Default::default()
        },
    )
    .await?;
    assert!(v2.is_default);

    let reloaded_v1 = ProductVariant::find_or_fail(v1.id).await?;
    assert!(!reloaded_v1.is_default);

    let reloaded_product = Product::find_or_fail(product.id).await?;
    assert_eq!(reloaded_product.base_specs, base);

    let merged_v2 = effective_specs(&reloaded_product.base_specs, &v2.spec_overrides);
    assert_eq!(merged_v2["ram_gb"], 16);
    assert_eq!(merged_v2["battery_mah"], 5000);

    Ok(())
}

#[laravel::test]
async fn scoring_treats_missing_specs_as_null_not_zero_and_uses_default_variant_percentile_pool(
    _app: Application,
) -> laravel::Result<()> {
    let category = create!(Category {
        slug: "laptops",
        name: (LocalizedText {
            en: Some("Laptops".to_owned()),
            ..Default::default()
        }),
    })
    .await?;

    let perf_group = create!(SpecGroup {
        category: &category,
        slug: "performance",
        name: (LocalizedText {
            en: Some("Performance".to_owned()),
            ..Default::default()
        }),
        score_weight: 2.0,
    })
    .await?;
    let port_group = create!(SpecGroup {
        category: &category,
        slug: "portability",
        name: (LocalizedText {
            en: Some("Portability".to_owned()),
            ..Default::default()
        }),
        score_weight: 1.0,
    })
    .await?;

    create!(SpecDefinition {
        category: &category,
        spec_group: &perf_group,
        key: "cpu_score",
        label: (LocalizedText {
            en: Some("CPU Score".to_owned()),
            ..Default::default()
        }),
        data_type: SpecDataType::Number,
        polarity: SpecPolarity::HigherBetter,
        scoring_weight: 1.0,
        norm_config: json!({ "mode": "percentile" }),
    })
    .await?;
    create!(SpecDefinition {
        category: &category,
        spec_group: &port_group,
        key: "weight_g",
        label: (LocalizedText {
            en: Some("Weight".to_owned()),
            ..Default::default()
        }),
        data_type: SpecDataType::Number,
        polarity: SpecPolarity::LowerBetter,
        scoring_weight: 1.0,
        norm_config: json!({ "mode": "percentile" }),
    })
    .await?;

    let category_id = category.id;

    // Published product A: complete specs (cpu_score 1000, weight 1200g -> lighter is better)
    let prod_a = Product::factory()
        .published()
        .state(move |p, _| {
            p.category_id(category_id)
                .base_specs(json!({ "cpu_score": 1000, "weight_g": 1200 }))
        })
        .create()
        .await?;
    create!(ProductVariant {
        product: &prod_a,
        slug: "base",
        label: "Base",
        is_default: true,
        base_price_usd_cents: 100_000,
    })
    .await?;
    // Non-default extreme variant must NOT pollute the percentile pool
    create!(ProductVariant {
        product: &prod_a,
        slug: "extreme",
        label: "Extreme",
        is_default: false,
        base_price_usd_cents: 300_000,
        spec_overrides: json!({ "cpu_score": 99999 }),
    })
    .await?;

    // Published product B: missing weight_g (null != 0), higher cpu_score 2000
    let prod_b = Product::factory()
        .published()
        .state(move |p, _| p.category_id(category_id).base_specs(json!({ "cpu_score": 2000 })))
        .create()
        .await?;
    create!(ProductVariant {
        product: &prod_b,
        slug: "base",
        label: "Base",
        is_default: true,
        base_price_usd_cents: 120_000,
    })
    .await?;

    // Draft extreme outlier must NOT pollute the percentile pool
    let prod_draft = Product::factory()
        .state(move |p, _| {
            p.category_id(category_id)
                .status(ProductStatus::Draft)
                .base_specs(json!({ "cpu_score": 50000, "weight_g": 100 }))
        })
        .create()
        .await?;
    create!(ProductVariant {
        product: &prod_draft,
        slug: "base",
        label: "Base",
        is_default: true,
        base_price_usd_cents: 150_000,
    })
    .await?;

    let scored_count = recompute_category_scores(category.id).await?;
    assert_eq!(scored_count, 3);

    let a = Product::find_or_fail(prod_a.id).await?;
    let b = Product::find_or_fail(prod_b.id).await?;

    // Pool for cpu_score = [1000, 2000] (draft 50000 and non-default 99999 excluded):
    // mid-rank percentile -> A = 25.0, B = 75.0
    assert_eq!(a.computed_scores["groups"]["performance"], json!(25.0));
    assert_eq!(b.computed_scores["groups"]["performance"], json!(75.0));

    // Pool for weight_g = [1200] (only A published has weight_g; draft 100 excluded):
    // A gets 50.0 (only member, mid-rank), B has null (NOT 0.0!)
    assert_eq!(a.computed_scores["groups"]["portability"], json!(50.0));
    assert!(b.computed_scores["groups"]["portability"].is_null());

    // B's overall score renormalizes over available performance group only -> 75.0 (NOT penalized by missing portability)
    assert_eq!(b.computed_scores["overall"], json!(75.0));
    assert_eq!(b.data_completeness, 50.0);
    assert_eq!(a.data_completeness, 100.0);

    // Check variant-level scores for extreme variant (cpu_score 99999 beats published pool [1000, 2000] -> 100.0)
    let extreme_variant = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(prod_a.id) & ProductVariant::slug.eq("extreme"))
        .first_or_fail()
        .await?;
    assert_eq!(extreme_variant.computed_scores["groups"]["performance"], json!(100.0));

    Ok(())
}
