use std::io::Cursor;

use app::actions::ingestion::{canonical_key, run_connector};
use app::actions::media::compress_image;
use app::actions::products::{UpsertProductInput, read_locked_fields, upsert_product};
use app::jobs::{RecalculateCategoryScoresJob, RunSourceConnectorJob};
use app::models::{
    Category, LocalizedText, Product, ProductBenchmark, ProductExternalRef, ProductImage, ProductReview, ProductStatus,
    ProductVariant, SpecDataType, SpecDefinition, SpecGroup, SpecPolarity, SyncRun, SyncStatus,
};
use app::services::ingestion::{
    CanonicalProductPayload, EprelConnector, IngestionImageInput, SourceConnector, StructuredFeedConnector,
};
use image::{ImageFormat, Rgba, RgbaImage};
use laravel::http::client;
use laravel::model::create;
use laravel::queue;
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;
use serde_json::json;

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

fn en(text: &str) -> LocalizedText {
    LocalizedText {
        en: Some(text.to_owned()),
        ..Default::default()
    }
}

async fn seed_smartphone_category() -> laravel::Result<Category> {
    let category = create!(Category {
        slug: "smartphones",
        name: en("Smartphones"),
        is_comparable: true,
    })
    .await?;

    let group = create!(SpecGroup {
        category: &category,
        slug: "hardware",
        name: en("Hardware"),
        score_weight: 1.0,
    })
    .await?;

    create!(SpecDefinition {
        category: &category,
        spec_group: &group,
        key: "battery_mah",
        label: en("Battery"),
        data_type: SpecDataType::Integer,
        polarity: SpecPolarity::HigherBetter,
        scoring_weight: 1.0,
    })
    .await?;

    create!(SpecDefinition {
        category: &category,
        spec_group: &group,
        key: "chipset",
        label: en("Chipset"),
        data_type: SpecDataType::String,
        polarity: SpecPolarity::InfoOnly,
    })
    .await?;

    create!(SpecDefinition {
        category: &category,
        spec_group: &group,
        key: "ram_gb",
        label: en("RAM"),
        data_type: SpecDataType::Integer,
        polarity: SpecPolarity::HigherBetter,
        scoring_weight: 1.0,
    })
    .await?;

    Ok(category)
}

async fn seed_eprel_categories() -> laravel::Result<(Category, Category, Category)> {
    let smart_tvs = create!(Category {
        slug: "smart-tvs",
        name: en("Smart TVs"),
        is_comparable: true,
    })
    .await?;
    let tv_group = create!(SpecGroup {
        category: &smart_tvs,
        slug: "efficiency",
        name: en("Efficiency"),
        score_weight: 1.0,
    })
    .await?;
    for (key, data_type, polarity) in [
        (
            "eprel_registration_number",
            SpecDataType::String,
            SpecPolarity::InfoOnly,
        ),
        ("energy_class", SpecDataType::String, SpecPolarity::EnumRank),
        ("energy_kwh_year", SpecDataType::Number, SpecPolarity::LowerBetter),
        ("noise_dba", SpecDataType::Number, SpecPolarity::LowerBetter),
        ("display_size_in", SpecDataType::Number, SpecPolarity::HigherBetter),
    ] {
        create!(SpecDefinition {
            category: &smart_tvs,
            spec_group: &tv_group,
            key,
            label: en(key),
            data_type,
            polarity,
            scoring_weight: if polarity == SpecPolarity::InfoOnly { 0.0 } else { 1.0 },
        })
        .await?;
    }

    let fridges = create!(Category {
        slug: "refrigerators",
        name: en("Refrigerators"),
        is_comparable: true,
    })
    .await?;
    let fridge_group = create!(SpecGroup {
        category: &fridges,
        slug: "efficiency",
        name: en("Efficiency"),
        score_weight: 1.0,
    })
    .await?;
    for (key, data_type, polarity) in [
        (
            "eprel_registration_number",
            SpecDataType::String,
            SpecPolarity::InfoOnly,
        ),
        ("energy_class", SpecDataType::String, SpecPolarity::EnumRank),
        ("energy_kwh_year", SpecDataType::Number, SpecPolarity::LowerBetter),
        ("noise_dba", SpecDataType::Number, SpecPolarity::LowerBetter),
        ("net_capacity_l", SpecDataType::Number, SpecPolarity::HigherBetter),
        ("fridge_capacity_l", SpecDataType::Number, SpecPolarity::HigherBetter),
        ("freezer_capacity_l", SpecDataType::Number, SpecPolarity::HigherBetter),
    ] {
        create!(SpecDefinition {
            category: &fridges,
            spec_group: &fridge_group,
            key,
            label: en(key),
            data_type,
            polarity,
            scoring_weight: if polarity == SpecPolarity::InfoOnly { 0.0 } else { 1.0 },
        })
        .await?;
    }

    let smartphones = seed_smartphone_category().await?;

    Ok((smart_tvs, fridges, smartphones))
}

