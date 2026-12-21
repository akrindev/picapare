use std::io::Cursor;

use app::actions::admin_tokens::{create_token, harness_snippets, verify_bearer};
use app::models::{
    AdminApiToken, BlogCategory, BlogPost, BlogTag, Brand, Category, Comparison, Currency, ExchangeRate, LocalizedText,
    Product, ProductBenchmark, ProductImage, ProductReview, ProductStatus, ProductVariant, ReviewPlatform,
    SpecDataType, SpecDefinition, SpecGroup, SpecPolarity, SyncRun, User, UserRole,
};
use base64::Engine;
use image::{ImageFormat, Rgba, RgbaImage};
use laravel::http::Method;
use laravel::http::client;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn make_png(width: u32, height: u32, seed: u8) -> Vec<u8> {
    let mut img = RgbaImage::new(width, height);
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let r = ((x).wrapping_add(u32::from(seed)) % 256) as u8;
        let g = ((y).wrapping_mul(3).wrapping_add(u32::from(seed)) % 256) as u8;
        let b = ((x ^ y).wrapping_add(u32::from(seed)) % 256) as u8;
        *pixel = Rgba([r, g, b, 255]);
    }

    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png).expect("encode test PNG");
    out.into_inner()
}

fn app_with_cors() -> Application {
    app::testing::configure()
        .with_env("PICAPARE_MCP_ALLOWED_ORIGINS", "https://claude.ai")
        .create()
}

fn app_with_tight_rate_limit() -> Application {
    app::testing::configure()
        .with_env("PICAPARE_MCP_RATE_LIMIT_PER_MIN", "2")
        .create()
}

fn app_with_sync_sources() -> Application {
    app::testing::configure()
        .with_envs([
            ("PICAPARE_FX_API_URL", "https://example.com/fx.json"),
            ("PICAPARE_FEED_SOURCE", "https://example.com/feed.json"),
        ])
        .create()
}

async fn seed_gpu_category() -> laravel::Result<(Category, Category)> {
    let parent = create!(Category {
        slug: "hardware",
        name: (LocalizedText {
            en: Some("Hardware".to_owned()),
            ..Default::default()
        }),
        is_comparable: false,
        sort_order: 1,
    })
    .await?;

    let gpus = create!(Category {
        parent_id: Some(parent.id),
        slug: "gpus",
        name: (LocalizedText {
            en: Some("Graphics Cards".to_owned()),
            ..Default::default()
        }),
        is_comparable: true,
        scoring_presets: json!([
            { "slug": "balanced", "label": "Balanced", "weights": { "perf": 1.0 } }
        ]),
        sort_order: 2,
    })
    .await?;

    let group = create!(SpecGroup {
        category_id: gpus.id,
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
        category_id: gpus.id,
        spec_group_id: group.id,
        key: "vram_gb",
        label: (LocalizedText {
            en: Some("VRAM".to_owned()),
            ..Default::default()
        }),
        data_type: SpecDataType::Integer,
        unit: Some("GB".to_owned()),
        polarity: SpecPolarity::HigherBetter,
        scoring_weight: 1.0,
        norm_config: json!({ "mode": "min_max", "min": 8.0, "max": 32.0 }),
        is_key_spec: true,
        is_chartable: true,
        is_filterable: true,
        sort_order: 1,
    })
    .await?;

    create!(SpecDefinition {
        category_id: gpus.id,
        spec_group_id: group.id,
        key: "tdp_w",
        label: (LocalizedText {
            en: Some("TDP".to_owned()),
            ..Default::default()
        }),
        data_type: SpecDataType::Integer,
        unit: Some("W".to_owned()),
        polarity: SpecPolarity::LowerBetter,
        scoring_weight: 0.5,
        norm_config: json!({ "mode": "min_max", "min": 100.0, "max": 600.0 }),
        is_key_spec: true,
        is_chartable: true,
        is_filterable: true,
        sort_order: 2,
    })
    .await?;

    Ok((parent, gpus))
}

