use app::actions::blog::{
    UpsertBlogCategoryInput, UpsertBlogPostInput, UpsertBlogTagInput, upsert_category, upsert_post, upsert_tag,
};
use app::actions::comparisons::{ComparisonItem, UpsertFeaturedComparisonInput, upsert_featured};
use app::actions::localization::{CURRENCY_COOKIE, LOCALE_COOKIE};
use app::actions::scoring::recompute_category_scores;
use app::actions::variants::{VariantInput, VariantRegionalPriceInput, upsert_variant};
use app::models::{
    BlogStatus, Brand, Category, Comparison, Currency, ExchangeRate, LocalizedText, Product, ProductBenchmark,
    ProductImage, ProductReview, ProductStatus, ReviewPlatform, SpecDataType, SpecDefinition, SpecGroup, SpecPolarity,
    User,
};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn localized(en: &str, id: &str, ja: &str, ar: &str) -> LocalizedText {
    LocalizedText {
        en: Some(en.to_owned()),
        id: Some(id.to_owned()),
        ja: Some(ja.to_owned()),
        ar: Some(ar.to_owned()),
    }
}

async fn seed_fx_rates() -> laravel::Result<()> {
    let rates = [
        (Currency::Idr, "15500"),
        (Currency::Eur, "0.92"),
        (Currency::Jpy, "150"),
        (Currency::Sar, "3.75"),
        (Currency::Aed, "3.67"),
    ];

    for (target_currency, rate) in rates {
        create!(ExchangeRate {
            base_currency: Currency::Usd,
            target_currency,
            rate: rate.parse::<Decimal>().unwrap(),
            source: "test",
            fetched_at: laravel::now(),
        })
        .await?;
    }

    Ok(())
}

async fn seed_laptop_schema() -> laravel::Result<(Category, Category, SpecGroup, SpecDefinition, SpecDefinition)> {
    let hub = create!(Category {
        slug: "computing",
        name: localized("Computing", "Komputasi", "コンピューティング", "الحوسبة"),
        tagline: localized(
            "Compare laptops and desktops",
            "Bandingkan laptop",
            "PCを比較",
            "قارن الحواسيب"
        ),
        is_comparable: false,
        sort_order: 1,
    })
    .await?;

    let laptops = create!(Category {
        parent_id: Some(hub.id),
        slug: "laptops",
        name: localized("Laptops", "Laptop", "ノートPC", "حواسيب محمولة"),
        tagline: localized(
            "Portable workstations",
            "Workstation portabel",
            "携帯ワークステーション",
            "محطات عمل محمولة"
        ),
        is_comparable: true,
        landing_config: json!({ "heroTitle": "Compare Laptops" }),
        scoring_presets: json!([
            { "slug": "balanced", "label": "Balanced", "weights": { "perf": 1.0 } },
            { "slug": "creator", "label": "Creator", "weights": { "perf": 2.0 } }
        ]),
        sort_order: 1,
    })
    .await?;

    let perf_group = create!(SpecGroup {
        category_id: laptops.id,
        slug: "perf",
        name: localized("Performance", "Performa", "性能", "الأداء"),
        score_weight: 1.0,
        sort_order: 1,
    })
    .await?;

    let ram_def = create!(SpecDefinition {
        category_id: laptops.id,
        spec_group_id: perf_group.id,
        key: "ram_gb",
        label: localized("RAM", "RAM", "メモリ", "الذاكرة"),
        data_type: SpecDataType::Integer,
        unit: Some("GB".to_owned()),
        polarity: SpecPolarity::HigherBetter,
        scoring_weight: 1.0,
        is_key_spec: true,
        is_chartable: true,
        is_filterable: true,
        sort_order: 1,
    })
    .await?;

    let panel_def = create!(SpecDefinition {
        category_id: laptops.id,
        spec_group_id: perf_group.id,
        key: "panel_type",
        label: localized("Panel Type", "Jenis Panel", "パネル", "نوع الشاشة"),
        data_type: SpecDataType::Enum,
        polarity: SpecPolarity::InfoOnly,
        scoring_weight: 0.0,
        is_filterable: false,
        sort_order: 2,
    })
    .await?;

    Ok((hub, laptops, perf_group, ram_def, panel_def))
}

