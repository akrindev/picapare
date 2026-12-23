use app::actions::admin_tokens::hash_token;
use app::models::{
    AdminApiToken, BlogCategory, BlogPost, BlogStatus, BlogTag, Category, Comparison, LocalizedText, Product,
    ProductBenchmark, ProductImage, ProductReview, ProductStatus, ProductVariant, ReviewPlatform, SpecDataType,
    SpecDefinition, SpecGroup, SpecPolarity, SyncRun, SyncStatus, User, VariantRegionalPrice,
};
use image::{ImageFormat, Rgba, RgbaImage};
use laravel::http::client::{self, Attachment};
use laravel::model::create;
use laravel::queue;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use std::io::Cursor;

fn make_png(width: u32, height: u32, seed: u8) -> Vec<u8> {
    let mut img = RgbaImage::new(width, height);
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let r = (x.wrapping_add(u32::from(seed)) % 256) as u8;
        let g = (y.wrapping_mul(3).wrapping_add(u32::from(seed)) % 256) as u8;
        let b = ((x ^ y).wrapping_add(u32::from(seed)) % 256) as u8;
        *pixel = Rgba([r, g, b, 255]);
    }

    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png).expect("encode test PNG");
    out.into_inner()
}

fn app_with_sync_sources() -> Application {
    app::testing::configure()
        .with_envs([
            ("PICAPARE_FX_API_URL", "https://example.com/fx.json"),
            ("PICAPARE_FEED_SOURCE", "https://example.com/feed.json"),
        ])
        .create()
}

async fn seed_phone_category() -> laravel::Result<Category> {
    let phones = create!(Category {
        slug: "smartphones",
        name: (LocalizedText {
            en: Some("Smartphones".to_owned()),
            id: Some("Ponsel".to_owned()),
            ..Default::default()
        }),
        is_comparable: true,
        scoring_presets: json!([
            { "slug": "balanced", "label": "Balanced", "weights": { "perf": 1.0 } }
        ]),
        sort_order: 1,
    })
    .await?;

    let group = create!(SpecGroup {
        category_id: phones.id,
        slug: "perf",
        name: (LocalizedText {
            en: Some("Performance".to_owned()),
            ..Default::default()
        }),
        score_weight: 1.0,
        sort_order: 1,
    })
    .await?;

    create!(SpecDefinition {
        category_id: phones.id,
        spec_group_id: group.id,
        key: "ram_gb",
        label: (LocalizedText {
            en: Some("RAM".to_owned()),
            ..Default::default()
        }),
        data_type: SpecDataType::Integer,
        unit: Some("GB".to_owned()),
        polarity: SpecPolarity::HigherBetter,
        scoring_weight: 1.0,
        norm_config: json!({ "mode": "min_max", "min": 4.0, "max": 24.0 }),
        is_key_spec: true,
        is_chartable: true,
        is_filterable: true,
        sort_order: 1,
    })
    .await?;

    create!(SpecDefinition {
        category_id: phones.id,
        spec_group_id: group.id,
        key: "battery_mah",
        label: (LocalizedText {
            en: Some("Battery".to_owned()),
            ..Default::default()
        }),
        data_type: SpecDataType::Integer,
        unit: Some("mAh".to_owned()),
        polarity: SpecPolarity::HigherBetter,
        scoring_weight: 1.0,
        norm_config: json!({ "mode": "min_max", "min": 3000.0, "max": 6000.0 }),
        is_key_spec: true,
        is_chartable: true,
        is_filterable: true,
        sort_order: 2,
    })
    .await?;

    Ok(phones)
}