async fn mcp_call(app: &Application, token: &str, id: i64, name: &str, arguments: Value) -> Value {
    let response = app
        .post("/mcp")
        .token(token)
        .json(json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": {
                "name": name,
                "arguments": arguments,
            }
        }))
        .await;

    response.assert_ok();
    response.json()
}

fn parse_tool_json(rpc: &Value) -> Value {
    assert_eq!(rpc["result"]["isError"], json!(false), "unexpected tool error: {rpc}");
    let text = rpc["result"]["content"][0]["text"].as_str().expect("tool content text");
    serde_json::from_str(text).expect("valid JSON in tool text response")
}

#[laravel::test]
async fn mcp_rejects_missing_invalid_expired_and_non_admin_tokens(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    let (_admin_tok, admin_plain) = create_token(admin.id, "muse-bot", None).await?;
    let (_expired_tok, expired_plain) =
        create_token(admin.id, "old-bot", Some(laravel::now().minus(1.hours()).timestamp())).await?;
    let (_member_tok, member_plain) = create_token(member.id, "non-admin-bot", None).await?;

    // Plaintext is never stored in DB.
    assert_eq!(
        AdminApiToken::query()
            .filter(AdminApiToken::token_hash.eq(&admin_plain))
            .count()
            .await?,
        0
    );

    let first_auth = verify_bearer(&admin_plain).await?.expect("valid admin token");
    let first_row = AdminApiToken::find_or_fail(first_auth.1.id).await?;
    let first_used = first_row.last_used_at.expect("last_used_at populated");
    let second_auth = verify_bearer(&admin_plain).await?.expect("debounced admin token");
    assert_eq!(second_auth.1.last_used_at, Some(first_used));

    app.travel(61.seconds());
    let third_auth = verify_bearer(&admin_plain).await?.expect("refreshed admin token");
    assert!(third_auth.1.last_used_at.expect("updated last_used_at") > first_used);

    assert!(verify_bearer("pcp_invalid").await?.is_none());
    assert!(verify_bearer(&expired_plain).await?.is_none());
    assert!(verify_bearer(&member_plain).await?.is_none());

    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });

    app.post("/mcp")
        .json(ping.clone())
        .await
        .assert_unauthorized()
        .assert_header_contains("www-authenticate", "Bearer");

    app.post("/mcp")
        .token("pcp_not_valid")
        .json(ping.clone())
        .await
        .assert_unauthorized()
        .assert_header_contains("www-authenticate", "Bearer");

    app.post("/mcp")
        .token(&expired_plain)
        .json(ping.clone())
        .await
        .assert_unauthorized()
        .assert_header_contains("www-authenticate", "Bearer");

    app.post("/mcp")
        .token(&member_plain)
        .json(ping)
        .await
        .assert_forbidden();

    let snippets = harness_snippets("https://picapare.test/mcp", "<TOKEN>");
    for harness in [
        "muse",
        "grok_bot",
        "openclaw",
        "hermes",
        "claude_desktop",
        "claude_code",
        "cursor",
    ] {
        assert!(snippets.get(harness).is_some(), "missing snippet for {harness}");
    }

    Ok(())
}

#[laravel::test(app = app_with_cors)]
async fn mcp_cors_honors_configured_origins(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (_tok, plain) = create_token(admin.id, "cors-client", None).await?;

    app.request(Method::OPTIONS, "/mcp")
        .header("origin", "https://claude.ai")
        .header("access-control-request-method", "POST")
        .await
        .assert_no_content()
        .assert_header("access-control-allow-origin", "https://claude.ai")
        .assert_header_contains("access-control-expose-headers", "Mcp-Session-Id");

    app.request(Method::OPTIONS, "/mcp")
        .header("origin", "https://evil.example")
        .header("access-control-request-method", "POST")
        .await
        .assert_no_content()
        .assert_header_missing("access-control-allow-origin");

    app.post("/mcp")
        .token(&plain)
        .header("origin", "https://claude.ai")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }))
        .await
        .assert_ok()
        .assert_header("access-control-allow-origin", "https://claude.ai");

    Ok(())
}