#[allow(clippy::too_many_arguments)]
async fn create_published_product_with_variant(
    category: &Category,
    brand: &Brand,
    slug: &str,
    name: &str,
    model_code: &str,
    base_specs: Value,
    base_price_usd_cents: i64,
    regional_prices: Vec<VariantRegionalPriceInput>,
) -> laravel::Result<(Product, String)> {
    let product = create!(Product {
        category_id: category.id,
        brand_id: brand.id,
        slug,
        canonical_key: format!("{}:{model_code}", brand.slug),
        model_code,
        name,
        summary: localized(
            &format!("{name} English summary"),
            &format!("{name} ringkasan ID"),
            &format!("{name} 日本語"),
            &format!("{name} ملخص"),
        ),
        status: ProductStatus::Published,
        base_specs,
        spec_provenance: json!({
            "ram_gb": { "source": "official", "badge": "OFFICIAL" }
        }),
    })
    .await?;

    let path = format!("products/{}/{slug}/primary.webp", category.slug);
    storage::disk("public")?.put(&path, b"webp-bytes".as_slice()).await?;
    create!(ProductImage {
        product_id: product.id,
        storage_disk: "public",
        path_or_url: &path,
        content_hash: format!("hash-{slug}"),
        alt_text: localized(name, name, name, name),
        is_primary: true,
        sort_order: 0,
    })
    .await?;

    upsert_variant(
        &product,
        VariantInput {
            slug: "base".to_owned(),
            label: "Base".to_owned(),
            is_default: true,
            base_price_usd_cents,
            spec_overrides: json!({}),
            sort_order: 0,
            regional_prices,
            ..Default::default()
        },
    )
    .await?;

    Ok((product, path))
}