#[laravel::test]
async fn structured_feed_deduplicates_via_external_ref_gtin_and_canonical_key(
    _app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let _category = seed_smartphone_category().await?;
    let png = make_png(640, 480, 11);

    // Pre-existing product matched via Tier 2 (gtin)
    let existing_gtin = upsert_product(UpsertProductInput {
        category_slug: "smartphones".to_owned(),
        brand_slug: "acme".to_owned(),
        canonical_key: "acme:legacy-b".to_owned(),
        gtin: Some("0123456789012".to_owned()),
        model_code: "LEGACY-B".to_owned(),
        name: "Phone B Old".to_owned(),
        base_specs: json!({ "battery_mah": 4000, "chipset": "OldChip" }),
        spec_provenance: json!({ "battery_mah": "estimated", "chipset": "estimated" }),
        ..Default::default()
    })
    .await?;

    // Pre-existing product matched via Tier 3 (canonical_key)
    let existing_canon = upsert_product(UpsertProductInput {
        category_slug: "smartphones".to_owned(),
        brand_slug: "acme".to_owned(),
        canonical_key: canonical_key("Acme", "Phone C"),
        gtin: None,
        model_code: "Phone C".to_owned(),
        name: "Phone C Old".to_owned(),
        base_specs: json!({ "battery_mah": 4200 }),
        spec_provenance: json!({ "battery_mah": "estimated" }),
        ..Default::default()
    })
    .await?;

    let feed_payload = json!([
        {
            "source_name": "structured_feed",
            "external_id": "feed-a",
            "gtin": "0999999999001",
            "brand_slug": "acme",
            "brand_name": "Acme",
            "model_code": "PHONE-A",
            "category_slug": "smartphones",
            "name": "Phone A",
            "summary": { "en": "Flagship phone A" },
            "specs": { "battery_mah": 5000, "chipset": "Snap X", "ram_gb": 12 },
            "provenance": { "battery_mah": "official", "chipset": "official", "ram_gb": "official" },
            "variants": [
                {
                    "slug": "256gb",
                    "label": "12GB / 256GB",
                    "gtin": "0999999999002",
                    "is_default": true,
                    "base_price_usd_cents": 79900,
                    "spec_overrides": { "ram_gb": 12 }
                }
            ],
            "images": [
                {
                    "source_url": "https://example.com/phone-a.png",
                    "variant_slug": "256gb",
                    "alt_text": { "en": "Phone A front" },
                    "is_primary": true,
                    "sort_order": 0
                }
            ],
            "reviews": [
                {
                    "url": "https://youtu.be/dQw4w9WgXcQ?si=tracking",
                    "title": "Phone A review"
                }
            ],
            "benchmarks": [
                {
                    "suite": "geekbench6",
                    "metric": "single_core",
                    "score": 2200.0,
                    "source": "lab_tested"
                },
                {
                    "variant_slug": "256gb",
                    "suite": "geekbench6",
                    "metric": "multi_core",
                    "score": 7100.0,
                    "source": "lab_tested"
                }
            ]
        },
        {
            "source_name": "structured_feed",
            "external_id": "feed-b",
            "gtin": "0123456789012",
            "brand_slug": "acme",
            "model_code": "RENAMED-B",
            "category_slug": "smartphones",
            "name": "Phone B Updated",
            "specs": { "battery_mah": 4800, "chipset": "NewChip" },
            "provenance": { "battery_mah": "official", "chipset": "official" }
        },
        {
            "source_name": "structured_feed",
            "external_id": "feed-c",
            "brand_slug": "Acme",
            "model_code": "Phone  C",
            "category_slug": "smartphones",
            "name": "Phone C Updated",
            "specs": { "battery_mah": 4600, "chipset": "ChipC" },
            "provenance": { "battery_mah": "official", "chipset": "official" }
        }
    ]);

    let http = client::fake()
        .with(
            "example.com/feed.json",
            client::response()
                .status(200)
                .header("content-type", "application/json")
                .body(serde_json::to_vec(&feed_payload).unwrap()),
        )
        .with(
            "example.com/phone-a.png",
            client::response()
                .status(200)
                .header("content-type", "image/png")
                .body(png.clone()),
        )
        .prevent_stray_requests();

    let connector =
        StructuredFeedConnector::with_source("https://example.com/feed.json", Some("feed-secret".to_owned()));
    let client = client::Client::new();

    let first_run = run_connector(&connector, &client, "public").await?;
    assert_eq!(first_run.status, SyncStatus::Succeeded);
    assert_eq!(first_run.items_processed, 3);
    assert_eq!(first_run.items_created, 1);
    assert_eq!(first_run.items_updated, 2);
    assert_eq!(first_run.items_skipped, 0);
    assert!(first_run.error_summary.is_none());

    http.assert_sent(|req| {
        req.url() == "https://example.com/feed.json" && req.header("authorization") == Some("Bearer feed-secret")
    });

    assert_eq!(Product::query().count().await?, 3);
    assert_eq!(ProductVariant::query().count().await?, 1);
    assert_eq!(ProductImage::query().count().await?, 1);
    assert_eq!(ProductReview::query().count().await?, 1);
    assert_eq!(ProductExternalRef::query().count().await?, 3);

    let reloaded_b = Product::find_or_fail(existing_gtin.id).await?;
    assert_eq!(reloaded_b.name, "Phone B Updated");
    assert_eq!(reloaded_b.base_specs["battery_mah"], 4800);

    let reloaded_c = Product::find_or_fail(existing_canon.id).await?;
    assert_eq!(reloaded_c.name, "Phone C Updated");
    assert_eq!(reloaded_c.base_specs["chipset"], "ChipC");

    let phone_a = Product::query()
        .filter(Product::canonical_key.eq(canonical_key("acme", "PHONE-A")))
        .first()
        .await?
        .expect("phone A created");
    assert_eq!(phone_a.status, ProductStatus::Draft);
    assert_eq!(phone_a.computed_scores["total_metrics"], 2);

    let phone_a_variant = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(phone_a.id) & ProductVariant::slug.eq("256gb"))
        .first()
        .await?
        .expect("phone A 256gb variant");
    assert_eq!(
        ProductBenchmark::query()
            .filter(ProductBenchmark::product_id.eq(phone_a.id))
            .count()
            .await?,
        2
    );
    let variant_bench = ProductBenchmark::query()
        .filter(
            ProductBenchmark::product_id.eq(phone_a.id)
                & ProductBenchmark::variant_id.eq(phone_a_variant.id)
                & ProductBenchmark::metric.eq("multi_core"),
        )
        .first()
        .await?
        .expect("variant-scoped benchmark created for new product and variant");
    assert_eq!(variant_bench.score, 7100.0);

    // Running exact same feed a second time skips all 3 rows via source_hash.
    let second_run = run_connector(&connector, &client, "public").await?;
    assert_eq!(second_run.status, SyncStatus::Succeeded);
    assert_eq!(second_run.items_processed, 3);
    assert_eq!(second_run.items_created, 0);
    assert_eq!(second_run.items_updated, 0);
    assert_eq!(second_run.items_skipped, 3);

    assert_eq!(Product::query().count().await?, 3);
    assert_eq!(ProductVariant::query().count().await?, 1);
    assert_eq!(ProductImage::query().count().await?, 1);
    assert_eq!(ProductReview::query().count().await?, 1);

    // Tier 1 external_ref match wins even when gtin and model_code change.
    let renamed_payload = json!([
        {
            "source_name": "structured_feed",
            "external_id": "feed-a",
            "gtin": "0999999999999",
            "brand_slug": "acme",
            "model_code": "PHONE-A-MK2",
            "category_slug": "smartphones",
            "name": "Phone A Renamed",
            "specs": { "battery_mah": 5200, "chipset": "Snap X2", "ram_gb": 16 },
            "provenance": { "battery_mah": "official", "chipset": "official", "ram_gb": "official" }
        }
    ]);
    drop(http);
    let _http2 = client::fake()
        .with(
            "example.com/feed-v2.json",
            client::response()
                .status(200)
                .header("content-type", "application/json")
                .body(serde_json::to_vec(&renamed_payload).unwrap()),
        )
        .prevent_stray_requests();

    let v2_connector = StructuredFeedConnector::with_source("https://example.com/feed-v2.json", None);
    let third_run = run_connector(&v2_connector, &client, "public").await?;
    assert_eq!(third_run.status, SyncStatus::Succeeded);
    assert_eq!(third_run.items_created, 0);
    assert_eq!(third_run.items_updated, 1);
    assert_eq!(Product::query().count().await?, 3);

    let phone_a_after = Product::find_or_fail(phone_a.id).await?;
    assert_eq!(phone_a_after.name, "Phone A Renamed");
    assert_eq!(phone_a_after.base_specs["battery_mah"], 5200);

    Ok(())
}