#[laravel::test(app = app_with_tight_rate_limit)]
async fn mcp_rate_limits_per_configured_limit(app: Application) -> laravel::Result<()> {
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });

    // Throttle runs BEFORE auth so invalid-token floods are rejected with 429 before DB lookup.
    app.post("/mcp")
        .token("pcp_invalid_flood")
        .json(body.clone())
        .await
        .assert_unauthorized();
    app.post("/mcp")
        .token("pcp_invalid_flood")
        .json(body.clone())
        .await
        .assert_unauthorized();
    app.post("/mcp")
        .token("pcp_invalid_flood")
        .json(body)
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn mcp_initialize_and_tools_list_expose_all_11_tools_with_json_schemas(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (_tok, plain) = create_token(admin.id, "claude-code", None).await?;

    let init_resp = app
        .post("/mcp")
        .token(&plain)
        .json(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": { "name": "test-harness", "version": "1.0.0" }
            }
        }))
        .await;

    init_resp
        .assert_ok()
        .assert_header_present("mcp-session-id")
        .assert_json(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "result": {
                "protocolVersion": "2025-03-26",
                "capabilities": { "tools": {} }
            }
        }));

    let session_id = init_resp
        .header("mcp-session-id")
        .expect("session id header")
        .to_owned();

    // notifications/initialized returns 202 Accepted with empty body.
    let notif = app
        .post("/mcp")
        .token(&plain)
        .header("mcp-session-id", &session_id)
        .json(json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        }))
        .await;
    notif.assert_accepted();
    assert!(notif.text().is_empty());

    let list_resp = app
        .post("/mcp")
        .token(&plain)
        .header("mcp-session-id", &session_id)
        .json(json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list"
        }))
        .await;

    list_resp.assert_ok();
    let payload: Value = list_resp.json();
    let tools = payload["result"]["tools"].as_array().expect("tools array");
    assert_eq!(tools.len(), 11);

    let expected = [
        "list_categories",
        "get_category_spec_schema",
        "upsert_product",
        "upsert_product_variant",
        "manage_product_images",
        "manage_product_reviews",
        "upsert_blog_post",
        "manage_blog_taxonomy",
        "upsert_featured_comparison",
        "trigger_sync",
        "list_sync_runs",
    ];
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    for expected_name in expected {
        assert!(names.contains(&expected_name), "missing tool `{expected_name}`");
    }
    for tool in tools {
        let tool_name = tool["name"].as_str().unwrap_or("");
        assert!(!tool["description"].as_str().unwrap_or("").is_empty());
        assert_eq!(tool["inputSchema"]["type"], json!("object"));
        assert_eq!(
            tool["inputSchema"]["additionalProperties"],
            json!(false),
            "tool `{tool_name}` missing top-level additionalProperties: false"
        );
        let props = tool["inputSchema"]["properties"]
            .as_object()
            .expect("properties object");
        for (prop_name, prop_schema) in props {
            assert!(
                !prop_schema["description"].as_str().unwrap_or("").is_empty(),
                "tool `{tool_name}` property `{prop_name}` missing description"
            );
            if prop_schema["type"] == json!("array") && prop_schema["items"]["type"] == json!("object") {
                assert_eq!(
                    prop_schema["items"]["additionalProperties"],
                    json!(false),
                    "tool `{tool_name}` array property `{prop_name}` items missing additionalProperties: false"
                );
            }
        }
        if tool_name == "manage_product_images" {
            let mimes = props["mime_type"]["enum"].as_array().expect("mime_type enum");
            assert!(!mimes.iter().any(|v| v == "image/avif"));
            assert_eq!(mimes.len(), 3);
        }
    }

    app.get("/mcp").token(&plain).await.assert_status(405);
    app.delete("/mcp")
        .token(&plain)
        .header("mcp-session-id", &session_id)
        .await
        .assert_no_content();

    Ok(())
}