#[laravel::test]
async fn home_and_standalone_category_pages_render_expected_inertia_props_and_filters(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    seed_fx_rates().await?;
    let (hub, laptops, _group, _ram, _panel) = seed_laptop_schema().await?;
    let brand_a = create!(Brand {
        slug: "acme",
        name: "Acme"
    })
    .await?;
    let brand_b = create!(Brand {
        slug: "zen",
        name: "Zen"
    })
    .await?;

    let (p1, _) = create_published_product_with_variant(
        &laptops,
        &brand_a,
        "acme-16",
        "Acme Pro 16",
        "AP16",
        json!({ "ram_gb": 16, "panel_type": "ips" }),
        120_000,
        vec![VariantRegionalPriceInput {
            currency: Currency::Idr,
            amount_minor: 18_000_000,
            source: "manual".to_owned(),
        }],
    )
    .await?;
    let (p2, _) = create_published_product_with_variant(
        &laptops,
        &brand_b,
        "zen-32",
        "Zen Ultra 32",
        "ZU32",
        json!({ "ram_gb": 32, "panel_type": "oled", "display_size_in": 15.6 }),
        210_000,
        vec![],
    )
    .await?;
    let _draft = create!(Product {
        category_id: laptops.id,
        brand_id: brand_a.id,
        slug: "secret-draft",
        canonical_key: "acme:SECRET",
        model_code: "SECRET",
        name: "Secret Draft Laptop",
        status: ProductStatus::Draft,
        base_specs: json!({ "ram_gb": 64 }),
    })
    .await?;
    recompute_category_scores(laptops.id).await?;

    upsert_featured(UpsertFeaturedComparisonInput {
        category_slug: laptops.slug.clone(),
        short_slug: Some("featured-laptops".to_owned()),
        title: Some(localized(
            "Pro vs Ultra",
            "Pro vs Ultra",
            "Pro vs Ultra",
            "برو ضد ألترا",
        )),
        items: vec![
            ComparisonItem {
                product_id: p1.id,
                variant_id: None,
            },
            ComparisonItem {
                product_id: p2.id,
                variant_id: None,
            },
        ],
        is_featured: true,
    })
    .await?;

    let admin = User::factory().admin().create().await?;
    upsert_category(UpsertBlogCategoryInput {
        slug: "guides".to_owned(),
        name: localized("Guides", "Panduan", "ガイド", "أدلة"),
        ..Default::default()
    })
    .await?;
    upsert_post(
        admin.id,
        UpsertBlogPostInput {
            slug: "laptop-buying-guide".to_owned(),
            blog_category_slug: "guides".to_owned(),
            title: localized(
                "Laptop Buying Guide",
                "Panduan Laptop",
                "ノートPCガイド",
                "دليل الحواسيب",
            ),
            excerpt: localized("Pick the right RAM", "Pilih RAM tepat", "メモリ選択", "اختر الذاكرة"),
            body_markdown: localized("# Guide\nBody", "# Panduan\nIsi", "# ガイド\n本文", "# دليل\nنص"),
            status: Some(BlogStatus::Published),
            related_category_slug: Some(laptops.slug.clone()),
            ..Default::default()
        },
    )
    .await?;

    let home_res = app.get("/id").cookie(CURRENCY_COOKIE, "IDR").await;
    home_res.assert_ok();
    let home = home_res.assert_inertia();
    assert_eq!(home.page().component, "Home");
    home.equals("locale", "id")
        .equals("currency", "IDR")
        .has_count("categories", 1)
        .equals("categories.0.children.0.slug", "laptops")
        .has_count("featuredComparisons", 1)
        .equals("featuredComparisons.0.items.0.previewSpecs", json!({}))
        .equals(
            "featuredComparisons.0.items.1.previewSpecs",
            json!({ "display_size_in": 15.6 }),
        )
        .has_count("latestProducts", 2)
        .has_count("latestPosts", 1)
        .satisfies("latestProducts", |items: Vec<Value>| {
            items.iter().all(|p| p["slug"] != "secret-draft")
        });

    let switched = app
        .post("/preferences")
        .from("/id/c/laptops?brand=acme")
        .form([("locale", "ar"), ("currency", "SAR")])
        .await;
    switched
        .assert_redirect_to("/ar/c/laptops?brand=acme")
        .assert_cookie(LOCALE_COOKIE, "ar")
        .assert_cookie(CURRENCY_COOKIE, "SAR");

    let hub_res = app.get("/en/c/computing").await;
    hub_res.assert_ok();
    let hub_page = hub_res.assert_inertia();
    assert_eq!(hub_page.page().component, "Categories/Show");
    hub_page
        .equals("isHub", true)
        .equals("category.slug", hub.slug.as_str())
        .has_count("subCategories", 1)
        .equals("subCategories.0.slug", "laptops")
        .equals("subCategories.0.productCount", 2);

    let filtered_res = app
        .get("/en/c/laptops?filter[ram_gb_min]=24&filter[panel_type]=ips&sort=score_desc")
        .await;
    filtered_res.assert_ok();
    let filtered = filtered_res.assert_inertia();
    assert_eq!(filtered.page().component, "Categories/Show");
    filtered
        .equals("isHub", false)
        .equals("category.slug", "laptops")
        .has_count("filterDefinitions", 1)
        .equals("filterDefinitions.0.key", "ram_gb")
        .has_count("products.data", 1)
        .equals("products.data.0.slug", "zen-32")
        .equals("products.data.0.previewSpecs", json!({ "display_size_in": 15.6 }))
        .has_count("featuredComparisons", 1)
        .has_count("relatedPosts", 1);

    let injected_res = app.get("/en/c/laptops?filter[ram_gb);DROP+TABLE+products;--]=1").await;
    injected_res.assert_ok();
    assert_eq!(Product::query().count().await?, 3);

    app.get("/fr").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn product_detail_switches_variant_specs_price_and_prioritizes_variant_image(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    seed_fx_rates().await?;
    let (_hub, laptops, _group, _ram, _panel) = seed_laptop_schema().await?;
    let brand = create!(Brand {
        slug: "nova",
        name: "Nova"
    })
    .await?;

    let (product, _) = create_published_product_with_variant(
        &laptops,
        &brand,
        "nova-book",
        "Nova Book",
        "NB-2026",
        json!({ "ram_gb": 16, "panel_type": "ips" }),
        100_000,
        vec![],
    )
    .await?;

    let pro_variant = upsert_variant(
        &product,
        VariantInput {
            slug: "32gb-oled".to_owned(),
            label: "32GB / OLED".to_owned(),
            is_default: false,
            base_price_usd_cents: 150_000,
            spec_overrides: json!({ "ram_gb": 32, "panel_type": "oled" }),
            sort_order: 1,
            regional_prices: vec![VariantRegionalPriceInput {
                currency: Currency::Idr,
                amount_minor: 22_999_000,
                source: "manual".to_owned(),
            }],
            ..Default::default()
        },
    )
    .await?;

    let variant_img_path = "products/laptops/nova-book/32gb-oled.webp";
    storage::disk("public")?
        .put(variant_img_path, b"variant-webp".as_slice())
        .await?;
    create!(ProductImage {
        product_id: product.id,
        variant_id: Some(pro_variant.id),
        storage_disk: "public",
        path_or_url: variant_img_path,
        content_hash: "hash-nova-32gb-oled",
        alt_text: localized("Nova 32GB", "Nova 32GB", "Nova 32GB", "نوفا"),
        is_primary: true,
        sort_order: 0,
    })
    .await?;

    create!(ProductReview {
        product_id: product.id,
        platform: ReviewPlatform::Youtube,
        url: "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
        canonical_url: "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
        embed_id: Some("dQw4w9WgXcQ".to_owned()),
        title: "Nova Book Hands-On",
        creator_name: Some("Tech Lab".to_owned()),
        verdict_summary: localized("Solid display", "Layar mantap", "良い画面", "شاشة ممتازة"),
    })
    .await?;

    create!(ProductBenchmark {
        product_id: product.id,
        variant_id: Some(pro_variant.id),
        suite: "geekbench6",
        metric: "multi_core",
        score: 14_200.0,
        unit: Some("pts".to_owned()),
        source: "lab",
    })
    .await?;

    let (rival, _) = create_published_product_with_variant(
        &laptops,
        &brand,
        "nova-rival",
        "Nova Rival",
        "NR-2026",
        json!({ "ram_gb": 24, "panel_type": "ips" }),
        130_000,
        vec![],
    )
    .await?;
    recompute_category_scores(laptops.id).await?;

    let default_res = app.get("/en/p/nova-book").await;
    default_res.assert_ok();
    let default_page = default_res.assert_inertia();
    assert_eq!(default_page.page().component, "Products/Show");
    default_page
        .equals("activeVariant.slug", "base")
        .equals("effectiveSpecs.ram_gb", 16)
        .equals("activeVariant.price.amountMinor", 100_000)
        .satisfies("primaryImage.url", |url: String| url.ends_with("primary.webp"))
        .has_count("variants", 2)
        .has_count("reviews", 1)
        .has_count("rivals", 1)
        .equals("rivals.0.slug", rival.slug.as_str());

    let variant_res = app
        .get("/id/p/nova-book?variant=32gb-oled")
        .cookie(CURRENCY_COOKIE, "IDR")
        .await;
    variant_res.assert_ok();
    let variant_page = variant_res.assert_inertia();
    assert_eq!(variant_page.page().component, "Products/Show");
    variant_page
        .equals("activeVariant.slug", "32gb-oled")
        .equals("effectiveSpecs.ram_gb", 32)
        .equals("effectiveSpecs.panel_type", "oled")
        .equals("activeVariant.price.amountMinor", 22_999_000)
        .equals("activeVariant.price.currency", "IDR")
        .equals("activeVariant.price.isRegionalOverride", true)
        .satisfies("primaryImage.url", |url: String| url.ends_with("32gb-oled.webp"))
        .has_count("benchmarks", 1)
        .satisfies("specGroups.0.definitions", |defs: Vec<Value>| {
            defs.iter()
                .any(|d| d["key"] == "ram_gb" && d["provenance"]["badge"] == "OFFICIAL" && d["isOverridden"] == true)
        });

    let draft = create!(Product {
        category_id: laptops.id,
        brand_id: brand.id,
        slug: "unreleased-book",
        canonical_key: "nova:UNREL",
        model_code: "UNREL",
        name: "Unreleased Book",
        status: ProductStatus::Draft,
    })
    .await?;
    app.get(format!("/en/p/{}", draft.slug)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn compare_validates_mixed_categories_collapses_duplicates_and_caps_at_ten_items(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    seed_fx_rates().await?;
    let (_hub, laptops, _group, _ram, _panel) = seed_laptop_schema().await?;
    let phones = create!(Category {
        slug: "smartphones",
        name: localized("Smartphones", "Ponsel", "スマホ", "هواتف"),
        is_comparable: true,
        sort_order: 2,
    })
    .await?;
    let brand = create!(Brand {
        slug: "acme",
        name: "Acme"
    })
    .await?;

    let mut laptop_slugs = Vec::new();
    for i in 1..=12 {
        let slug = format!("laptop-{i}");
        create_published_product_with_variant(
            &laptops,
            &brand,
            &slug,
            &format!("Laptop {i}"),
            &format!("L{i}"),
            json!({ "ram_gb": 8 + i }),
            80_000 + i * 5_000,
            vec![],
        )
        .await?;
        laptop_slugs.push(slug);
    }

    create_published_product_with_variant(&phones, &brand, "phone-1", "Phone One", "P1", json!({}), 70_000, vec![])
        .await?;

    let single = app.get("/en/compare/laptops?items=laptop-1").await;
    single.assert_ok();
    let single_page = single.assert_inertia();
    assert_eq!(single_page.page().component, "Compare/Show");
    single_page
        .has_count("items", 1)
        .equals("needsSlotTwo", true)
        .equals("capped", false);

    let dedup_url = format!(
        "/en/compare/laptops?items={}",
        ["laptop-1", "laptop-2", "laptop-1"]
            .into_iter()
            .chain(laptop_slugs.iter().skip(2).map(String::as_str))
            .collect::<Vec<_>>()
            .join(",")
    );
    let capped = app.get(&dedup_url).await;
    capped.assert_ok();
    let capped_page = capped.assert_inertia();
    assert_eq!(capped_page.page().component, "Compare/Show");
    capped_page
        .has_count("items", 10)
        .equals("capped", true)
        .equals("items.0.slug", "laptop-1")
        .equals("items.1.slug", "laptop-2")
        .equals("items.9.slug", "laptop-10");

    app.get("/en/compare/laptops?items=laptop-1,phone-1")
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn share_endpoint_reuses_short_slug_for_identical_items_hash(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    seed_fx_rates().await?;
    let (_hub, laptops, _group, _ram, _panel) = seed_laptop_schema().await?;
    let brand = create!(Brand {
        slug: "acme",
        name: "Acme"
    })
    .await?;

    let (p1, _) = create_published_product_with_variant(
        &laptops,
        &brand,
        "alpha",
        "Alpha",
        "A1",
        json!({ "ram_gb": 16 }),
        100_000,
        vec![],
    )
    .await?;
    let (p2, _) = create_published_product_with_variant(
        &laptops,
        &brand,
        "beta",
        "Beta",
        "B1",
        json!({ "ram_gb": 32 }),
        150_000,
        vec![],
    )
    .await?;

    let existing_featured = upsert_featured(UpsertFeaturedComparisonInput {
        category_slug: "laptops".to_owned(),
        short_slug: Some("alpha-vs-beta".to_owned()),
        title: Some(localized(
            "Alpha vs Beta",
            "Alpha vs Beta",
            "Alpha vs Beta",
            "ألفا ضد بيتا",
        )),
        items: vec![
            ComparisonItem {
                product_id: p1.id,
                variant_id: None,
            },
            ComparisonItem {
                product_id: p2.id,
                variant_id: None,
            },
        ],
        is_featured: true,
    })
    .await?;

    let first = app
        .post("/compare/share")
        .json(json!({
            "category_slug": "laptops",
            "locale": "ja",
            "items": [
                { "product_slug": "beta" },
                { "product_slug": "alpha" }
            ]
        }))
        .await;
    first
        .assert_ok()
        .assert_header("x-ratelimit-limit", "60")
        .assert_json_path("short_slug", "alpha-vs-beta")
        .assert_json_path("url", "/ja/compare/s/alpha-vs-beta");

    let still_featured = Comparison::find_or_fail(existing_featured.id).await?;
    assert!(
        still_featured.is_featured,
        "sharing must not demote featured comparisons"
    );

    let (p3, _) = create_published_product_with_variant(
        &laptops,
        &brand,
        "gamma",
        "Gamma",
        "G1",
        json!({ "ram_gb": 64 }),
        200_000,
        vec![],
    )
    .await?;
    let _ = p3;

    let created = app
        .post("/compare/share")
        .json(json!({
            "category_slug": "laptops",
            "locale": "en",
            "items": [
                { "product_slug": "alpha" },
                { "product_slug": "gamma" }
            ]
        }))
        .await;
    created.assert_ok();
    let short_slug = created.json()["short_slug"].as_str().unwrap().to_owned();

    let repeat = app
        .post("/compare/share")
        .json(json!({
            "category_slug": "laptops",
            "locale": "en",
            "items": [
                { "product_slug": "gamma" },
                { "product_slug": "alpha" }
            ]
        }))
        .await;
    repeat.assert_ok().assert_json_path("short_slug", short_slug.as_str());

    let direct_compare = app.get("/en/compare/laptops?items=alpha,gamma").await;
    direct_compare.assert_ok();
    let direct_hash = direct_compare
        .assert_inertia()
        .prop("itemsHash")
        .and_then(Value::as_str)
        .unwrap()
        .to_owned();

    let shared_page_res = app.get(format!("/en/compare/s/{short_slug}")).await;
    shared_page_res.assert_ok();
    let shared_page = shared_page_res.assert_inertia();
    assert_eq!(shared_page.page().component, "Compare/Show");
    shared_page
        .equals("shortSlug", short_slug.as_str())
        .equals("itemsHash", direct_hash.as_str())
        .has_count("items", 2);

    let reloaded = Comparison::query()
        .filter(Comparison::short_slug.eq(&short_slug))
        .first_or_fail()
        .await?;
    assert_eq!(reloaded.views_count, 1);

    let mut extra_items = vec![
        json!({ "product_slug": "alpha" }),
        json!({ "product_slug": "beta" }),
        json!({ "product_slug": "gamma" }),
    ];
    for i in 1..=8 {
        let slug = format!("share-extra-{i}");
        create_published_product_with_variant(
            &laptops,
            &brand,
            &slug,
            &format!("Share Extra {i}"),
            &format!("SE{i}"),
            json!({ "ram_gb": 16 }),
            100_000,
            vec![],
        )
        .await?;
        extra_items.push(json!({ "product_slug": slug }));
    }
    app.post("/compare/share")
        .json(json!({
            "category_slug": "laptops",
            "items": extra_items,
        }))
        .await
        .assert_status(422);

    let too_many_raw: Vec<Value> = (0..21).map(|_| json!({ "product_slug": "alpha" })).collect();
    app.post("/compare/share")
        .json(json!({
            "category_slug": "laptops",
            "items": too_many_raw,
        }))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn search_api_and_blog_category_tag_pages_work(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    seed_fx_rates().await?;
    let (_hub, laptops, _group, _ram, _panel) = seed_laptop_schema().await?;
    let brand = create!(Brand {
        slug: "acme",
        name: "Acme"
    })
    .await?;

    let (p1, _) = create_published_product_with_variant(
        &laptops,
        &brand,
        "think-pro",
        "ThinkPro Carbon",
        "TPC-9",
        json!({ "ram_gb": 32 }),
        180_000,
        vec![],
    )
    .await?;
    create!(Product {
        category_id: laptops.id,
        brand_id: brand.id,
        slug: "think-draft",
        canonical_key: "acme:TD9",
        model_code: "TD9",
        name: "ThinkPro Draft",
        status: ProductStatus::Draft,
    })
    .await?;
    recompute_category_scores(laptops.id).await?;

    let search = app
        .get("/api/search?q=think&category=laptops&limit=5")
        .header("CF-IPCountry", "JP")
        .await;
    search
        .assert_ok()
        .assert_header("x-ratelimit-limit", "60")
        .assert_json_path("products.0.slug", "think-pro")
        .assert_json_path("products.0.defaultVariant.price.currency", "JPY");
    assert_eq!(search.json()["products"].as_array().unwrap().len(), 1);

    let cat_search = app.get("/api/search?q=lap").await;
    cat_search.assert_ok().assert_json_path("categories.0.slug", "laptops");

    let admin = User::factory().admin().create().await?;
    upsert_category(UpsertBlogCategoryInput {
        slug: "reviews".to_owned(),
        name: localized("Reviews", "Ulasan", "レビュー", "مراجعات"),
        ..Default::default()
    })
    .await?;
    upsert_category(UpsertBlogCategoryInput {
        slug: "news".to_owned(),
        name: localized("News", "Berita", "ニュース", "أخبار"),
        ..Default::default()
    })
    .await?;
    upsert_tag(UpsertBlogTagInput {
        slug: "benchmarks".to_owned(),
        name: localized("Benchmarks", "Benchmark", "ベンチマーク", "اختبارات"),
    })
    .await?;

    let published_post = upsert_post(
        admin.id,
        UpsertBlogPostInput {
            slug: "thinkpro-review".to_owned(),
            blog_category_slug: "reviews".to_owned(),
            title: localized("ThinkPro Review", "Ulasan ThinkPro", "ThinkProレビュー", "مراجعة"),
            excerpt: localized("Deep dive", "Mendalam", "詳細", "تحليل"),
            body_markdown: localized("# ThinkPro\nFast!", "# ThinkPro\nCepat!", "# ThinkPro\n速い", "# سريع"),
            status: Some(BlogStatus::Published),
            related_category_slug: Some("laptops".to_owned()),
            related_product_ids: vec![p1.id],
            tag_slugs: Some(vec!["benchmarks".to_owned()]),
            ..Default::default()
        },
    )
    .await?;
    upsert_post(
        admin.id,
        UpsertBlogPostInput {
            slug: "draft-post".to_owned(),
            blog_category_slug: "news".to_owned(),
            title: localized("Draft Post", "Draf", "下書き", "مسودة"),
            body_markdown: localized("Hidden", "Tersembunyi", "非公開", "مخفي"),
            status: Some(BlogStatus::Draft),
            tag_slugs: Some(vec!["benchmarks".to_owned()]),
            ..Default::default()
        },
    )
    .await?;

    let blog_index = app.get("/en/blog").await;
    blog_index.assert_ok();
    let blog_index_page = blog_index.assert_inertia();
    assert_eq!(blog_index_page.page().component, "Blog/Index");
    blog_index_page
        .has_count("posts.data", 1)
        .equals("posts.data.0.slug", published_post.slug.as_str());

    let by_cat = app.get("/en/blog/category/reviews").await;
    by_cat.assert_ok();
    let by_cat_page = by_cat.assert_inertia();
    assert_eq!(by_cat_page.page().component, "Blog/Index");
    by_cat_page
        .equals("activeCategory.slug", "reviews")
        .has_count("posts.data", 1);

    let by_tag = app.get("/en/blog/tag/benchmarks").await;
    by_tag.assert_ok();
    let by_tag_page = by_tag.assert_inertia();
    assert_eq!(by_tag_page.page().component, "Blog/Index");
    by_tag_page
        .equals("activeTag.slug", "benchmarks")
        .has_count("posts.data", 1);

    let blog_show = app.get("/en/blog/thinkpro-review").await;
    blog_show.assert_ok();
    let blog_show_page = blog_show.assert_inertia();
    assert_eq!(blog_show_page.page().component, "Blog/Show");
    blog_show_page
        .equals("post.slug", "thinkpro-review")
        .has("post.bodyMarkdown")
        .has_count("relatedProducts", 1)
        .equals("relatedProducts.0.slug", "think-pro")
        .equals("relatedCategory.slug", "laptops");

    app.get("/en/blog/draft-post").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn bundled_brand_logos_resolve_in_inertia_props_and_serve_static_webp(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    seed_fx_rates().await?;
    let (_hub, laptops, _group, _ram, _panel) = seed_laptop_schema().await?;

    let asus = create!(Brand {
        slug: "asus",
        name: "Asus"
    })
    .await?;
    let samaung = create!(Brand {
        slug: "samaung",
        name: "Samaung"
    })
    .await?;
    let apple = create!(Brand {
        slug: "apple",
        name: "Apple",
        logo_url: Some("/custom/apple.webp".to_owned()),
    })
    .await?;

    let (p_asus, _) = create_published_product_with_variant(
        &laptops,
        &asus,
        "asus-zenbook",
        "Asus Zenbook",
        "AZ1",
        json!({ "ram_gb": 16 }),
        120_000,
        vec![],
    )
    .await?;
    let (p_samaung, _) = create_published_product_with_variant(
        &laptops,
        &samaung,
        "samaung-book",
        "Samaung Book",
        "SB1",
        json!({ "ram_gb": 32 }),
        150_000,
        vec![],
    )
    .await?;
    let (_p_apple, _) = create_published_product_with_variant(
        &laptops,
        &apple,
        "apple-macbook",
        "Apple MacBook",
        "MB1",
        json!({ "ram_gb": 16 }),
        190_000,
        vec![],
    )
    .await?;
    recompute_category_scores(laptops.id).await?;

    upsert_featured(UpsertFeaturedComparisonInput {
        category_slug: laptops.slug.clone(),
        short_slug: Some("asus-vs-samaung".to_owned()),
        title: Some(localized(
            "Asus vs Samaung",
            "Asus vs Samaung",
            "Asus vs Samaung",
            "Asus vs Samaung",
        )),
        items: vec![
            ComparisonItem {
                product_id: p_asus.id,
                variant_id: None,
            },
            ComparisonItem {
                product_id: p_samaung.id,
                variant_id: None,
            },
        ],
        is_featured: true,
    })
    .await?;

    let home_res = app.get("/en").await;
    home_res.assert_ok();
    let home = home_res.assert_inertia();
    home.equals("featuredComparisons.0.items.0.brandLogoUrl", "/images/brands/asus.webp")
        .equals(
            "featuredComparisons.0.items.1.brandLogoUrl",
            "/images/brands/samsung.webp",
        )
        .satisfies("latestProducts", |items: Vec<Value>| {
            let find = |slug: &str| {
                items
                    .iter()
                    .find(|p| p["slug"] == slug)
                    .and_then(|p| p["brand"]["logoUrl"].as_str())
                    .map(str::to_owned)
            };
            find("asus-zenbook").as_deref() == Some("/images/brands/asus.webp")
                && find("samaung-book").as_deref() == Some("/images/brands/samsung.webp")
                && find("apple-macbook").as_deref() == Some("/custom/apple.webp")
        });

    let cat_res = app.get("/en/c/laptops").await;
    cat_res.assert_ok();
    let cat = cat_res.assert_inertia();
    cat.satisfies("brands", |brands: Vec<Value>| {
        let find = |slug: &str| {
            brands
                .iter()
                .find(|b| b["slug"] == slug)
                .and_then(|b| b["logoUrl"].as_str())
                .map(str::to_owned)
        };
        find("asus").as_deref() == Some("/images/brands/asus.webp")
            && find("samaung").as_deref() == Some("/images/brands/samsung.webp")
            && find("apple").as_deref() == Some("/custom/apple.webp")
    })
    .satisfies("products.data", |items: Vec<Value>| {
        let find = |slug: &str| {
            items
                .iter()
                .find(|p| p["slug"] == slug)
                .and_then(|p| p["brand"]["logoUrl"].as_str())
                .map(str::to_owned)
        };
        find("asus-zenbook").as_deref() == Some("/images/brands/asus.webp")
            && find("samaung-book").as_deref() == Some("/images/brands/samsung.webp")
            && find("apple-macbook").as_deref() == Some("/custom/apple.webp")
    });

    let product_res = app.get("/en/p/samaung-book").await;
    product_res.assert_ok();
    product_res
        .assert_inertia()
        .equals("brand.logoUrl", "/images/brands/samsung.webp");

    let compare_res = app
        .get("/en/compare/laptops?items=asus-zenbook,samaung-book,apple-macbook")
        .await;
    compare_res.assert_ok();
    compare_res
        .assert_inertia()
        .equals("items.0.brand.logoUrl", "/images/brands/asus.webp")
        .equals("items.1.brand.logoUrl", "/images/brands/samsung.webp")
        .equals("items.2.brand.logoUrl", "/custom/apple.webp");

    let search_res = app.get("/api/search?q=Samaung&category=laptops").await;
    search_res
        .assert_ok()
        .assert_json_path("products.0.brand.logoUrl", "/images/brands/samsung.webp");

    let asset = app.get("/images/brands/asus.webp").await;
    asset.assert_ok().assert_header_contains("content-type", "image/webp");

    Ok(())
}

#[laravel::test]
async fn category_facets_sort_by_popularity_and_editorial_seeder_supports_imported_slugs(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    seed_fx_rates().await?;
    let _admin = User::factory().admin().create().await?;

    let gpus = create!(Category {
        slug: "gpus",
        name: localized("GPUs", "GPU", "GPU", "بطاقات الرسومات"),
        tagline: localized("Compare GPUs", "Bandingkan GPU", "GPUを比較", "قارن البطاقات"),
        is_comparable: true,
        sort_order: 1,
    })
    .await?;
    let group = create!(SpecGroup {
        category_id: gpus.id,
        slug: "core",
        name: localized("Core", "Inti", "コア", "النواة"),
        score_weight: 1.0,
        sort_order: 1,
    })
    .await?;
    create!(SpecDefinition {
        category_id: gpus.id,
        spec_group_id: group.id,
        key: "vram_gb",
        label: localized("VRAM", "VRAM", "VRAM", "الذاكرة"),
        data_type: SpecDataType::Integer,
        unit: Some("GB".to_owned()),
        polarity: SpecPolarity::HigherBetter,
        scoring_weight: 1.0,
        is_filterable: true,
        sort_order: 1,
    })
    .await?;
    create!(SpecDefinition {
        category_id: gpus.id,
        spec_group_id: group.id,
        key: "empty_tier",
        label: localized("Empty Tier", "Kosong", "空", "فارغ"),
        data_type: SpecDataType::Enum,
        polarity: SpecPolarity::InfoOnly,
        scoring_weight: 0.0,
        is_filterable: true,
        sort_order: 2,
    })
    .await?;
    create!(SpecDefinition {
        category_id: gpus.id,
        spec_group_id: group.id,
        key: "memory_type",
        label: localized("Memory", "Memori", "メモリ", "الذاكرة"),
        data_type: SpecDataType::Enum,
        polarity: SpecPolarity::InfoOnly,
        scoring_weight: 0.0,
        is_filterable: true,
        sort_order: 3,
    })
    .await?;

    let nvidia = create!(Brand {
        slug: "nvidia",
        name: "NVIDIA"
    })
    .await?;
    let amd = create!(Brand {
        slug: "amd",
        name: "AMD"
    })
    .await?;
    let intel = create!(Brand {
        slug: "intel",
        name: "Intel"
    })
    .await?;

    create_published_product_with_variant(
        &gpus,
        &nvidia,
        "geforce-rtx-5090",
        "GeForce RTX 5090",
        "RTX5090",
        json!({ "vram_gb": 32, "memory_type": "gddr7" }),
        199_900,
        vec![],
    )
    .await?;
    create_published_product_with_variant(
        &gpus,
        &nvidia,
        "geforce-rtx-5080",
        "GeForce RTX 5080",
        "RTX5080",
        json!({ "vram_gb": 16, "memory_type": "gddr7" }),
        99_900,
        vec![],
    )
    .await?;
    create_published_product_with_variant(
        &gpus,
        &amd,
        "radeon-rx-9070-xt",
        "Radeon RX 9070 XT",
        "RX9070XT",
        json!({ "vram_gb": 16, "memory_type": "gddr6" }),
        59_900,
        vec![],
    )
    .await?;
    create_published_product_with_variant(
        &gpus,
        &intel,
        "arc-b580",
        "Arc B580",
        "B580",
        json!({ "vram_gb": 12, "memory_type": "gddr6x" }),
        24_900,
        vec![],
    )
    .await?;
    recompute_category_scores(gpus.id).await?;

    // Run resilient seeder twice to verify idempotency on imported-style slugs.
    app::seeders::blog_and_featured().await?;
    app::seeders::blog_and_featured().await?;

    let gpu_res = app.get("/id/c/gpus").await;
    gpu_res.assert_ok();
    gpu_res
        .assert_inertia()
        .equals("brands.0.slug", "nvidia")
        .has_count("filterDefinitions", 2)
        .equals("filterDefinitions.0.key", "vram_gb")
        .equals("filterDefinitions.1.key", "memory_type")
        .equals("filterDefinitions.1.options.0", "gddr7");

    let home_res = app.get("/id").await;
    home_res.assert_ok();
    let home = home_res.assert_inertia();
    home.has_count("featuredComparisons", 1)
        .equals("featuredComparisons.0.shortSlug", "desktop-gpus-2025")
        .has_count("featuredComparisons.0.items", 4)
        .has_count("latestPosts", 4);

    Ok(())
}