#[laravel::test]
async fn guest_is_redirected_to_admin_login_and_non_admin_gets_403(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;

    app.get("/admin").await.assert_redirect_to("/admin/login");
    app.get("/admin/products").await.assert_redirect_to("/admin/login");
    app.get("/admin/mcp-tokens").await.assert_redirect_to("/admin/login");
    app.post("/admin/products")
        .json(json!({ "name": "Blocked" }))
        .await
        .assert_unauthorized();

    app.get("/admin").acting_as(&member).await.assert_forbidden();
    app.get("/admin/products").acting_as(&member).await.assert_forbidden();
    app.get("/admin/mcp-tokens").acting_as(&member).await.assert_forbidden();
    app.post("/admin/sync")
        .acting_as(&member)
        .form([("connector", "exchange_rates")])
        .await
        .assert_forbidden();

    let login_page = app.get("/admin/login").await.assert_ok().assert_inertia();
    assert_eq!(login_page.page().component, "Admin/Login");

    let dashboard = app.get("/admin").acting_as(&admin).await.assert_ok().assert_inertia();
    assert_eq!(dashboard.page().component, "Admin/Dashboard");
    dashboard.has("stats").has("recentSyncRuns").has("exchangeRates");

    Ok(())
}

#[laravel::test]
async fn admin_login_throttles_after_five_failed_attempts(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory().admin() {
        email: "admin@example.com",
        password: "secret-password",
    })
    .await?;
    let member = create!(User::factory() {
        email: "member@example.com",
        password: "secret-password",
    })
    .await?;

    // Valid non-admin credentials are rejected at /admin/login without keeping a session.
    app.post("/admin/login")
        .from("/admin/login")
        .form([("email", member.email.as_str()), ("password", "secret-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    for _ in 0..5 {
        app.post("/admin/login")
            .from("/admin/login")
            .form([("email", admin.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_redirect_back_with_errors(&["email"])
            .assert_invalid_messages(&[("email", "do not match")])
            .assert_guest();
    }

    // Sixth attempt is throttled by auth.attempt(...).throttle(Limit::per_minute(5)).
    app.post("/admin/login")
        .from("/admin/login")
        .form([("email", admin.email.as_str()), ("password", "secret-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "Too many")])
        .assert_guest();

    app.travel(61.seconds());

    let login = app
        .post("/admin/login")
        .from("/admin/login")
        .form([("email", admin.email.as_str()), ("password", "secret-password")])
        .await;
    login.assert_redirect_to("/admin").assert_authenticated_as(&admin);

    app.get("/admin").with_cookies_from(&login).await.assert_ok();

    let logout = app.post("/admin/logout").with_cookies_from(&login).await;
    logout.assert_redirect_to("/admin/login").assert_guest();

    Ok(())
}

#[laravel::test]
async fn admin_login_redirects_to_https_behind_a_trusted_proxy(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory().admin() {
        email: "admin@example.com",
        password: "secret-password",
    })
    .await?;

    // Traefik terminates TLS and calls the app over plain HTTP from the Docker
    // network, describing the original request in X-Forwarded-* headers.
    let login = app
        .post("/admin/login")
        .from("/admin/login")
        .with_ip([172, 18, 0, 4])
        .header("x-forwarded-for", "203.0.113.7")
        .header("x-forwarded-proto", "https")
        .form([("email", admin.email.as_str()), ("password", "secret-password")])
        .await;

    login.assert_authenticated_as(&admin);
    let location = login.header("location").expect("login redirects");
    assert!(
        location.starts_with("https://") && location.ends_with("/admin"),
        "expected an https redirect to /admin, got {location}"
    );

    Ok(())
}

#[laravel::test]
async fn admin_can_crud_product_variant_compressed_upload_url_mirror_review_and_benchmark(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;
    let _phones = seed_phone_category().await?;

    let remote_png = make_png(1920, 1080, 7);
    let _http = client::fake()
        .with(
            "example.com/pixel-hero.png",
            client::response()
                .status(200)
                .header("content-type", "image/png")
                .body(remote_png),
        )
        .prevent_stray_requests();

    // 1. Create product (draft) with dynamic specs; verify locked_fields & score computation.
    let create_res = app
        .post("/admin/products")
        .acting_as(&admin)
        .json(json!({
            "category_slug": "smartphones",
            "brand_slug": "google",
            "brand_name": "Google",
            "canonical_key": "google:pixel-9-pro",
            "gtin": "0840244700011",
            "model_code": "GPX9P",
            "name": "Pixel 9 Pro",
            "summary": { "en": "Compact flagship camera phone." },
            "release_date": "2024-08-22",
            "status": "draft",
            "base_specs": { "ram_gb": 16, "battery_mah": 4700 },
            "spec_provenance": { "ram_gb": "official", "battery_mah": "lab_tested" }
        }))
        .await;
    create_res.assert_redirect();

    let product = Product::query()
        .filter(Product::canonical_key.eq("google:pixel-9-pro"))
        .first_or_fail()
        .await?;
    assert_eq!(product.status, ProductStatus::Draft);
    assert_eq!(product.gtin.as_deref(), Some("0840244700011"));
    assert!(product.release_date.is_some());
    let locked = product.locked_fields.as_array().expect("locked_fields array");
    assert!(locked.iter().any(|v| v == "specs.ram_gb"));

    // Duplicate GTIN on POST /admin/products is rejected with 422 instead of overwriting.
    app.post("/admin/products")
        .acting_as(&admin)
        .json(json!({
            "category_slug": "smartphones",
            "brand_slug": "google",
            "canonical_key": "google:pixel-9-pro-dup",
            "gtin": "0840244700011",
            "model_code": "GPX9P-DUP",
            "name": "Duplicate GTIN Product",
            "status": "draft",
            "base_specs": { "ram_gb": 12 }
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["gtin"]);

    let index_page = app
        .get("/admin/products?category=smartphones&q=Pixel")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    assert_eq!(index_page.page().component, "Admin/Products/Index");
    index_page
        .has_count("products", 1)
        .equals("products.0.canonicalKey", "google:pixel-9-pro");

    // 2. Update product name, spec, and explicitly clear gtin & release_date with null.
    app.put(format!("/admin/products/{}", product.id))
        .acting_as(&admin)
        .json(json!({
            "name": "Google Pixel 9 Pro",
            "gtin": null,
            "release_date": null,
            "base_specs": { "ram_gb": 16, "battery_mah": 4800 }
        }))
        .await
        .assert_redirect();
    let product = Product::find_or_fail(product.id).await?;
    assert_eq!(product.name, "Google Pixel 9 Pro");
    assert_eq!(product.base_specs["battery_mah"], json!(4800));
    assert!(product.gtin.is_none());
    assert!(product.release_date.is_none());

    // 3. Variant CRUD with regional prices.
    app.post(format!("/admin/products/{}/variants", product.id))
        .acting_as(&admin)
        .json(json!({
            "slug": "256gb-obsidian",
            "label": "256GB Obsidian",
            "sku": "GPX9P-256",
            "is_default": true,
            "base_price_usd_cents": 109900,
            "spec_overrides": { "ram_gb": 16 },
            "regional_prices": [
                { "currency": "IDR", "amount_minor": 17999000, "source": "manual" }
            ]
        }))
        .await
        .assert_redirect();

    let variant = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(product.id))
        .first_or_fail()
        .await?;
    assert!(variant.is_default);
    assert_eq!(
        VariantRegionalPrice::query()
            .filter(VariantRegionalPrice::variant_id.eq(variant.id))
            .count()
            .await?,
        1
    );

    app.put(format!("/admin/products/{}/variants/{}", product.id, variant.id))
        .acting_as(&admin)
        .json(json!({
            "label": "256GB Obsidian Edition",
            "is_default": true,
            "base_price_usd_cents": 104900,
            "regional_prices": [
                { "currency": "IDR", "amount_minor": 16999000, "source": "manual" },
                { "currency": "EUR", "amount_minor": 99900, "source": "manual" }
            ]
        }))
        .await
        .assert_redirect();
    assert_eq!(
        ProductVariant::find_or_fail(variant.id).await?.label,
        "256GB Obsidian Edition"
    );
    assert_eq!(
        VariantRegionalPrice::query()
            .filter(VariantRegionalPrice::variant_id.eq(variant.id))
            .count()
            .await?,
        2
    );

    // Removing a currency from regional_prices deletes it; omitting regional_prices keeps remaining rows.
    app.put(format!("/admin/products/{}/variants/{}", product.id, variant.id))
        .acting_as(&admin)
        .json(json!({
            "regional_prices": [
                { "currency": "IDR", "amount_minor": 16999000, "source": "manual" }
            ]
        }))
        .await
        .assert_redirect();
    assert_eq!(
        VariantRegionalPrice::query()
            .filter(VariantRegionalPrice::variant_id.eq(variant.id))
            .count()
            .await?,
        1
    );

    app.put(format!("/admin/products/{}/variants/{}", product.id, variant.id))
        .acting_as(&admin)
        .json(json!({ "label": "256GB Obsidian Final" }))
        .await
        .assert_redirect();
    assert_eq!(
        VariantRegionalPrice::query()
            .filter(VariantRegionalPrice::variant_id.eq(variant.id))
            .count()
            .await?,
        1
    );

    app.put(format!("/admin/products/{}/variants/{}", product.id, variant.id))
        .acting_as(&admin)
        .json(json!({ "regional_prices": [] }))
        .await
        .assert_redirect();
    assert_eq!(
        VariantRegionalPrice::query()
            .filter(VariantRegionalPrice::variant_id.eq(variant.id))
            .count()
            .await?,
        0
    );

    // Failed variant update rolls back slug rename atomically.
    app.post(format!("/admin/products/{}/variants", product.id))
        .acting_as(&admin)
        .json(json!({
            "slug": "512gb-obsidian",
            "label": "512GB Obsidian",
            "gtin": "0840244700512",
            "base_price_usd_cents": 119900
        }))
        .await
        .assert_redirect();
    app.put(format!("/admin/products/{}/variants/{}", product.id, variant.id))
        .acting_as(&admin)
        .json(json!({
            "slug": "256gb-renamed-should-rollback",
            "gtin": "0840244700512"
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["slug"]);
    assert_eq!(ProductVariant::find_or_fail(variant.id).await?.slug, "256gb-obsidian");

    // 4. Multipart UploadedFile upload (compressed to WebP on fake public disk).
    app.post(format!("/admin/products/{}/images", product.id))
        .acting_as(&admin)
        .attach("file", Attachment::fake_image("front.png", 1800, 1200))
        .form([("alt_text[en]", "Front view"), ("is_primary", "1"), ("sort_order", "0")])
        .await
        .assert_redirect();

    // 5. SSRF rejection on non-https URL.
    app.post(format!("/admin/products/{}/images", product.id))
        .acting_as(&admin)
        .from(&format!("/admin/products/{}/edit", product.id))
        .json(json!({ "source_url": "http://127.0.0.1/secret.png" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["source_url"]);

    // 6. URL mirror import (https://example.com/pixel-hero.png -> compressed WebP).
    app.post(format!("/admin/products/{}/images", product.id))
        .acting_as(&admin)
        .json(json!({
            "source_url": "https://example.com/pixel-hero.png",
            "alt_text": { "en": "Mirrored hero" },
            "is_primary": false,
            "sort_order": 1
        }))
        .await
        .assert_redirect();

    let images = ProductImage::query()
        .filter(ProductImage::product_id.eq(product.id))
        .order_by(ProductImage::sort_order)
        .get()
        .await?;
    assert_eq!(images.len(), 2);
    for image in &images {
        assert!(
            image.path_or_url.ends_with(".webp"),
            "expected WebP, got {}",
            image.path_or_url
        );
        assert!(disk.exists(&image.path_or_url).await?);
    }

    // Reorder & set primary.
    let img_first = images[0].id;
    let img_second = images[1].id;
    app.put(format!("/admin/products/{}/images", product.id))
        .acting_as(&admin)
        .json(json!({
            "image_ids": [img_second, img_first],
            "primary_image_id": img_second
        }))
        .await
        .assert_redirect();
    assert!(ProductImage::find_or_fail(img_second).await?.is_primary);
    assert_eq!(ProductImage::find_or_fail(img_second).await?.sort_order, 0);

    // 7. Reviews CRUD with canonical URL parsing & dedup.
    app.post(format!("/admin/products/{}/reviews", product.id))
        .acting_as(&admin)
        .json(json!({
            "url": "https://youtu.be/dQw4w9WgXcQ?si=tracking123",
            "title": "Pixel 9 Pro Review",
            "creator_name": "TechChannel"
        }))
        .await
        .assert_redirect();

    let review = ProductReview::query()
        .filter(ProductReview::product_id.eq(product.id))
        .first_or_fail()
        .await?;
    assert_eq!(review.platform, ReviewPlatform::Youtube);
    assert_eq!(review.embed_id.as_deref(), Some("dQw4w9WgXcQ"));

    app.put(format!("/admin/products/{}/reviews/{}", product.id, review.id))
        .acting_as(&admin)
        .json(json!({
            "url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ&utm_source=web",
            "title": "Pixel 9 Pro Full Review"
        }))
        .await
        .assert_redirect();
    assert_eq!(
        ProductReview::query()
            .filter(ProductReview::product_id.eq(product.id))
            .count()
            .await?,
        1
    );
    assert_eq!(
        ProductReview::find_or_fail(review.id).await?.title,
        "Pixel 9 Pro Full Review"
    );

    // Changing YouTube URL refreshes thumbnail automatically instead of keeping stale thumbnail.
    app.put(format!("/admin/products/{}/reviews/{}", product.id, review.id))
        .acting_as(&admin)
        .json(json!({
            "url": "https://www.youtube.com/watch?v=M7lc1UVf-VE"
        }))
        .await
        .assert_redirect();
    let refreshed_review = ProductReview::find_or_fail(review.id).await?;
    assert_eq!(refreshed_review.embed_id.as_deref(), Some("M7lc1UVf-VE"));
    assert_eq!(
        refreshed_review.thumbnail_url.as_deref(),
        Some("https://img.youtube.com/vi/M7lc1UVf-VE/hqdefault.jpg")
    );

    // 8. Benchmarks CRUD.
    app.post(format!("/admin/products/{}/benchmarks", product.id))
        .acting_as(&admin)
        .json(json!({
            "variant_slug": "256gb-obsidian",
            "suite": "geekbench6",
            "metric": "single_core",
            "score": 2150.5,
            "unit": "pts",
            "source": "lab"
        }))
        .await
        .assert_redirect();

    let benchmark = ProductBenchmark::query()
        .filter(ProductBenchmark::product_id.eq(product.id))
        .first_or_fail()
        .await?;
    assert_eq!(benchmark.variant_id, Some(variant.id));

    app.put(format!("/admin/products/{}/benchmarks/{}", product.id, benchmark.id))
        .acting_as(&admin)
        .json(json!({
            "score": 2201.0,
            "unit": "pts"
        }))
        .await
        .assert_redirect();
    assert!((ProductBenchmark::find_or_fail(benchmark.id).await?.score - 2201.0).abs() < f64::EPSILON);

    // Edit page loads all camelCase DTOs cleanly.
    let edit_page = app
        .get(format!("/admin/products/{}/edit", product.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    assert_eq!(edit_page.page().component, "Admin/Products/Form");
    edit_page
        .has("product")
        .has_count("variants", 2)
        .has_count("images", 2)
        .has_count("reviews", 1)
        .has_count("benchmarks", 1)
        .equals("product.name", "Google Pixel 9 Pro");

    // Cleanup deletes for benchmark, review, variant, image, and product.
    app.delete(format!("/admin/products/{}/benchmarks/{}", product.id, benchmark.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.delete(format!("/admin/products/{}/reviews/{}", product.id, review.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.delete(format!("/admin/products/{}/variants/{}", product.id, variant.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.delete(format!("/admin/products/{}/images/{}", product.id, img_first))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.delete(format!("/admin/products/{}", product.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    assert!(Product::find(product.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn admin_cannot_publish_product_without_image_or_delete_last_published_image(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;
    let _phones = seed_phone_category().await?;

    // Reject direct create as published without image.
    app.post("/admin/products")
        .acting_as(&admin)
        .from("/admin/products/create")
        .json(json!({
            "category_slug": "smartphones",
            "brand_slug": "apple",
            "canonical_key": "apple:iphone-16",
            "model_code": "A3287",
            "name": "iPhone 16",
            "status": "published",
            "base_specs": { "ram_gb": 8 }
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["status"]);

    assert_eq!(
        Product::query()
            .filter(Product::canonical_key.eq("apple:iphone-16"))
            .count()
            .await?,
        0
    );

    // Create as draft, then try publishing without image -> rejected.
    app.post("/admin/products")
        .acting_as(&admin)
        .json(json!({
            "category_slug": "smartphones",
            "brand_slug": "apple",
            "canonical_key": "apple:iphone-16",
            "model_code": "A3287",
            "name": "iPhone 16",
            "status": "draft",
            "base_specs": { "ram_gb": 8 }
        }))
        .await
        .assert_redirect();

    let product = Product::query()
        .filter(Product::canonical_key.eq("apple:iphone-16"))
        .first_or_fail()
        .await?;

    app.put(format!("/admin/products/{}", product.id))
        .acting_as(&admin)
        .from(&format!("/admin/products/{}/edit", product.id))
        .json(json!({ "status": "published" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["status"]);
    assert_eq!(Product::find_or_fail(product.id).await?.status, ProductStatus::Draft);

    // Upload 1 image, publish succeeds.
    app.post(format!("/admin/products/{}/images", product.id))
        .acting_as(&admin)
        .attach("file", Attachment::fake_image("iphone.png", 900, 900))
        .form([("is_primary", "1")])
        .await
        .assert_redirect();

    let image = ProductImage::query()
        .filter(ProductImage::product_id.eq(product.id))
        .first_or_fail()
        .await?;

    app.put(format!("/admin/products/{}", product.id))
        .acting_as(&admin)
        .json(json!({ "status": "published" }))
        .await
        .assert_redirect();
    assert_eq!(
        Product::find_or_fail(product.id).await?.status,
        ProductStatus::Published
    );

    // Deleting the last image on a published product is rejected.
    app.delete(format!("/admin/products/{}/images/{}", product.id, image.id))
        .acting_as(&admin)
        .from(&format!("/admin/products/{}/edit", product.id))
        .await
        .assert_redirect_back_with_errors(&["images"]);
    assert_eq!(
        ProductImage::query()
            .filter(ProductImage::product_id.eq(product.id))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test(app = app_with_sync_sources)]
async fn admin_can_manage_blog_featured_comparisons_sync_and_mcp_tokens(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let queue = queue::fake();
    let admin = User::factory().admin().create().await?;
    let phones = seed_phone_category().await?;

    let _http = client::fake()
        .with(
            "example.com/fx.json",
            client::response().status(200).json(json!({
                "result": "success",
                "rates": {
                    "IDR": 15800,
                    "EUR": 0.91,
                    "JPY": 152,
                    "SAR": 3.75,
                    "AED": 3.67
                }
            })),
        )
        .with(
            "example.com/blog-cover.png",
            client::response()
                .status(200)
                .header("content-type", "image/png")
                .body(make_png(1200, 630, 99)),
        )
        .prevent_stray_requests();

    // 1. Blog taxonomies CRUD.
    app.post("/admin/blog/taxonomies")
        .acting_as(&admin)
        .json(json!({
            "taxonomy": "category",
            "slug": "guides",
            "name": { "en": "Guides", "id": "Panduan" },
            "sort_order": 1
        }))
        .await
        .assert_redirect();

    app.post("/admin/blog/taxonomies")
        .acting_as(&admin)
        .json(json!({
            "taxonomy": "tag",
            "slug": "flagships",
            "name": { "en": "Flagships" }
        }))
        .await
        .assert_redirect();

    let blog_cat = BlogCategory::query()
        .filter(BlogCategory::slug.eq("guides"))
        .first_or_fail()
        .await?;
    let blog_tag = BlogTag::query()
        .filter(BlogTag::slug.eq("flagships"))
        .first_or_fail()
        .await?;

    let tax_page = app
        .get("/admin/blog/taxonomies")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    assert_eq!(tax_page.page().component, "Admin/Blog/Taxonomies");
    tax_page.has_count("blogCategories", 1).has_count("blogTags", 1);

    // 2. Blog post create with nullable cover_image_url, then update with mirrored cover_source_url.
    app.post("/admin/blog")
        .acting_as(&admin)
        .json(json!({
            "slug": "best-flagships-2026",
            "blog_category_slug": "guides",
            "title": { "en": "Best Flagships 2026" },
            "excerpt": { "en": "Top phones compared." },
            "body_markdown": { "en": "# Best Flagships\n\nDetailed breakdown." },
            "cover_image_url": null,
            "status": "published",
            "related_category_slug": "smartphones",
            "tag_slugs": ["flagships"]
        }))
        .await
        .assert_redirect();

    let post = BlogPost::query()
        .filter(BlogPost::slug.eq("best-flagships-2026"))
        .first_or_fail()
        .await?;
    assert_eq!(post.status, BlogStatus::Published);
    assert!(post.cover_image_url.is_none());

    // Duplicate slug on POST /admin/blog is rejected with 422 instead of overwriting.
    app.post("/admin/blog")
        .acting_as(&admin)
        .json(json!({
            "slug": "best-flagships-2026",
            "blog_category_slug": "guides",
            "title": { "en": "Duplicate Post" },
            "body_markdown": { "en": "Should fail." }
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["slug"]);

    app.put(format!("/admin/blog/{}", post.id))
        .acting_as(&admin)
        .json(json!({
            "cover_source_url": "https://example.com/blog-cover.png"
        }))
        .await
        .assert_redirect();

    let post = BlogPost::find_or_fail(post.id).await?;
    let cover_path = post.cover_image_url.clone().expect("mirrored cover path");
    assert!(cover_path.ends_with(".webp"));
    assert!(disk.exists(&cover_path).await?);

    // Explicitly passing empty tag_slugs clears all post tags.
    app.put(format!("/admin/blog/{}", post.id))
        .acting_as(&admin)
        .json(json!({ "tag_slugs": [] }))
        .await
        .assert_redirect();
    let post_with_tags = BlogPost::query()
        .filter(BlogPost::id.eq(post.id))
        .with(BlogPost::tags)
        .first_or_fail()
        .await?;
    assert_eq!(post_with_tags.tags.len(), 0);

    let blog_index = app
        .get("/admin/blog")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    assert_eq!(blog_index.page().component, "Admin/Blog/Index");
    blog_index.has_count("posts", 1);

    app.delete(format!("/admin/blog/{}", post.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.delete(format!("/admin/blog/taxonomies/tag/{}", blog_tag.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.delete(format!("/admin/blog/taxonomies/category/{}", blog_cat.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    // 3. Featured comparisons CRUD.
    let phone_a = Product::factory()
        .published()
        .for_(Product::category, &phones)
        .create()
        .await?;
    let phone_b = Product::factory()
        .published()
        .for_(Product::category, &phones)
        .create()
        .await?;

    app.post("/admin/comparisons")
        .acting_as(&admin)
        .json(json!({
            "category_slug": "smartphones",
            "short_slug": "flagship-duel",
            "title": { "en": "Flagship Duel" },
            "is_featured": true,
            "items": [
                { "product_id": phone_a.id },
                { "product_id": phone_b.id }
            ]
        }))
        .await
        .assert_redirect();

    let comp = Comparison::query()
        .filter(Comparison::short_slug.eq("flagship-duel"))
        .first_or_fail()
        .await?;
    assert!(comp.is_featured);

    let comp_page = app
        .get("/admin/comparisons")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    assert_eq!(comp_page.page().component, "Admin/Comparisons/Index");
    comp_page.has_count("comparisons", 1);

    app.put(format!("/admin/comparisons/{}", comp.id))
        .acting_as(&admin)
        .json(json!({
            "is_featured": false,
            "title": { "en": "Updated Duel" }
        }))
        .await
        .assert_redirect();
    assert!(!Comparison::find_or_fail(comp.id).await?.is_featured);

    // Updating both short_slug and items edits the same comparison row in place (no duplicate).
    let phone_c = Product::factory()
        .published()
        .for_(Product::category, &phones)
        .create()
        .await?;
    app.put(format!("/admin/comparisons/{}", comp.id))
        .acting_as(&admin)
        .json(json!({
            "short_slug": "flagship-duel-v2",
            "items": [
                { "product_id": phone_a.id },
                { "product_id": phone_c.id }
            ]
        }))
        .await
        .assert_redirect();
    let updated_comp = Comparison::find_or_fail(comp.id).await?;
    assert_eq!(updated_comp.short_slug, "flagship-duel-v2");
    assert_eq!(Comparison::query().count().await?, 1);
    assert_eq!(updated_comp.items[1]["product_id"], json!(phone_c.id));

    app.delete(format!("/admin/comparisons/{}", comp.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(Comparison::find(comp.id).await?.is_none());

    // 4. Sync runs: synchronous exchange_rates + queued eprel.
    app.post("/admin/sync")
        .acting_as(&admin)
        .json(json!({ "connector": "exchange_rates", "mode": "sync" }))
        .await
        .assert_redirect();

    let run = SyncRun::query()
        .filter(SyncRun::connector.eq("exchange_rates"))
        .first_or_fail()
        .await?;
    assert_eq!(run.status, SyncStatus::Succeeded);
    assert_eq!(run.items_updated, 5);

    app.post("/admin/sync")
        .acting_as(&admin)
        .json(json!({ "connector": "eprel", "mode": "queue" }))
        .await
        .assert_redirect();
    queue.assert_pushed::<app::jobs::RunSourceConnectorJob>();

    let sync_page = app
        .get("/admin/sync")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    assert_eq!(sync_page.page().component, "Admin/Sync/Index");
    sync_page.has_count("syncRuns", 1);

    // 5. MCP tokens create (flash plaintext once, never expose token_hash), snippets, revoke.
    let created_resp = app
        .post("/admin/mcp-tokens")
        .acting_as(&admin)
        .json(json!({ "name": "muse-admin" }))
        .follow_redirects()
        .await;
    let tokens_page = created_resp.assert_ok().assert_inertia();
    assert_eq!(tokens_page.page().component, "Admin/McpTokens/Index");

    let created_flash: Value = tokens_page
        .page()
        .flash
        .get("createdToken")
        .cloned()
        .expect("createdToken flash present");
    let plaintext = created_flash["token"].as_str().expect("plaintext token");
    assert!(plaintext.starts_with("pcp_"));
    let token_id = created_flash["id"].as_u64().expect("token id");

    let stored = AdminApiToken::find_or_fail(token_id).await?;
    assert_eq!(stored.token_hash, hash_token(plaintext));

    tokens_page
        .has_count("tokens", 1)
        .missing("tokens.0.tokenHash")
        .missing("tokens.0.token_hash")
        .has("harnessSnippets.muse")
        .has("harnessSnippets.grok_bot")
        .has("harnessSnippets.openclaw")
        .has("harnessSnippets.hermes")
        .has("harnessSnippets.claude_desktop")
        .has("harnessSnippets.claude_code")
        .has("harnessSnippets.cursor");

    // Plaintext token does not appear in tokens list prop.
    let tokens_json = serde_json::to_string(&tokens_page.page().props["tokens"]).unwrap();
    assert!(!tokens_json.contains(plaintext));
    assert!(!tokens_json.contains(&stored.token_hash));

    app.delete(format!("/admin/mcp-tokens/{token_id}"))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(AdminApiToken::find(token_id).await?.is_none());

    Ok(())
}