#[laravel::test]
async fn mcp_tools_call_upserts_product_variant_compressed_image_review_blog_and_featured_comparison(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;
    let (_tok, plain) = create_token(admin.id, "openclaw", None).await?;
    let (_parent, gpus) = seed_gpu_category().await?;

    let remote_png = make_png(1920, 1080, 11);
    let inline_png = make_png(800, 600, 42);
    let inline_b64 = base64::engine::general_purpose::STANDARD.encode(&inline_png);
    let _http = client::fake()
        .with(
            "example.com/gpu-hero.png",
            client::response()
                .status(200)
                .header("content-type", "image/png")
                .body(remote_png),
        )
        .prevent_stray_requests();

    // 1. list_categories
    let cats = parse_tool_json(&mcp_call(&app, &plain, 1, "list_categories", json!({})).await);
    assert_eq!(cats["categories"][0]["slug"], json!("hardware"));
    assert_eq!(cats["categories"][0]["is_comparable"], json!(false));
    assert_eq!(cats["categories"][0]["children"][0]["slug"], json!("gpus"));

    // 2. get_category_spec_schema
    let schema = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            2,
            "get_category_spec_schema",
            json!({ "category_slug": "gpus" }),
        )
        .await,
    );
    assert_eq!(schema["spec_groups"].as_array().unwrap().len(), 1);
    assert_eq!(schema["spec_definitions"].as_array().unwrap().len(), 2);

    // Unknown spec key returns isError: true
    let bad_spec = mcp_call(
        &app,
        &plain,
        3,
        "upsert_product",
        json!({
            "category_slug": "gpus",
            "brand_slug": "nvidia",
            "canonical_key": "nvidia:rtx-5090",
            "model_code": "RTX-5090",
            "name": "GeForce RTX 5090",
            "base_specs": { "made_up_spec": 123 }
        }),
    )
    .await;
    assert_eq!(bad_spec["result"]["isError"], json!(true));

    // Publishing without image returns isError: true
    let bad_publish = mcp_call(
        &app,
        &plain,
        4,
        "upsert_product",
        json!({
            "category_slug": "gpus",
            "brand_slug": "nvidia",
            "canonical_key": "nvidia:rtx-5090",
            "model_code": "RTX-5090",
            "name": "GeForce RTX 5090",
            "status": "published",
            "base_specs": { "vram_gb": 32, "tdp_w": 575 }
        }),
    )
    .await;
    assert_eq!(bad_publish["result"]["isError"], json!(true));

    // 3. Valid upsert_product auto-creates brand, locks edited fields, stores benchmarks
    let prod_data = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            5,
            "upsert_product",
            json!({
                "category_slug": "gpus",
                "brand_slug": "nvidia",
                "brand_name": "NVIDIA",
                "canonical_key": "nvidia:rtx-5090",
                "model_code": "RTX-5090",
                "name": "GeForce RTX 5090",
                "summary": { "en": "Flagship Blackwell GPU" },
                "base_specs": { "vram_gb": 32, "tdp_w": 575 },
                "spec_provenance": { "vram_gb": "official", "tdp_w": "official" },
                "benchmarks": [
                    { "suite": "3dmark", "metric": "steel_nomad", "score": 14500.0, "unit": "pts", "source": "lab" }
                ]
            }),
        )
        .await,
    );
    let product_id = prod_data["product"]["id"].as_u64().expect("product id");
    let product_slug = prod_data["product"]["slug"].as_str().expect("product slug").to_owned();
    assert_eq!(Brand::query().filter(Brand::slug.eq("nvidia")).count().await?, 1);
    assert_eq!(
        ProductBenchmark::query()
            .filter(ProductBenchmark::product_id.eq(product_id))
            .count()
            .await?,
        1
    );

    let locked = prod_data["product"]["locked_fields"].as_array().expect("locked_fields");
    assert!(locked.iter().any(|v| v == "specs.vram_gb"));

    // Repeat upsert deduplicates cleanly
    let _prod_repeat = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            6,
            "upsert_product",
            json!({
                "category_slug": "gpus",
                "brand_slug": "nvidia",
                "canonical_key": "nvidia:rtx-5090",
                "model_code": "RTX-5090",
                "name": "GeForce RTX 5090",
                "base_specs": { "vram_gb": 32, "tdp_w": 575 }
            }),
        )
        .await,
    );
    assert_eq!(
        Product::query()
            .filter(Product::category_id.eq(gpus.id))
            .count()
            .await?,
        1
    );

    // 4. upsert_product_variant
    let var_data = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            7,
            "upsert_product_variant",
            json!({
                "product_slug": &product_slug,
                "slug": "founders-edition",
                "label": "Founders Edition",
                "is_default": true,
                "base_price_usd_cents": 199900,
                "spec_overrides": { "tdp_w": 575 },
                "regional_prices": [
                    { "currency": "IDR", "amount_minor": 35999000, "source": "mcp" }
                ]
            }),
        )
        .await,
    );
    assert_eq!(var_data["variant"]["slug"], json!("founders-edition"));
    assert_eq!(
        ProductVariant::query()
            .filter(ProductVariant::product_id.eq(product_id))
            .count()
            .await?,
        1
    );

    // 5. manage_product_images: add via source_url (compressed WebP) + add via data_base64
    let img1_data = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            8,
            "manage_product_images",
            json!({
                "action": "add",
                "product_slug": &product_slug,
                "source_url": "https://example.com/gpu-hero.png",
                "alt_text": { "en": "RTX 5090 hero" },
                "is_primary": true,
                "sort_order": 0
            }),
        )
        .await,
    );
    let img1_id = img1_data["image"]["id"].as_u64().expect("img1 id");
    let img1_path = img1_data["image"]["path_or_url"]
        .as_str()
        .expect("img1 path")
        .to_owned();
    assert!(img1_path.ends_with(".webp"));
    assert!(disk.exists(&img1_path).await?);

    let img2_data = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            9,
            "manage_product_images",
            json!({
                "action": "add",
                "product_slug": &product_slug,
                "data_base64": inline_b64,
                "mime_type": "image/png",
                "alt_text": { "en": "RTX 5090 backplate" },
                "is_primary": false,
                "sort_order": 1
            }),
        )
        .await,
    );
    let img2_id = img2_data["image"]["id"].as_u64().expect("img2 id");
    let img2_path = img2_data["image"]["path_or_url"]
        .as_str()
        .expect("img2 path")
        .to_owned();
    assert!(img2_path.ends_with(".webp"));
    assert!(disk.exists(&img2_path).await?);

    // set_primary & reorder
    let _ = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            10,
            "manage_product_images",
            json!({ "action": "set_primary", "image_id": img2_id }),
        )
        .await,
    );
    let _ = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            11,
            "manage_product_images",
            json!({ "action": "reorder", "product_slug": &product_slug, "image_ids": [img2_id, img1_id] }),
        )
        .await,
    );
    assert!(ProductImage::find_or_fail(img2_id).await?.is_primary);
    assert_eq!(ProductImage::find_or_fail(img2_id).await?.sort_order, 0);

    // Now publish succeeds
    let pub_data = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            12,
            "upsert_product",
            json!({
                "category_slug": "gpus",
                "brand_slug": "nvidia",
                "canonical_key": "nvidia:rtx-5090",
                "model_code": "RTX-5090",
                "name": "GeForce RTX 5090",
                "status": "published"
            }),
        )
        .await,
    );
    assert_eq!(pub_data["product"]["status"], json!("published"));
    assert_eq!(
        Product::find_or_fail(product_id).await?.status,
        ProductStatus::Published
    );

    // Deleting one image when 2 exist succeeds; deleting the last fails with isError: true
    let _ = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            13,
            "manage_product_images",
            json!({ "action": "delete", "image_id": img1_id }),
        )
        .await,
    );
    let last_del = mcp_call(
        &app,
        &plain,
        14,
        "manage_product_images",
        json!({ "action": "delete", "image_id": img2_id }),
    )
    .await;
    assert_eq!(last_del["result"]["isError"], json!(true));
    assert_eq!(
        ProductImage::query()
            .filter(ProductImage::product_id.eq(product_id))
            .count()
            .await?,
        1
    );

    // 6. manage_product_reviews (upsert dedup + delete)
    let rev = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            15,
            "manage_product_reviews",
            json!({
                "action": "upsert",
                "product_slug": &product_slug,
                "url": "https://youtu.be/dQw4w9WgXcQ?si=abc123",
                "title": "RTX 5090 Review",
                "creator_name": "TechLab"
            }),
        )
        .await,
    );
    let review_id = rev["review"]["id"].as_u64().expect("review id");
    assert_eq!(
        ProductReview::find_or_fail(review_id).await?.platform,
        ReviewPlatform::Youtube
    );

    let _rev_dup = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            16,
            "manage_product_reviews",
            json!({
                "action": "upsert",
                "product_slug": &product_slug,
                "url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ&utm_source=x",
                "title": "RTX 5090 Full Review"
            }),
        )
        .await,
    );
    assert_eq!(
        ProductReview::query()
            .filter(ProductReview::product_id.eq(product_id))
            .count()
            .await?,
        1
    );

    let _ = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            17,
            "manage_product_reviews",
            json!({ "action": "delete", "review_id": review_id }),
        )
        .await,
    );
    assert_eq!(
        ProductReview::query()
            .filter(ProductReview::product_id.eq(product_id))
            .count()
            .await?,
        0
    );

    // 7 & 8. manage_blog_taxonomy + upsert_blog_post (with null cover_image_url)
    let _ = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            18,
            "manage_blog_taxonomy",
            json!({
                "taxonomy": "category",
                "slug": "guides",
                "name": { "en": "Guides" }
            }),
        )
        .await,
    );
    let _ = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            19,
            "manage_blog_taxonomy",
            json!({
                "taxonomy": "tag",
                "slug": "gpu",
                "name": { "en": "GPU" }
            }),
        )
        .await,
    );
    assert_eq!(
        BlogCategory::query()
            .filter(BlogCategory::slug.eq("guides"))
            .count()
            .await?,
        1
    );
    assert_eq!(BlogTag::query().filter(BlogTag::slug.eq("gpu")).count().await?, 1);

    let post_data = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            20,
            "upsert_blog_post",
            json!({
                "slug": "best-gpus-2026",
                "blog_category_slug": "guides",
                "title": { "en": "Best GPUs 2026" },
                "body_markdown": { "en": "# Top picks\nRTX 5090 leads." },
                "cover_image_url": null,
                "status": "published",
                "related_category_slug": "gpus",
                "related_product_ids": [product_id],
                "tag_slugs": ["gpu"]
            }),
        )
        .await,
    );
    let post_id = post_data["post"]["id"].as_u64().expect("post id");
    let post = BlogPost::find_or_fail(post_id).await?;
    assert_eq!(post.cover_image_url, None);
    assert!(post.published_at.is_some());

    // 9. upsert_featured_comparison with dedup across item reordering
    let p2_data = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            21,
            "upsert_product",
            json!({
                "category_slug": "gpus",
                "brand_slug": "amd",
                "canonical_key": "amd:rx-9070-xt",
                "model_code": "RX-9070-XT",
                "name": "Radeon RX 9070 XT",
                "base_specs": { "vram_gb": 16, "tdp_w": 304 }
            }),
        )
        .await,
    );
    let p2_slug = p2_data["product"]["slug"].as_str().expect("p2 slug").to_owned();

    let cmp1 = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            22,
            "upsert_featured_comparison",
            json!({
                "category_slug": "gpus",
                "title": { "en": "RTX 5090 vs RX 9070 XT" },
                "items": [
                    { "product_slug": &product_slug, "variant_slug": "founders-edition" },
                    { "product_slug": &p2_slug }
                ],
                "is_featured": true
            }),
        )
        .await,
    );
    let cmp1_id = cmp1["comparison"]["id"].as_u64().expect("cmp1 id");

    let cmp2 = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            23,
            "upsert_featured_comparison",
            json!({
                "category_slug": "gpus",
                "title": { "en": "Flagship GPU Duel" },
                "items": [
                    { "product_slug": &p2_slug },
                    { "product_slug": &product_slug, "variant_slug": "founders-edition" }
                ],
                "is_featured": true
            }),
        )
        .await,
    );
    assert_eq!(cmp2["comparison"]["id"].as_u64(), Some(cmp1_id));
    assert_eq!(Comparison::query().count().await?, 1);
    assert!(Comparison::find_or_fail(cmp1_id).await?.is_featured);

    // Explicit short_slug collision returns clean domain error instead of raw SQLite UNIQUE error.
    let p3_data = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            24,
            "upsert_product",
            json!({
                "category_slug": "gpus",
                "brand_slug": "intel",
                "canonical_key": "intel:arc-b580",
                "model_code": "ARC-B580",
                "name": "Arc B580",
                "base_specs": { "vram_gb": 12, "tdp_w": 190 }
            }),
        )
        .await,
    );
    let p3_slug = p3_data["product"]["slug"].as_str().expect("p3 slug").to_owned();
    let other_cmp = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            25,
            "upsert_featured_comparison",
            json!({
                "category_slug": "gpus",
                "short_slug": "taken-slug",
                "items": [
                    { "product_slug": &p2_slug },
                    { "product_slug": &p3_slug }
                ],
                "is_featured": true
            }),
        )
        .await,
    );
    assert_eq!(other_cmp["comparison"]["short_slug"], json!("taken-slug"));

    let collision = mcp_call(
        &app,
        &plain,
        26,
        "upsert_featured_comparison",
        json!({
            "category_slug": "gpus",
            "short_slug": "taken-slug",
            "items": [
                { "product_slug": &product_slug, "variant_slug": "founders-edition" },
                { "product_slug": &p2_slug }
            ],
            "is_featured": true
        }),
    )
    .await;
    assert_eq!(collision["result"]["isError"], json!(true));
    let collision_msg = collision["result"]["content"][0]["text"].as_str().unwrap_or("");
    assert!(
        collision_msg.contains("already assigned to another comparison"),
        "expected clean collision message, got `{collision_msg}`"
    );

    // Unsupported image/avif MIME is rejected cleanly.
    let avif_res = mcp_call(
        &app,
        &plain,
        27,
        "manage_product_images",
        json!({
            "action": "add",
            "product_slug": &product_slug,
            "data_base64": "AAAA",
            "mime_type": "image/avif"
        }),
    )
    .await;
    assert_eq!(avif_res["result"]["isError"], json!(true));

    Ok(())
}