#[laravel::test]
async fn sync_respects_locked_fields_edited_by_admin(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let _category = seed_smartphone_category().await?;

    let initial = json!([
        {
            "source_name": "structured_feed",
            "external_id": "lock-1",
            "brand_slug": "acme",
            "model_code": "LOCK-ONE",
            "category_slug": "smartphones",
            "name": "Initial Name",
            "specs": { "battery_mah": 4500, "chipset": "Snap 1", "ram_gb": 8 },
            "provenance": { "battery_mah": "estimated", "chipset": "estimated", "ram_gb": "estimated" }
        }
    ]);

    let updated = json!([
        {
            "source_name": "structured_feed",
            "external_id": "lock-1",
            "brand_slug": "acme",
            "model_code": "LOCK-ONE",
            "category_slug": "smartphones",
            "name": "Feed Overwrite Name",
            "specs": { "battery_mah": 6000, "chipset": "Snap 2", "ram_gb": 16 },
            "provenance": { "battery_mah": "official", "chipset": "official", "ram_gb": "official" }
        }
    ]);

    let _http = client::fake()
        .with(
            "example.com/initial.json",
            client::response()
                .status(200)
                .header("content-type", "application/json")
                .body(serde_json::to_vec(&initial).unwrap()),
        )
        .with(
            "example.com/updated.json",
            client::response()
                .status(200)
                .header("content-type", "application/json")
                .body(serde_json::to_vec(&updated).unwrap()),
        )
        .prevent_stray_requests();

    let client = client::Client::new();
    let c1 = StructuredFeedConnector::with_source("https://example.com/initial.json", None);
    let r1 = run_connector(&c1, &client, "public").await?;
    assert_eq!(r1.items_created, 1);

    let product = Product::query()
        .filter(Product::canonical_key.eq(canonical_key("acme", "LOCK-ONE")))
        .first()
        .await?
        .expect("seeded product");
    assert!(read_locked_fields(&product.locked_fields).is_empty());

    // Admin curates name and battery_mah -> locks those two fields only.
    upsert_product(UpsertProductInput {
        category_slug: "smartphones".to_owned(),
        brand_slug: "acme".to_owned(),
        canonical_key: product.canonical_key.clone(),
        model_code: product.model_code.clone(),
        name: "Curated Admin Name".to_owned(),
        base_specs: json!({ "battery_mah": 5100 }),
        spec_provenance: json!({ "battery_mah": "lab_tested" }),
        lock_edited_fields: true,
        ..Default::default()
    })
    .await?;

    let c2 = StructuredFeedConnector::with_source("https://example.com/updated.json", None);
    let r2 = run_connector(&c2, &client, "public").await?;
    assert_eq!(r2.status, SyncStatus::Succeeded);
    assert_eq!(r2.items_updated, 1);

    let after = Product::find_or_fail(product.id).await?;
    assert_eq!(after.name, "Curated Admin Name");
    assert_eq!(after.base_specs["battery_mah"], 5100);
    assert_eq!(after.spec_provenance["battery_mah"], "lab_tested");
    assert_eq!(after.base_specs["chipset"], "Snap 2");
    assert_eq!(after.spec_provenance["chipset"], "official");
    assert_eq!(after.base_specs["ram_gb"], 16);

    let locked = read_locked_fields(&after.locked_fields);
    assert!(locked.contains("name"));
    assert!(locked.contains("specs.battery_mah"));
    assert!(!locked.contains("specs.chipset"));
    assert!(!locked.contains("specs.ram_gb"));

    Ok(())
}