#[laravel::test]
async fn mcp_stdio_loop_emits_only_valid_json_rpc_lines_and_silences_notifications(
    _app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (_parent, _gpus) = seed_gpu_category().await?;

    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let inputs = [
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": { "name": "stdio-test", "version": "1.0.0" }
            }
        })
        .to_string(),
        json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        })
        .to_string(),
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": "list_categories", "arguments": {} }
        })
        .to_string(),
        "   ".to_owned(),
    ];
    for line in inputs {
        tx.send(Ok(line)).expect("send stdio line");
    }
    drop(tx);

    let mut out = Vec::new();
    app::mcp::serve_stdio_lines(rx, &mut out, &admin, "stdio").await?;

    let text = String::from_utf8(out).expect("utf8 stdout");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "expected 2 JSON-RPC lines, got: {text:?}");

    let init: Value = serde_json::from_str(lines[0]).expect("valid initialize JSON-RPC");
    assert_eq!(init["jsonrpc"], json!("2.0"));
    assert_eq!(init["id"], json!(1));
    assert_eq!(init["result"]["protocolVersion"], json!("2025-03-26"));

    let call: Value = serde_json::from_str(lines[1]).expect("valid tools/call JSON-RPC");
    assert_eq!(call["jsonrpc"], json!("2.0"));
    assert_eq!(call["id"], json!(2));
    assert_eq!(call["result"]["isError"], json!(false));
    let cats: Value = serde_json::from_str(call["result"]["content"][0]["text"].as_str().unwrap())?;
    assert_eq!(cats["categories"][0]["slug"], json!("hardware"));

    Ok(())
}

#[laravel::test(app = app_with_sync_sources)]
async fn mcp_trigger_sync_and_list_sync_runs_work_end_to_end(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let (_parent, _gpus) = seed_gpu_category().await?;

    // Exercise CLI commands picapare:admin and mcp:token
    app.command("picapare:admin --email=ops@picapare.test --password=strongpassword123 --name=OpsAdmin")
        .await
        .assert_successful();

    let admin = User::query()
        .filter(User::email.eq("ops@picapare.test"))
        .first()
        .await?
        .expect("admin user created");
    assert_eq!(admin.role, UserRole::Admin);

    let tok_cmd = app
        .command("mcp:token --email=ops@picapare.test --name=hermes-cli")
        .await;
    tok_cmd.assert_successful();
    let plain = tok_cmd.output().trim().to_owned();
    assert!(plain.starts_with("pcp_"), "expected pcp_ token prefix, got `{plain}`");

    let feed_png = make_png(400, 300, 77);
    let _http = client::fake()
        .with(
            "example.com/fx.json",
            client::response().status(200).json(json!({
                "result": "success",
                "rates": {
                    "IDR": 16200.5,
                    "EUR": 0.92,
                    "JPY": 154.25,
                    "SAR": 3.75,
                    "AED": 3.6725
                }
            })),
        )
        .with(
            "example.com/feed.json",
            client::response().status(200).json(json!([
                {
                    "source_name": "structured_feed",
                    "external_id": "gpu-feed-1",
                    "brand_slug": "nvidia",
                    "brand_name": "NVIDIA",
                    "model_code": "RTX-5080",
                    "category_slug": "gpus",
                    "name": "GeForce RTX 5080",
                    "specs": { "vram_gb": 16, "tdp_w": 360 },
                    "provenance": { "vram_gb": "official" },
                    "images": [
                        {
                            "source_url": "https://example.com/rtx-5080.png",
                            "is_primary": true,
                            "sort_order": 0
                        }
                    ]
                }
            ])),
        )
        .with(
            "example.com/rtx-5080.png",
            client::response()
                .status(200)
                .header("content-type", "image/png")
                .body(feed_png),
        )
        .prevent_stray_requests();

    // Trigger exchange_rates sync
    let fx_res = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            1,
            "trigger_sync",
            json!({ "connector": "exchange_rates", "mode": "sync" }),
        )
        .await,
    );
    let fx_run_id = fx_res["sync_run_id"].as_u64().expect("fx sync_run_id");
    assert_eq!(fx_res["status"], json!("succeeded"));
    assert_eq!(
        ExchangeRate::query()
            .filter(ExchangeRate::target_currency.eq(Currency::Idr))
            .count()
            .await?,
        1
    );

    // Trigger structured_feed sync
    let feed_res = parse_tool_json(
        &mcp_call(
            &app,
            &plain,
            2,
            "trigger_sync",
            json!({ "connector": "structured_feed", "mode": "sync" }),
        )
        .await,
    );
    let feed_run_id = feed_res["sync_run_id"].as_u64().expect("feed sync_run_id");
    assert_eq!(feed_res["status"], json!("succeeded"));
    assert_eq!(feed_res["items_created"], json!(1));
    assert_eq!(
        Product::query()
            .filter(Product::model_code.eq("RTX-5080"))
            .count()
            .await?,
        1
    );

    // List sync runs
    let runs_res = parse_tool_json(&mcp_call(&app, &plain, 3, "list_sync_runs", json!({ "limit": 10 })).await);
    let runs = runs_res["sync_runs"].as_array().expect("sync_runs array");
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0]["id"].as_u64(), Some(feed_run_id));
    assert_eq!(runs[1]["id"].as_u64(), Some(fx_run_id));
    assert_eq!(SyncRun::query().count().await?, 2);

    Ok(())
}