#[laravel::test]
async fn eprel_connector_is_enrich_only_and_never_creates_new_products(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let (_smart_tvs, _fridges, _smartphones) = seed_eprel_categories().await?;
    let connector = EprelConnector::new();
    assert!(connector.is_enrich_only());
    assert_eq!(connector.name(), "eprel");

    let tv = upsert_product(UpsertProductInput {
        category_slug: "smart-tvs".to_owned(),
        brand_slug: "lumina".to_owned(),
        canonical_key: canonical_key("lumina", "TV-55"),
        gtin: Some("4000000000001".to_owned()),
        model_code: "TV-55".to_owned(),
        name: "Lumina 55 OLED".to_owned(),
        base_specs: json!({ "display_size_in": 55, "energy_class": "G" }),
        spec_provenance: json!({ "display_size_in": "estimated", "energy_class": "estimated" }),
        ..Default::default()
    })
    .await?;

    let locked_tv = upsert_product(UpsertProductInput {
        category_slug: "smart-tvs".to_owned(),
        brand_slug: "lumina".to_owned(),
        canonical_key: canonical_key("lumina", "TV-65"),
        gtin: Some("4000000000002".to_owned()),
        model_code: "TV-65".to_owned(),
        name: "Lumina 65 OLED".to_owned(),
        base_specs: json!({ "energy_class": "E", "energy_kwh_year": 140 }),
        spec_provenance: json!({ "energy_class": "lab_tested", "energy_kwh_year": "estimated" }),
        lock_edited_fields: true,
        ..Default::default()
    })
    .await?;

    let fridge = upsert_product(UpsertProductInput {
        category_slug: "refrigerators".to_owned(),
        brand_slug: "nord".to_owned(),
        canonical_key: canonical_key("nord", "FR-400"),
        gtin: None,
        model_code: "FR-400".to_owned(),
        name: "Nord Cool 400".to_owned(),
        base_specs: json!({}),
        ..Default::default()
    })
    .await?;

    let phone = upsert_product(UpsertProductInput {
        category_slug: "smartphones".to_owned(),
        brand_slug: "acme".to_owned(),
        canonical_key: canonical_key("acme", "P-1"),
        gtin: Some("4000000000099".to_owned()),
        model_code: "P-1".to_owned(),
        name: "Phone Not Eligible".to_owned(),
        base_specs: json!({ "battery_mah": 5000 }),
        ..Default::default()
    })
    .await?;

    let tv_hits = json!({
        "hits": [
            {
                "eprelRegistrationNumber": "EPREL-UNKNOWN-1",
                "gtin": "4999999999999",
                "supplierOrTrademark": "GhostBrand",
                "modelIdentifier": "GHOST-99",
                "energyClass": "A",
                "energyConsAnnual": 50,
                "noiseEmissions": 0
            },
            {
                "eprelRegistrationNumber": "EPREL-TV-55",
                "gtin": "4000000000001",
                "supplierOrTrademark": "Lumina",
                "modelIdentifier": "TV-55",
                "name": "SHOULD NOT OVERWRITE",
                "display_size_in": 99,
                "energyClass": "F",
                "energyConsAnnual": 77,
                "noiseEmissions": 18
            },
            {
                "eprelRegistrationNumber": "EPREL-TV-65",
                "gtin": "4000000000002",
                "supplierOrTrademark": "Lumina",
                "modelIdentifier": "TV-65",
                "energyClass": "G",
                "energyConsAnnual": 110
            },
            {
                "eprelRegistrationNumber": "EPREL-PHONE-BAD",
                "gtin": "4000000000099",
                "supplierOrTrademark": "Acme",
                "modelIdentifier": "P-1",
                "energyClass": "A",
                "energyConsAnnual": 5
            }
        ]
    });

    let fridge_hits = json!({
        "hits": [
            {
                "eprelRegistrationNumber": "EPREL-FR-400",
                "supplierOrTrademark": "Nord",
                "modelIdentifier": "FR-400",
                "energyClass": "C",
                "energyConsAnnual": 168,
                "noiseEmissions": 35,
                "totalVolume": 400,
                "volumeFreshFood": 280,
                "volumeFrozen": 120
            }
        ]
    });

    let _http = client::fake()
        .with(
            "eprel.ec.europa.eu/api/products/electronicdisplays",
            client::response()
                .status(200)
                .header("content-type", "application/json")
                .body(serde_json::to_vec(&tv_hits).unwrap()),
        )
        .with(
            "eprel.ec.europa.eu/api/products/refrigeratingappliances2019",
            client::response()
                .status(200)
                .header("content-type", "application/json")
                .body(serde_json::to_vec(&fridge_hits).unwrap()),
        )
        .prevent_stray_requests();

    let run = run_connector(&connector, &client::Client::new(), "public").await?;
    assert_eq!(run.status, SyncStatus::Succeeded);
    assert_eq!(run.items_created, 0);
    assert_eq!(run.items_updated, 3);
    assert_eq!(run.items_skipped, 2);
    assert_eq!(Product::query().count().await?, 4);

    let tv_after = Product::find_or_fail(tv.id).await?;
    assert_eq!(tv_after.name, "Lumina 55 OLED");
    assert_eq!(tv_after.base_specs["display_size_in"], 55);
    assert_eq!(tv_after.spec_provenance["display_size_in"], "estimated");
    assert_eq!(tv_after.base_specs["eprel_registration_number"], "EPREL-TV-55");
    assert_eq!(tv_after.base_specs["energy_class"], "F");
    assert_eq!(tv_after.base_specs["energy_kwh_year"], 77);
    assert_eq!(tv_after.base_specs["noise_dba"], 18);
    assert_eq!(tv_after.spec_provenance["eprel_registration_number"], "official");
    assert_eq!(tv_after.spec_provenance["energy_class"], "official");
    assert_eq!(tv_after.spec_provenance["energy_kwh_year"], "official");
    assert_eq!(tv_after.spec_provenance["noise_dba"], "official");

    let locked_after = Product::find_or_fail(locked_tv.id).await?;
    assert_eq!(locked_after.base_specs["energy_class"], "E");
    assert_eq!(locked_after.spec_provenance["energy_class"], "lab_tested");
    assert_eq!(locked_after.base_specs["energy_kwh_year"], 140);
    assert_eq!(locked_after.base_specs["eprel_registration_number"], "EPREL-TV-65");
    assert_eq!(locked_after.spec_provenance["eprel_registration_number"], "official");

    let fridge_after = Product::find_or_fail(fridge.id).await?;
    assert_eq!(fridge_after.base_specs["eprel_registration_number"], "EPREL-FR-400");
    assert_eq!(fridge_after.base_specs["energy_class"], "C");
    assert_eq!(fridge_after.base_specs["energy_kwh_year"], 168);
    assert_eq!(fridge_after.base_specs["noise_dba"], 35);
    assert_eq!(fridge_after.base_specs["net_capacity_l"], 400);
    assert_eq!(fridge_after.base_specs["fridge_capacity_l"], 280);
    assert_eq!(fridge_after.base_specs["freezer_capacity_l"], 120);
    assert_eq!(fridge_after.spec_provenance["net_capacity_l"], "official");
    assert_eq!(fridge_after.spec_provenance["fridge_capacity_l"], "official");
    assert_eq!(fridge_after.spec_provenance["freezer_capacity_l"], "official");

    let phone_after = Product::find_or_fail(phone.id).await?;
    assert!(phone_after.base_specs.get("energy_class").is_none());

    Ok(())
}

struct StubPayloadsConnector {
    payloads: Vec<CanonicalProductPayload>,
}

impl SourceConnector for StubPayloadsConnector {
    fn name(&self) -> &'static str {
        "structured_feed"
    }

    fn is_enrich_only(&self) -> bool {
        false
    }

    fn fetch<'a>(
        &'a self,
        _ctx: &'a app::services::ingestion::IngestionContext,
    ) -> app::services::ingestion::BoxFuture<'a, laravel::Result<Vec<CanonicalProductPayload>>> {
        let payloads = self.payloads.clone();
        Box::pin(async move { Ok(payloads) })
    }
}

#[laravel::test]
async fn sync_keeps_products_without_images_in_draft_and_mirrors_valid_images_compressed(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let category = seed_smartphone_category().await?;
    let oversized_png = make_png(2000, 1000, 33);
    let expected = compress_image(&oversized_png).expect("compress expected PNG");

    let _http = client::fake()
        .with(
            "example.com/valid-phone.png",
            client::response()
                .status(200)
                .header("content-type", "image/png")
                .body(oversized_png),
        )
        .prevent_stray_requests();

    let connector = StubPayloadsConnector {
        payloads: vec![
            CanonicalProductPayload {
                source_name: "structured_feed".to_owned(),
                external_id: "no-img-1".to_owned(),
                brand_slug: "acme".to_owned(),
                model_code: "NO-IMG-1".to_owned(),
                category_slug: "smartphones".to_owned(),
                name: "Draft Without Image".to_owned(),
                specs: json!({ "battery_mah": 4500 }),
                provenance: json!({ "battery_mah": "official" }),
                ..Default::default()
            },
            CanonicalProductPayload {
                source_name: "structured_feed".to_owned(),
                external_id: "with-img-1".to_owned(),
                brand_slug: "acme".to_owned(),
                model_code: "WITH-IMG-1".to_owned(),
                category_slug: "smartphones".to_owned(),
                name: "Phone With Image".to_owned(),
                specs: json!({ "battery_mah": 5200 }),
                provenance: json!({ "battery_mah": "official" }),
                images: vec![IngestionImageInput {
                    source_url: "https://example.com/valid-phone.png".to_owned(),
                    alt_text: en("Hero view"),
                    is_primary: true,
                    sort_order: 0,
                    ..Default::default()
                }],
                ..Default::default()
            },
            CanonicalProductPayload {
                source_name: "structured_feed".to_owned(),
                external_id: "bad-row-1".to_owned(),
                brand_slug: "acme".to_owned(),
                model_code: "BAD-ROW-1".to_owned(),
                category_slug: "smartphones".to_owned(),
                name: "Bad Spec Product".to_owned(),
                specs: json!({ "unknown_spec_key": 123 }),
                ..Default::default()
            },
        ],
    };

    let q = queue::fake();
    let run = run_connector(&connector, &client::Client::new(), "public").await?;

    assert_eq!(run.status, SyncStatus::Partial);
    assert_eq!(run.items_processed, 3);
    assert_eq!(run.items_created, 2);
    assert_eq!(run.items_updated, 0);
    assert_eq!(run.items_skipped, 0);
    let summary = run.error_summary.expect("expected error summary for bad row");
    assert!(summary.contains("unknown_spec_key"), "unexpected summary: {summary}");

    q.assert_pushed_where::<RecalculateCategoryScoresJob>(|job| job.category_id == category.id);
    drop(q);

    // Bad row rolled back cleanly.
    assert_eq!(Product::query().count().await?, 2);
    assert!(
        Product::query()
            .filter(Product::canonical_key.eq(canonical_key("acme", "BAD-ROW-1")))
            .first()
            .await?
            .is_none()
    );

    let no_img = Product::query()
        .filter(Product::canonical_key.eq(canonical_key("acme", "NO-IMG-1")))
        .first()
        .await?
        .expect("no-image product created");
    assert_eq!(no_img.status, ProductStatus::Draft);
    assert_eq!(
        ProductImage::query()
            .filter(ProductImage::product_id.eq(no_img.id))
            .count()
            .await?,
        0
    );

    let with_img = Product::query()
        .filter(Product::canonical_key.eq(canonical_key("acme", "WITH-IMG-1")))
        .first()
        .await?
        .expect("image product created");
    assert_eq!(with_img.status, ProductStatus::Draft);
    let img = ProductImage::query()
        .filter(ProductImage::product_id.eq(with_img.id))
        .first()
        .await?
        .expect("mirrored image row");
    assert_eq!(img.storage_disk, "public");
    assert_eq!(img.content_hash, expected.content_hash);
    assert_eq!(img.source_url.as_deref(), Some("https://example.com/valid-phone.png"));
    assert_eq!(
        img.path_or_url,
        format!(
            "products/smartphones/{}/{}.{}",
            with_img.slug, expected.content_hash, expected.ext
        )
    );
    disk.assert_exists(&img.path_or_url).await;

    let stored_files: Vec<String> = disk.all_files("products").try_collect().await?;
    assert_eq!(stored_files, vec![img.path_or_url]);

    drop(_http);
    // Verify job and CLI command run EPREL end-to-end.
    let _eprel_http = client::fake()
        .with(
            "eprel.ec.europa.eu/api/products/electronicdisplays",
            client::response()
                .status(200)
                .header("content-type", "application/json")
                .body(br#"{"hits":[]}"#.to_vec()),
        )
        .with(
            "eprel.ec.europa.eu/api/products/refrigeratingappliances2019",
            client::response()
                .status(200)
                .header("content-type", "application/json")
                .body(br#"{"hits":[]}"#.to_vec()),
        )
        .prevent_stray_requests();

    app.job(RunSourceConnectorJob {
        connector: "eprel".to_owned(),
    })
    .await
    .assert_succeeded();

    app.command("picapare:sync eprel")
        .await
        .assert_successful()
        .assert_output_contains("connector=eprel");

    assert!(SyncRun::query().filter(SyncRun::connector.eq("eprel")).count().await? >= 2);

    Ok(())
}
