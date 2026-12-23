use laravel::db::seeder;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use crate::actions::media::{HttpClient, mirror_from_url};
use crate::actions::products::{
    BenchmarkInput, UpdateProductByIdInput, UpsertProductInput, update_product_by_id, upsert_benchmark, upsert_product,
};
use crate::actions::reviews::{ReviewInput, upsert_review};
use crate::actions::scoring::recompute_category_scores;
use crate::actions::variants::{VariantInput, VariantRegionalPriceInput, upsert_variant};
use crate::config::picapare::Picapare;
use crate::models::{Category, Currency, LocalizedText, Product, ProductImage, ProductStatus};

use super::loc;

const LEAF_CATEGORIES: [&str; 6] = ["smartphones", "laptops", "cpus", "gpus", "smart-tvs", "refrigerators"];

struct VariantSeed {
    slug: &'static str,
    label: &'static str,
    sku: &'static str,
    is_default: bool,
    base_price_usd_cents: i64,
    spec_overrides: Value,
}

struct ImageSeed {
    url: &'static str,
    alt_en: &'static str,
    alt_id: &'static str,
}

struct ReviewSeed {
    url: &'static str,
    title: &'static str,
    creator: &'static str,
    locale: &'static str,
    verdict_en: &'static str,
    verdict_id: &'static str,
}

struct BenchSeed {
    variant_slug: Option<&'static str>,
    suite: &'static str,
    metric: &'static str,
    score: f64,
    unit: &'static str,
    source: &'static str,
}

struct ProductSeed {
    category_slug: &'static str,
    brand_slug: &'static str,
    brand_name: &'static str,
    slug: &'static str,
    model_code: &'static str,
    name: &'static str,
    summary: LocalizedText,
    release_date: &'static str,
    base_specs: Value,
    spec_provenance: Value,
    variants: Vec<VariantSeed>,
    images: Vec<ImageSeed>,
    reviews: Vec<ReviewSeed>,
    benchmarks: Vec<BenchSeed>,
}

fn var(
    slug: &'static str,
    label: &'static str,
    sku: &'static str,
    is_default: bool,
    usd_cents: i64,
    spec_overrides: Value,
) -> VariantSeed {
    VariantSeed {
        slug,
        label,
        sku,
        is_default,
        base_price_usd_cents: usd_cents,
        spec_overrides,
    }
}

fn img(url: &'static str, alt_en: &'static str, alt_id: &'static str) -> ImageSeed {
    ImageSeed { url, alt_en, alt_id }
}

fn rev(
    url: &'static str,
    title: &'static str,
    creator: &'static str,
    locale: &'static str,
    verdict_en: &'static str,
    verdict_id: &'static str,
) -> ReviewSeed {
    ReviewSeed {
        url,
        title,
        creator,
        locale,
        verdict_en,
        verdict_id,
    }
}

fn bench(suite: &'static str, metric: &'static str, score: f64, unit: &'static str, source: &'static str) -> BenchSeed {
    BenchSeed {
        variant_slug: None,
        suite,
        metric,
        score,
        unit,
        source,
    }
}

fn bench_variant(
    variant_slug: &'static str,
    suite: &'static str,
    metric: &'static str,
    score: f64,
    unit: &'static str,
    source: &'static str,
) -> BenchSeed {
    BenchSeed {
        variant_slug: Some(variant_slug),
        suite,
        metric,
        score,
        unit,
        source,
    }
}

fn regional_prices(usd_cents: i64) -> Vec<VariantRegionalPriceInput> {
    let usd = usd_cents as f64 / 100.0;
    let round_to = |val: f64, step: i64| -> i64 { (((val / step as f64).round()) as i64).max(1) * step };
    vec![
        VariantRegionalPriceInput {
            currency: Currency::Idr,
            amount_minor: round_to(usd * 16_200.0, 10_000),
            source: "seed".to_owned(),
        },
        VariantRegionalPriceInput {
            currency: Currency::Eur,
            amount_minor: round_to(usd * 92.0, 100),
            source: "seed".to_owned(),
        },
        VariantRegionalPriceInput {
            currency: Currency::Jpy,
            amount_minor: round_to(usd * 154.0, 100),
            source: "seed".to_owned(),
        },
        VariantRegionalPriceInput {
            currency: Currency::Sar,
            amount_minor: round_to(usd * 375.0, 100),
            source: "seed".to_owned(),
        },
        VariantRegionalPriceInput {
            currency: Currency::Aed,
            amount_minor: round_to(usd * 367.25, 100),
            source: "seed".to_owned(),
        },
    ]
}

fn parse_date(raw: &str) -> Date {
    raw.parse().expect("valid seeded ISO date")
}

#[seeder(without_events)]
pub async fn catalog() -> laravel::Result<()> {
    let media_disk = laravel::config().section::<Picapare>().media_disk.clone();
    let http_client = HttpClient::new();

    let mut products = Vec::with_capacity(36);
    products.extend(smartphones());
    products.extend(laptops());
    products.extend(cpus());
    products.extend(gpus());
    products.extend(smart_tvs());
    products.extend(refrigerators());

    for seed in products {
        let canonical_key = format!("{}:{}", seed.brand_slug, seed.model_code.to_ascii_lowercase());
        let existed_before = Product::query()
            .filter(Product::canonical_key.eq(&canonical_key))
            .exists()
            .await?;
        let product = upsert_product(UpsertProductInput {
            category_slug: seed.category_slug.to_owned(),
            brand_slug: seed.brand_slug.to_owned(),
            brand_name: Some(seed.brand_name.to_owned()),
            slug: Some(seed.slug.to_owned()),
            canonical_key,
            gtin: None,
            model_code: seed.model_code.to_owned(),
            name: seed.name.to_owned(),
            summary: seed.summary,
            release_date: Some(parse_date(seed.release_date)),
            status: None,
            base_specs: seed.base_specs,
            spec_provenance: seed.spec_provenance,
            benchmarks: Vec::new(),
            lock_edited_fields: false,
        })
        .await?;

        for (index, variant) in seed.variants.into_iter().enumerate() {
            upsert_variant(
                &product,
                VariantInput {
                    slug: variant.slug.to_owned(),
                    label: variant.label.to_owned(),
                    sku: Some(variant.sku.to_owned()),
                    gtin: None,
                    is_default: variant.is_default,
                    base_price_usd_cents: variant.base_price_usd_cents,
                    spec_overrides: variant.spec_overrides,
                    sort_order: index as i32,
                    regional_prices: regional_prices(variant.base_price_usd_cents),
                },
            )
            .await?;
        }

        for (index, image) in seed.images.into_iter().enumerate() {
            let already_mirrored = ProductImage::query()
                .filter(ProductImage::product_id.eq(product.id) & ProductImage::source_url.eq(image.url))
                .exists()
                .await?;
            if already_mirrored {
                continue;
            }

            let alt = LocalizedText {
                en: Some(image.alt_en.to_owned()),
                id: Some(image.alt_id.to_owned()),
                ja: None,
                ar: None,
            };
            mirror_from_url(
                &product,
                None,
                image.url,
                alt,
                index == 0,
                index as i32,
                &http_client,
                &media_disk,
            )
            .await?;
        }

        for (index, review) in seed.reviews.into_iter().enumerate() {
            let verdict = LocalizedText {
                en: Some(review.verdict_en.to_owned()),
                id: Some(review.verdict_id.to_owned()),
                ja: None,
                ar: None,
            };
            upsert_review(
                product.id,
                ReviewInput {
                    url: review.url.to_owned(),
                    title: review.title.to_owned(),
                    creator_name: Some(review.creator.to_owned()),
                    thumbnail_url: None,
                    locale: Some(review.locale.to_owned()),
                    verdict_summary: verdict,
                    sort_order: index as i32,
                },
            )
            .await?;
        }

        for item in seed.benchmarks {
            upsert_benchmark(
                product.id,
                BenchmarkInput {
                    variant_slug: item.variant_slug.map(str::to_owned),
                    suite: item.suite.to_owned(),
                    metric: item.metric.to_owned(),
                    score: item.score,
                    unit: Some(item.unit.to_owned()),
                    source: item.source.to_owned(),
                    tested_at: None,
                },
            )
            .await?;
        }

        if !existed_before && product.status != ProductStatus::Published {
            update_product_by_id(
                product.id,
                UpdateProductByIdInput {
                    status: Some(ProductStatus::Published),
                    ..Default::default()
                },
            )
            .await?;
        }
    }

    for slug in LEAF_CATEGORIES {
        let category = Category::query()
            .filter(Category::slug.eq(slug))
            .first_or_fail()
            .await?;
        recompute_category_scores(category.id).await?;
    }

    Ok(())
}

fn smartphones() -> Vec<ProductSeed> {
    vec![
        ProductSeed {
            category_slug: "smartphones",
            brand_slug: "apple",
            brand_name: "Apple",
            slug: "iphone-16-pro-max",
            model_code: "A3296",
            name: "iPhone 16 Pro Max",
            summary: loc(
                "Titanium flagship powered by A18 Pro with 6.9-inch LTPO OLED and 5x tetraprism telephoto.",
                "Flagship titanium dengan chip A18 Pro, layar LTPO OLED 6,9 inci, dan telefoto 5x.",
                "A18 Proと6.9インチLTPO OLED、5倍望遠を備えたチタニウムフラッグシップ。",
                "هاتف رائد من التيتانيوم بمعالج A18 Pro وشاشة 6.9 بوصة وتقريب بصري 5x.",
            ),
            release_date: "2024-09-20",
            base_specs: json!({
                "display_size_in": 6.9,
                "panel_type": "ltpo_oled",
                "refresh_rate_hz": 120,
                "peak_brightness_nits": 2000,
                "chipset": "Apple A18 Pro",
                "ram_gb": 8,
                "storage_gb": 256,
                "geekbench_single": 3450,
                "geekbench_multi": 8650,
                "os": "ios",
                "main_camera_mp": 48,
                "main_sensor_in": 0.78,
                "ultrawide_mp": 48,
                "telephoto_zoom_x": 5.0,
                "has_ois": true,
                "battery_mah": 4685,
                "wired_charging_w": 30,
                "wireless_charging_w": 25,
                "weight_g": 227,
                "thickness_mm": 8.25,
                "ip_rating": "ip68",
                "has_5g": true
            }),
            spec_provenance: json!({
                "display_size_in": "official",
                "geekbench_single": "benchmark",
                "geekbench_multi": "benchmark",
                "battery_mah": "lab_tested",
                "wired_charging_w": "lab_tested"
            }),
            variants: vec![
                var(
                    "256gb",
                    "8GB / 256GB — Desert Titanium",
                    "MYWX3",
                    true,
                    119_900,
                    json!({ "storage_gb": 256 }),
                ),
                var(
                    "512gb",
                    "8GB / 512GB — Natural Titanium",
                    "MYX13",
                    false,
                    139_900,
                    json!({ "storage_gb": 512 }),
                ),
                var(
                    "1tb",
                    "8GB / 1TB — Black Titanium",
                    "MYX43",
                    false,
                    159_900,
                    json!({ "storage_gb": 1024 }),
                ),
            ],
            images: vec![
                img(
                    "https://www.apple.com/newsroom/images/2024/09/apple-debuts-iphone-16-pro-and-iphone-16-pro-max/tile/Apple-iPhone-16-Pro-hero-240909-lp.jpg.og.jpg",
                    "iPhone 16 Pro Max official press hero",
                    "Foto resmi iPhone 16 Pro Max",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/a/ad/About_iPhone_16_Pro_Max_Natural_Titanium.jpg/1280px-About_iPhone_16_Pro_Max_Natural_Titanium.jpg",
                    "iPhone 16 Pro Max Natural Titanium",
                    "iPhone 16 Pro Max Natural Titanium",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=xQwfnYh2dmY",
                "Apple iPhone 16 Pro Max full review",
                "GSMArena Official",
                "en",
                "Class-leading video stabilization and sustained efficiency; slow wired charging.",
                "Stabilisasi video terbaik di kelasnya dan efisiensi tinggi; pengisian kabel lebih lambat.",
            )],
            benchmarks: vec![
                bench("geekbench6", "single_core", 3450.0, "pts", "geekbench"),
                bench("geekbench6", "multi_core", 8650.0, "pts", "geekbench"),
            ],
        },
        ProductSeed {
            category_slug: "smartphones",
            brand_slug: "samsung",
            brand_name: "Samsung",
            slug: "samsung-galaxy-s25-ultra",
            model_code: "SM-S938B",
            name: "Samsung Galaxy S25 Ultra",
            summary: loc(
                "Snapdragon 8 Elite productivity flagship with built-in S Pen, 200MP main sensor, and anti-reflective LTPO AMOLED.",
                "Flagship produktivitas Snapdragon 8 Elite dengan S Pen bawaan, kamera 200MP, dan AMOLED anti-refleksi.",
                "Sペン内蔵・Snapdragon 8 Elite・反射防止LTPO AMOLED搭載の最上位機。",
                "هاتف إنتاجية رائد بمعالج Snapdragon 8 Elite وقلم S Pen وشاشة مضادة للانعكاس.",
            ),
            release_date: "2025-02-07",
            base_specs: json!({
                "display_size_in": 6.9,
                "panel_type": "ltpo_amoled",
                "refresh_rate_hz": 120,
                "peak_brightness_nits": 2600,
                "chipset": "Snapdragon 8 Elite for Galaxy",
                "ram_gb": 12,
                "storage_gb": 256,
                "geekbench_single": 3180,
                "geekbench_multi": 10050,
                "os": "android",
                "main_camera_mp": 200,
                "main_sensor_in": 0.77,
                "ultrawide_mp": 50,
                "telephoto_zoom_x": 5.0,
                "has_ois": true,
                "battery_mah": 5000,
                "wired_charging_w": 45,
                "wireless_charging_w": 15,
                "weight_g": 218,
                "thickness_mm": 8.2,
                "ip_rating": "ip68",
                "has_5g": true
            }),
            spec_provenance: json!({
                "display_size_in": "official",
                "geekbench_single": "benchmark",
                "geekbench_multi": "benchmark",
                "main_sensor_in": "lab_tested"
            }),
            variants: vec![
                var(
                    "12-256gb",
                    "12GB / 256GB — Titanium Silverblue",
                    "SM-S938BZSB",
                    true,
                    129_900,
                    json!({ "storage_gb": 256 }),
                ),
                var(
                    "12-512gb",
                    "12GB / 512GB — Titanium Black",
                    "SM-S938BZKB",
                    false,
                    141_900,
                    json!({ "storage_gb": 512 }),
                ),
                var(
                    "12-1tb",
                    "12GB / 1TB — Titanium Gray",
                    "SM-S938BZTB",
                    false,
                    165_900,
                    json!({ "storage_gb": 1024 }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/a/a3/S25_Ultra_Titanium_Silver_Blue.jpg/1280px-S25_Ultra_Titanium_Silver_Blue.jpg",
                    "Samsung Galaxy S25 Ultra Titanium Silver Blue",
                    "Samsung Galaxy S25 Ultra Titanium Silver Blue",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/6/60/Rear_view_of_the_Samsung_Galaxy_S25_Ultra_smartphone.jpg/1280px-Rear_view_of_the_Samsung_Galaxy_S25_Ultra_smartphone.jpg",
                    "Samsung Galaxy S25 Ultra rear camera layout",
                    "Kamera belakang Samsung Galaxy S25 Ultra",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=XkXbkxtBlwY",
                "Samsung Galaxy S25 Ultra full review",
                "GSMArena Official",
                "en",
                "Top-tier anti-reflective glass and rounded ergonomics; modest battery bump.",
                "Kaca anti-refleksi terbaik dan ergonomi lebih nyaman; peningkatan baterai moderat.",
            )],
            benchmarks: vec![
                bench("geekbench6", "single_core", 3180.0, "pts", "geekbench"),
                bench("geekbench6", "multi_core", 10050.0, "pts", "geekbench"),
            ],
        },
        ProductSeed {
            category_slug: "smartphones",
            brand_slug: "google",
            brand_name: "Google",
            slug: "google-pixel-9-pro-xl",
            model_code: "GZC4K",
            name: "Google Pixel 9 Pro XL",
            summary: loc(
                "Clean Android flagship with Tensor G4, 3000-nit Super Actua OLED, and natural computational photography.",
                "Flagship Android bersih dengan Tensor G4, OLED Super Actua 3000 nit, dan fotografi komputasional natural.",
                "Tensor G4と3000nit Super Actua OLEDを備える純正Androidフラッグシップ。",
                "هاتف أندرويد نقي بمعالج Tensor G4 وسطوع 3000 شمعة وتصوير حسابي متميز.",
            ),
            release_date: "2024-08-22",
            base_specs: json!({
                "display_size_in": 6.8,
                "panel_type": "ltpo_oled",
                "refresh_rate_hz": 120,
                "peak_brightness_nits": 3000,
                "chipset": "Google Tensor G4",
                "ram_gb": 16,
                "storage_gb": 128,
                "geekbench_single": 1950,
                "geekbench_multi": 4820,
                "os": "android",
                "main_camera_mp": 50,
                "main_sensor_in": 0.76,
                "ultrawide_mp": 48,
                "telephoto_zoom_x": 5.0,
                "has_ois": true,
                "battery_mah": 5060,
                "wired_charging_w": 37,
                "wireless_charging_w": 23,
                "weight_g": 221,
                "thickness_mm": 8.5,
                "ip_rating": "ip68",
                "has_5g": true
            }),
            spec_provenance: json!({
                "display_size_in": "official",
                "peak_brightness_nits": "official",
                "geekbench_single": "benchmark",
                "geekbench_multi": "benchmark"
            }),
            variants: vec![
                var(
                    "16-128gb",
                    "16GB / 128GB — Porcelain",
                    "GA05906",
                    true,
                    109_900,
                    json!({ "storage_gb": 128 }),
                ),
                var(
                    "16-256gb",
                    "16GB / 256GB — Obsidian",
                    "GA05907",
                    false,
                    119_900,
                    json!({ "storage_gb": 256 }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/e/e5/Google_Pixel_9_Pro_XL_%28back%29.jpg/1280px-Google_Pixel_9_Pro_XL_%28back%29.jpg",
                    "Google Pixel 9 Pro XL rear view",
                    "Tampilan belakang Google Pixel 9 Pro XL",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/e/eb/Camera_of_Google_Pixel_9_Pro_-_1.jpg/1280px-Camera_of_Google_Pixel_9_Pro_-_1.jpg",
                    "Google Pixel 9 Pro camera bar close-up",
                    "Modul kamera Google Pixel 9 Pro",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=fybgemCCPYI",
                "Google Pixel 9 Pro XL review",
                "GSMArena Official",
                "en",
                "Brightest calibrated display in its tier and reliable stills; Tensor trails rivals in multi-core.",
                "Layar paling terang di kelasnya dan hasil foto konsisten; skor multi-core tertinggal.",
            )],
            benchmarks: vec![
                bench("geekbench6", "single_core", 1950.0, "pts", "geekbench"),
                bench("geekbench6", "multi_core", 4820.0, "pts", "geekbench"),
            ],
        },
        ProductSeed {
            category_slug: "smartphones",
            brand_slug: "oneplus",
            brand_name: "OnePlus",
            slug: "oneplus-13",
            model_code: "CPH2653",
            name: "OnePlus 13",
            summary: loc(
                "High-value Snapdragon 8 Elite flagship featuring a 6000mAh silicon-carbon battery, IP69, and 100W charging.",
                "Flagship bernilai tinggi dengan Snapdragon 8 Elite, baterai 6000mAh, sertifikasi IP69, dan cas 100W.",
                "6000mAhシリコンカーボン電池・IP69・100W充電を備えるコスパフラッグシップ。",
                "هاتف رائد بقيمة عالية وبطارية 6000 مللي أمبير ومقاومة IP69 وشحن 100 واط.",
            ),
            release_date: "2025-01-07",
            base_specs: json!({
                "display_size_in": 6.82,
                "panel_type": "ltpo_amoled",
                "refresh_rate_hz": 120,
                "peak_brightness_nits": 4500,
                "chipset": "Snapdragon 8 Elite",
                "ram_gb": 12,
                "storage_gb": 256,
                "geekbench_single": 3150,
                "geekbench_multi": 9820,
                "os": "android",
                "main_camera_mp": 50,
                "main_sensor_in": 0.7,
                "ultrawide_mp": 50,
                "telephoto_zoom_x": 3.0,
                "has_ois": true,
                "battery_mah": 6000,
                "wired_charging_w": 100,
                "wireless_charging_w": 50,
                "weight_g": 210,
                "thickness_mm": 8.5,
                "ip_rating": "ip69",
                "has_5g": true
            }),
            spec_provenance: json!({
                "battery_mah": "official",
                "ip_rating": "official",
                "geekbench_single": "benchmark",
                "geekbench_multi": "benchmark"
            }),
            variants: vec![
                var(
                    "12-256gb",
                    "12GB / 256GB — Black Eclipse",
                    "CPH2653-256",
                    true,
                    89_900,
                    json!({ "ram_gb": 12, "storage_gb": 256 }),
                ),
                var(
                    "16-512gb",
                    "16GB / 512GB — Midnight Ocean",
                    "CPH2653-512",
                    false,
                    99_900,
                    json!({ "ram_gb": 16, "storage_gb": 512 }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/1/14/OnePlus_13_back.jpg/1280px-OnePlus_13_back.jpg",
                    "OnePlus 13 rear design",
                    "Desain belakang OnePlus 13",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/1/13/OnePlus_13_volume_slider.jpg/1280px-OnePlus_13_volume_slider.jpg",
                    "OnePlus 13 alert slider detail",
                    "Detail alert slider OnePlus 13",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=-kuG6RgL32c",
                "OnePlus 13 Review: The Bar Has Been Set!!",
                "Marques Brownlee",
                "en",
                "Standout endurance, IP69 sealing, and fast 100W charging below rival flagship pricing.",
                "Daya tahan baterai luar biasa, IP69, dan cas 100W di bawah harga rival.",
            )],
            benchmarks: vec![
                bench("geekbench6", "single_core", 3150.0, "pts", "geekbench"),
                bench("geekbench6", "multi_core", 9820.0, "pts", "geekbench"),
            ],
        },
        ProductSeed {
            category_slug: "smartphones",
            brand_slug: "xiaomi",
            brand_name: "Xiaomi",
            slug: "xiaomi-15-ultra",
            model_code: "25010PN30G",
            name: "Xiaomi 15 Ultra",
            summary: loc(
                "Camera-first flagship uniting a 1-inch Leica main sensor with a 200MP periscope telephoto lens.",
                "Flagship kamera dengan sensor utama Leica 1 inci dan lensa telefoto periskop 200MP.",
                "1インチ型ライカセンサーと200MPペリスコープ望遠を搭載したカメラ特化機。",
                "هاتف تصوير رائد يجمع مستشعر Leica بحجم 1 بوصة مع عدسة تقريب 200 ميجابكسل.",
            ),
            release_date: "2025-03-02",
            base_specs: json!({
                "display_size_in": 6.73,
                "panel_type": "ltpo_amoled",
                "refresh_rate_hz": 120,
                "peak_brightness_nits": 3200,
                "chipset": "Snapdragon 8 Elite",
                "ram_gb": 16,
                "storage_gb": 512,
                "geekbench_single": 3120,
                "geekbench_multi": 9700,
                "os": "android",
                "main_camera_mp": 50,
                "main_sensor_in": 1.0,
                "ultrawide_mp": 50,
                "telephoto_zoom_x": 4.3,
                "has_ois": true,
                "battery_mah": 5410,
                "wired_charging_w": 90,
                "wireless_charging_w": 80,
                "weight_g": 226,
                "thickness_mm": 9.35,
                "ip_rating": "ip68",
                "has_5g": true
            }),
            spec_provenance: json!({
                "main_sensor_in": "official",
                "battery_mah": "official",
                "geekbench_single": "benchmark",
                "geekbench_multi": "benchmark"
            }),
            variants: vec![
                var(
                    "16-512gb",
                    "16GB / 512GB — Silver Chrome",
                    "25010PN30G-512",
                    true,
                    149_900,
                    json!({ "storage_gb": 512 }),
                ),
                var(
                    "16-1tb",
                    "16GB / 1TB — Black",
                    "25010PN30G-1TB",
                    false,
                    169_900,
                    json!({ "storage_gb": 1024 }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/d/d8/Xiaomi_15_Ultra_001.jpg/1280px-Xiaomi_15_Ultra_001.jpg",
                    "Xiaomi 15 Ultra rear view",
                    "Tampilan belakang Xiaomi 15 Ultra",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/c/c1/Xiaomi_15_Ultra_002.jpg/1280px-Xiaomi_15_Ultra_002.jpg",
                    "Xiaomi 15 Ultra Leica camera module",
                    "Modul kamera Leica Xiaomi 15 Ultra",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=IksM2YockJk",
                "Xiaomi 15 Ultra full review",
                "GSMArena Official",
                "en",
                "1-inch sensor and 200MP periscope lead low-light stills; thick camera bump.",
                "Sensor 1 inci dan periskop 200MP unggul di minim cahaya; modul kamera tebal.",
            )],
            benchmarks: vec![
                bench("geekbench6", "single_core", 3120.0, "pts", "geekbench"),
                bench("geekbench6", "multi_core", 9700.0, "pts", "geekbench"),
            ],
        },
        ProductSeed {
            category_slug: "smartphones",
            brand_slug: "samsung",
            brand_name: "Samsung",
            slug: "samsung-galaxy-z-fold-6",
            model_code: "SM-F956B",
            name: "Samsung Galaxy Z Fold 6",
            summary: loc(
                "Book-style foldable with IP48 sealing, dual 120Hz LTPO AMOLED panels, and multitasking software.",
                "Ponsel lipat bergaya buku dengan IP48, layar ganda LTPO AMOLED 120Hz, dan multitasking matang.",
                "IP48防塵防水と両面120Hz LTPO AMOLEDを備えた横折りフラッグシップ。",
                "هاتف قابل للطي بمعيار IP48 وشاشتين 120 هرتز ونظام تعدد مهام متطور.",
            ),
            release_date: "2024-07-24",
            base_specs: json!({
                "display_size_in": 7.6,
                "panel_type": "ltpo_amoled",
                "refresh_rate_hz": 120,
                "peak_brightness_nits": 2600,
                "chipset": "Snapdragon 8 Gen 3 for Galaxy",
                "ram_gb": 12,
                "storage_gb": 256,
                "geekbench_single": 2250,
                "geekbench_multi": 6980,
                "os": "android",
                "main_camera_mp": 50,
                "main_sensor_in": 0.64,
                "ultrawide_mp": 12,
                "telephoto_zoom_x": 3.0,
                "has_ois": true,
                "battery_mah": 4400,
                "wired_charging_w": 25,
                "wireless_charging_w": 15,
                "weight_g": 239,
                "thickness_mm": 5.6,
                "ip_rating": "ip48",
                "has_5g": true
            }),
            spec_provenance: json!({
                "display_size_in": "official",
                "ip_rating": "official",
                "geekbench_single": "benchmark",
                "geekbench_multi": "benchmark"
            }),
            variants: vec![
                var(
                    "12-256gb",
                    "12GB / 256GB — Silver Shadow",
                    "SM-F956BZSA",
                    true,
                    189_900,
                    json!({ "storage_gb": 256 }),
                ),
                var(
                    "12-512gb",
                    "12GB / 512GB — Navy",
                    "SM-F956BDBA",
                    false,
                    201_900,
                    json!({ "storage_gb": 512 }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/7/7a/Samsung_Galaxy_Z_Fold_6_%282%29.jpg/1280px-Samsung_Galaxy_Z_Fold_6_%282%29.jpg",
                    "Samsung Galaxy Z Fold 6 overview",
                    "Tampilan Samsung Galaxy Z Fold 6",
                ),
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/0/0c/Samsung_Galaxy_Z_Fold6.png",
                    "Samsung Galaxy Z Fold 6 studio view",
                    "Foto studio Samsung Galaxy Z Fold 6",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=h19WbJTvTck",
                "Samsung Galaxy Z Fold 6 Long Term Review",
                "Eugoson Quorch",
                "en",
                "Refined hinge, lighter build, and mature split-screen OS; charging stays modest at 25W.",
                "Engsel lebih rapi, bodi lebih ringan, dan multitasking matang; cas 25W masih konservatif.",
            )],
            benchmarks: vec![
                bench("geekbench6", "single_core", 2250.0, "pts", "geekbench"),
                bench("geekbench6", "multi_core", 6980.0, "pts", "geekbench"),
            ],
        },
    ]
}

fn laptops() -> Vec<ProductSeed> {
    vec![
        ProductSeed {
            category_slug: "laptops",
            brand_slug: "apple",
            brand_name: "Apple",
            slug: "macbook-pro-14-m4-pro",
            model_code: "MX2E3",
            name: "MacBook Pro 14 (M4 Pro)",
            summary: loc(
                "14.2-inch Mini-LED pro laptop with M4 Pro silicon, Thunderbolt 5, and sustained quiet performance.",
                "Laptop pro Mini-LED 14,2 inci dengan chip M4 Pro, Thunderbolt 5, dan performa sustained senyap.",
                "M4 ProとThunderbolt 5、Mini-LEDディスプレイを搭載する14.2インチプロ向けノート。",
                "حاسوب محمول احترافي بشاشة Mini-LED ومعالج M4 Pro ومنافذ Thunderbolt 5.",
            ),
            release_date: "2024-11-08",
            base_specs: json!({
                "display_size_in": 14.2,
                "panel_type": "mini_led",
                "refresh_rate_hz": 120,
                "resolution_px": "3024x1964",
                "brightness_nits": 1600,
                "cpu_model": "Apple M4 Pro (12-core)",
                "gpu_model": "Apple 16-core GPU",
                "ram_gb": 24,
                "storage_gb": 512,
                "geekbench_multi": 22300,
                "battery_wh": 72.4,
                "battery_life_hours": 17.5,
                "charging_w": 70,
                "thunderbolt_or_usb4": true,
                "wifi_standard": "wifi_6e",
                "webcam_p": 1080,
                "weight_kg": 1.60,
                "thickness_mm": 15.5,
                "os": "macos"
            }),
            spec_provenance: json!({
                "display_size_in": "official",
                "brightness_nits": "official",
                "geekbench_multi": "benchmark",
                "battery_life_hours": "lab_tested"
            }),
            variants: vec![
                var(
                    "24-512gb",
                    "24GB / 512GB — M4 Pro 12C",
                    "MX2H3",
                    true,
                    199_900,
                    json!({ "ram_gb": 24, "storage_gb": 512 }),
                ),
                var(
                    "24-1tb",
                    "24GB / 1TB — M4 Pro 14C",
                    "MX2J3",
                    false,
                    239_900,
                    json!({ "ram_gb": 24, "storage_gb": 1024, "geekbench_multi": 23100 }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/2/22/A_2021_14-inch_Silver_MacBook_Pro.jpg/1280px-A_2021_14-inch_Silver_MacBook_Pro.jpg",
                    "14-inch MacBook Pro chassis",
                    "Bodi MacBook Pro 14 inci",
                ),
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/8/85/2019_16-inch_MacBook_Pro_%2849183242933%29.jpg",
                    "MacBook Pro display and keyboard",
                    "Layar dan keyboard MacBook Pro",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=-zxJBLNEj7w",
                "M4 Pro 14\" MacBook Pro Review (2024)",
                "MobileTechReview",
                "en",
                "Benchmark-leading unplugged multi-core speed paired with top-class Mini-LED XDR brightness.",
                "Performa multi-core tanpa colok terbaik di kelasnya dengan layar Mini-LED XDR tajam.",
            )],
            benchmarks: vec![bench("geekbench6", "multi_core", 22300.0, "pts", "geekbench")],
        },
        ProductSeed {
            category_slug: "laptops",
            brand_slug: "lenovo",
            brand_name: "Lenovo",
            slug: "lenovo-thinkpad-x1-carbon-gen-12",
            model_code: "21KC001BUS",
            name: "Lenovo ThinkPad X1 Carbon Gen 12",
            summary: loc(
                "1.09 kg carbon-fiber enterprise ultrabook combining legendary keyboard travel and full legacy ports.",
                "Ultrabook bisnis serat karbon 1,09 kg dengan keyboard ikonik dan port lengkap.",
                "1.09kgの軽量カーボン筐体と定評あるキーボード、充実したポートを備えるビジネス機。",
                "حاسوب أعمال من ألياف الكربون بوزن 1.09 كجم ولوحة مفاتيح ممتازة ومنافذ كاملة.",
            ),
            release_date: "2024-03-15",
            base_specs: json!({
                "display_size_in": 14.0,
                "panel_type": "oled",
                "refresh_rate_hz": 120,
                "resolution_px": "2880x1800",
                "brightness_nits": 400,
                "cpu_model": "Intel Core Ultra 7 155H",
                "gpu_model": "Intel Arc Graphics",
                "ram_gb": 16,
                "storage_gb": 512,
                "geekbench_multi": 12400,
                "battery_wh": 57.0,
                "battery_life_hours": 11.5,
                "charging_w": 65,
                "thunderbolt_or_usb4": true,
                "wifi_standard": "wifi_6e",
                "webcam_p": 1080,
                "weight_kg": 1.09,
                "thickness_mm": 14.96,
                "os": "windows"
            }),
            spec_provenance: json!({
                "weight_kg": "official",
                "geekbench_multi": "benchmark",
                "battery_life_hours": "lab_tested"
            }),
            variants: vec![
                var(
                    "16-512gb",
                    "16GB / 512GB — Ultra 7 155H",
                    "21KC001BUS",
                    true,
                    169_900,
                    json!({ "ram_gb": 16, "storage_gb": 512 }),
                ),
                var(
                    "32-1tb",
                    "32GB / 1TB — Ultra 7 165U",
                    "21KC002CUS",
                    false,
                    209_900,
                    json!({ "ram_gb": 32, "storage_gb": 1024 }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/4/48/Lenovo_ThinkPad_X1_Carbon_Ultrabook.jpg/1280px-Lenovo_ThinkPad_X1_Carbon_Ultrabook.jpg",
                    "Lenovo ThinkPad X1 Carbon open view",
                    "Lenovo ThinkPad X1 Carbon terbuka",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/5/5a/Lenovo_ThinkPad_X1_Carbon_014_%2810774123843%29.jpg/1280px-Lenovo_ThinkPad_X1_Carbon_014_%2810774123843%29.jpg",
                    "Lenovo ThinkPad X1 Carbon side profile",
                    "Profil samping Lenovo ThinkPad X1 Carbon",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=oh1zjR3gueA",
                "Lenovo ThinkPad X1 Carbon Gen 12 (2024) Review",
                "MobileTechReview",
                "en",
                "Unmatched typing ergonomics at 1.09 kg with HDMI and USB-A intact.",
                "Ergonomi mengetik terbaik di bobot 1,09 kg lengkap dengan port HDMI dan USB-A.",
            )],
            benchmarks: vec![bench("geekbench6", "multi_core", 12400.0, "pts", "geekbench")],
        },
        ProductSeed {
            category_slug: "laptops",
            brand_slug: "dell",
            brand_name: "Dell",
            slug: "dell-xps-13-9350",
            model_code: "XPS9350-LL",
            name: "Dell XPS 13 (9350 Lunar Lake)",
            summary: loc(
                "Compact CNC aluminum ultraportable upgraded with Intel Core Ultra Series 2 efficiency.",
                "Ultraportable aluminium CNC ringkas dengan efisiensi Intel Core Ultra Series 2.",
                "Intel Core Ultra Series 2で省電力性能を大幅に高めたCNCアルミモバイル。",
                "حاسوب محمول مدمج من الألومنيوم مع كفاءة عالية من معالج Intel Core Ultra Series 2.",
            ),
            release_date: "2024-09-24",
            base_specs: json!({
                "display_size_in": 13.4,
                "panel_type": "oled",
                "refresh_rate_hz": 60,
                "resolution_px": "2880x1800",
                "brightness_nits": 400,
                "cpu_model": "Intel Core Ultra 7 258V",
                "gpu_model": "Intel Arc 140V",
                "ram_gb": 32,
                "storage_gb": 512,
                "geekbench_multi": 11100,
                "battery_wh": 55.0,
                "battery_life_hours": 16.0,
                "charging_w": 60,
                "thunderbolt_or_usb4": true,
                "wifi_standard": "wifi_7",
                "webcam_p": 1080,
                "weight_kg": 1.19,
                "thickness_mm": 15.3,
                "os": "windows"
            }),
            spec_provenance: json!({
                "battery_wh": "official",
                "geekbench_multi": "benchmark",
                "battery_life_hours": "lab_tested"
            }),
            variants: vec![
                var(
                    "32-512gb",
                    "32GB / 512GB — OLED",
                    "XPS9350-512",
                    true,
                    159_900,
                    json!({ "storage_gb": 512 }),
                ),
                var(
                    "32-1tb",
                    "32GB / 1TB — OLED",
                    "XPS9350-1TB",
                    false,
                    179_900,
                    json!({ "storage_gb": 1024 }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/6/62/Dell_XPS_13_9350.jpg/1280px-Dell_XPS_13_9350.jpg",
                    "Dell XPS 13 9350 laptop",
                    "Laptop Dell XPS 13 9350",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/5/5c/Dell_XPS_13_9350_and_9300.jpg/1280px-Dell_XPS_13_9350_and_9300.jpg",
                    "Dell XPS 13 9350 side-by-side comparison",
                    "Perbandingan Dell XPS 13 9350",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=Ym6av2u5DYU",
                "2024 Dell XPS 13 REVIEW: Lunar Lake vs. Snapdragon X Elite",
                "Andrew Marc David",
                "en",
                "Massive battery jump over Meteor Lake; minimalist capacitive function row divides users.",
                "Lompatan baterai besar dibanding generasi sebelumnya; baris fungsi kapasitif perlu adaptasi.",
            )],
            benchmarks: vec![bench("geekbench6", "multi_core", 11100.0, "pts", "geekbench")],
        },
        ProductSeed {
            category_slug: "laptops",
            brand_slug: "asus",
            brand_name: "ASUS",
            slug: "asus-rog-zephyrus-g14-2024",
            model_code: "GA403UV",
            name: "ASUS ROG Zephyrus G14 (2024)",
            summary: loc(
                "1.5 kg aluminum gaming & creator laptop pairing a 3K 120Hz OLED screen with Ryzen 9 and RTX 40-series graphics.",
                "Laptop gaming & kreator aluminium 1,5 kg dengan layar OLED 3K 120Hz, Ryzen 9, dan RTX seri 40.",
                "1.5kgのアルミ筐体に3K 120Hz OLEDとRyzen 9・RTX 40シリーズを搭載。",
                "حاسوب ألعاب ومبدعين بوزن 1.5 كجم وشاشة OLED 3K 120Hz ومعالج Ryzen 9.",
            ),
            release_date: "2024-02-20",
            base_specs: json!({
                "display_size_in": 14.0,
                "panel_type": "oled",
                "refresh_rate_hz": 120,
                "resolution_px": "2880x1800",
                "brightness_nits": 500,
                "cpu_model": "AMD Ryzen 9 8945HS",
                "gpu_model": "NVIDIA RTX 4060 Laptop",
                "ram_gb": 16,
                "storage_gb": 1024,
                "geekbench_multi": 12800,
                "battery_wh": 73.0,
                "battery_life_hours": 10.0,
                "charging_w": 180,
                "thunderbolt_or_usb4": true,
                "wifi_standard": "wifi_6e",
                "webcam_p": 1080,
                "weight_kg": 1.50,
                "thickness_mm": 15.9,
                "os": "windows"
            }),
            spec_provenance: json!({
                "weight_kg": "official",
                "battery_wh": "official",
                "geekbench_multi": "benchmark",
                "battery_life_hours": "lab_tested"
            }),
            variants: vec![
                var(
                    "rtx4060-16-1tb",
                    "16GB / 1TB — RTX 4060",
                    "GA403UV-G14",
                    true,
                    159_900,
                    json!({ "ram_gb": 16 }),
                ),
                var(
                    "rtx4070-32-1tb",
                    "32GB / 1TB — RTX 4070",
                    "GA403UI-G14",
                    false,
                    199_900,
                    json!({ "ram_gb": 32, "gpu_model": "NVIDIA RTX 4070 Laptop" }),
                ),
            ],
            images: vec![
                img(
                    "https://dlcdnwebimgs.asus.com/gain/CF86CDD5-4070-4B54-979E-2C3AB90ED553",
                    "ASUS ROG Zephyrus G14 official press image",
                    "Gambar resmi ASUS ROG Zephyrus G14",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/c/cc/ROG_xbox_ally.jpg/1280px-ROG_xbox_ally.jpg",
                    "ASUS ROG hardware showcase",
                    "Showcase hardware ASUS ROG",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=nV_2y_GSans",
                "2024 Asus ROG Zephyrus G14 Review",
                "MobileTechReview",
                "en",
                "Best chassis, speakers, and OLED screen in a 14-inch gaming laptop; soldered RAM.",
                "Bodi, speaker, dan layar OLED terbaik di kelas 14 inci; RAM disolder.",
            )],
            benchmarks: vec![bench("geekbench6", "multi_core", 12800.0, "pts", "geekbench")],
        },
        ProductSeed {
            category_slug: "laptops",
            brand_slug: "microsoft",
            brand_name: "Microsoft",
            slug: "microsoft-surface-laptop-7",
            model_code: "ZGP-00001",
            name: "Microsoft Surface Laptop 7 (13.8\")",
            summary: loc(
                "ARM Windows ultraportable built around Snapdragon X Elite delivering quiet operation and all-day battery life.",
                "Ultraportable Windows ARM berbasis Snapdragon X Elite yang senyap dan awet seharian.",
                "Snapdragon X Elite搭載で静音性と長時間駆動を実現したWindows ARMノート。",
                "حاسوب محمول بنظام Windows ARM ومعالج Snapdragon X Elite وعمر بطارية طويل.",
            ),
            release_date: "2024-06-18",
            base_specs: json!({
                "display_size_in": 13.8,
                "panel_type": "ips",
                "refresh_rate_hz": 120,
                "resolution_px": "2304x1536",
                "brightness_nits": 600,
                "cpu_model": "Snapdragon X Plus / Elite",
                "gpu_model": "Qualcomm Adreno",
                "ram_gb": 16,
                "storage_gb": 512,
                "geekbench_multi": 13200,
                "battery_wh": 54.0,
                "battery_life_hours": 18.0,
                "charging_w": 65,
                "thunderbolt_or_usb4": true,
                "wifi_standard": "wifi_7",
                "webcam_p": 1080,
                "weight_kg": 1.34,
                "thickness_mm": 17.5,
                "os": "windows"
            }),
            spec_provenance: json!({
                "display_size_in": "official",
                "geekbench_multi": "benchmark",
                "battery_life_hours": "lab_tested"
            }),
            variants: vec![
                var(
                    "xplus-16-512gb",
                    "16GB / 512GB — X Plus",
                    "ZGP-00001",
                    true,
                    119_900,
                    json!({ "storage_gb": 512, "geekbench_multi": 13200 }),
                ),
                var(
                    "xelite-16-1tb",
                    "16GB / 1TB — X Elite",
                    "ZGM-00001",
                    false,
                    149_900,
                    json!({ "storage_gb": 1024, "geekbench_multi": 14600 }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/3/3a/Microsoft_Surface_Laptop_7.jpg/1280px-Microsoft_Surface_Laptop_7.jpg",
                    "Microsoft Surface Laptop 7",
                    "Microsoft Surface Laptop 7",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/3/34/Microsoft_Surface_Laptop_on_display.jpg/1280px-Microsoft_Surface_Laptop_on_display.jpg",
                    "Microsoft Surface Laptop display angle",
                    "Sudut layar Microsoft Surface Laptop",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=nfnq__xvmMc",
                "Microsoft Surface Laptop 7 Review - 6 Months Later",
                "6 Months Later",
                "en",
                "Windows finally matches Apple-class standby and battery endurance; check niche x86 app support.",
                "Daya tahan baterai Windows akhirnya menyaingi Apple; cek kompatibilitas aplikasi x86 tertentu.",
            )],
            benchmarks: vec![
                bench("geekbench6", "multi_core", 13200.0, "pts", "geekbench"),
                bench_variant("xelite-16-1tb", "geekbench6", "multi_core", 14600.0, "pts", "geekbench"),
            ],
        },
        ProductSeed {
            category_slug: "laptops",
            brand_slug: "apple",
            brand_name: "Apple",
            slug: "macbook-air-13-m3",
            model_code: "MRXN3",
            name: "MacBook Air 13 (M3)",
            summary: loc(
                "Fanless 11.3 mm aluminum everyday laptop offering silent M3 performance and dual external display support.",
                "Laptop harian aluminium tanpa kipas 11,3 mm dengan chip M3 yang senyap dan dukungan 2 layar eksternal.",
                "ファンレス11.3mm薄型筐体で静音動作するM3搭載スタンダードノート。",
                "حاسوب محمول صامت بلا مروحة بسمك 11.3 ملم ومعالج M3.",
            ),
            release_date: "2024-03-08",
            base_specs: json!({
                "display_size_in": 13.6,
                "panel_type": "ips",
                "refresh_rate_hz": 60,
                "resolution_px": "2560x1664",
                "brightness_nits": 500,
                "cpu_model": "Apple M3 (8-core)",
                "gpu_model": "Apple 10-core GPU",
                "ram_gb": 16,
                "storage_gb": 256,
                "geekbench_multi": 12050,
                "battery_wh": 52.6,
                "battery_life_hours": 15.0,
                "charging_w": 35,
                "thunderbolt_or_usb4": true,
                "wifi_standard": "wifi_6e",
                "webcam_p": 1080,
                "weight_kg": 1.24,
                "thickness_mm": 11.3,
                "os": "macos"
            }),
            spec_provenance: json!({
                "thickness_mm": "official",
                "weight_kg": "official",
                "geekbench_multi": "benchmark",
                "battery_life_hours": "lab_tested"
            }),
            variants: vec![
                var(
                    "16-256gb",
                    "16GB / 256GB — Midnight",
                    "MRXN3-16",
                    true,
                    109_900,
                    json!({ "ram_gb": 16, "storage_gb": 256 }),
                ),
                var(
                    "16-512gb",
                    "16GB / 512GB — Starlight",
                    "MRXR3-16",
                    false,
                    129_900,
                    json!({ "ram_gb": 16, "storage_gb": 512 }),
                ),
            ],
            images: vec![
                img(
                    "https://www.apple.com/v/macbook-air/z/images/meta/macbook_air_mx__ez5y0k5yy7au_og.png",
                    "MacBook Air official press hero",
                    "Foto resmi MacBook Air",
                ),
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/8/87/MacBook_Air_%283rd_generation%2C_space_gray%29.png",
                    "MacBook Air space gray chassis",
                    "Bodi MacBook Air space gray",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=512WFJJejr4",
                "MacBook Air M3 Review - The QUINTESSENTIAL Laptop 2024",
                "ThisIsE",
                "en",
                "Best mainstream silent laptop value once 16GB became the standard tier.",
                "Pilihan laptop harian tanpa kipas terbaik setelah 16GB menjadi varian dasar.",
            )],
            benchmarks: vec![bench("geekbench6", "multi_core", 12050.0, "pts", "geekbench")],
        },
    ]
}

fn cpus() -> Vec<ProductSeed> {
    vec![
        ProductSeed {
            category_slug: "cpus",
            brand_slug: "amd",
            brand_name: "AMD",
            slug: "amd-ryzen-7-9800x3d",
            model_code: "100-100001084WOF",
            name: "AMD Ryzen 7 9800X3D",
            summary: loc(
                "8-core Zen 5 gaming leader using 2nd-gen 3D V-Cache placed beneath the CCD for higher boost clocks.",
                "Juara gaming Zen 5 8-core dengan 3D V-Cache generasi ke-2 di bawah CCD untuk clock lebih tinggi.",
                "第2世代3D V-CacheをCCD下に配置し高クロック化した8コアゲーミング王者CPU。",
                "معالج الألعاب الأول بـ 8 أنوية Zen 5 وذاكرة 3D V-Cache الجيل الثاني.",
            ),
            release_date: "2024-11-07",
            base_specs: json!({
                "socket": "am5",
                "process_nm": 4.0,
                "architecture": "Zen 5",
                "has_igpu": true,
                "cores": 8,
                "threads": 16,
                "boost_clock_ghz": 5.2,
                "l3_cache_mb": 96,
                "cinebench_r23_single": 2140,
                "cinebench_r23_multi": 23200,
                "memory_type": "ddr5",
                "max_memory_speed_mts": 5600,
                "pcie_version": "pcie_5",
                "tdp_w": 120,
                "max_power_w": 162
            }),
            spec_provenance: json!({
                "cores": "official",
                "l3_cache_mb": "official",
                "cinebench_r23_single": "benchmark",
                "cinebench_r23_multi": "benchmark"
            }),
            variants: vec![
                var(
                    "wof-box",
                    "Boxed Processor (No Cooler)",
                    "100-100001084WOF",
                    true,
                    47_900,
                    json!({}),
                ),
                var("tray-oem", "Tray / OEM", "100-000001084", false, 45_900, json!({})),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/e/e2/Video_zum_AMD_Ryzen_7_9800X3D_%28ZMASLO%29_01.png/1280px-Video_zum_AMD_Ryzen_7_9800X3D_%28ZMASLO%29_01.png",
                    "AMD Ryzen 7 9800X3D processor view",
                    "Prosesor AMD Ryzen 7 9800X3D",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/2/22/Video_zum_AMD_Ryzen_7_9800X3D_%28ZMASLO%29_02.png/1280px-Video_zum_AMD_Ryzen_7_9800X3D_%28ZMASLO%29_02.png",
                    "AMD Ryzen 7 9800X3D close-up",
                    "Detail AMD Ryzen 7 9800X3D",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=y-ZfIxa6dhY",
                "One CPU To Rule Them All - Ryzen 7 9800X3D Review",
                "Linus Tech Tips",
                "en",
                "Fastest gaming CPU tested with dramatically cooler thermals than the 7800X3D.",
                "CPU gaming tercepat dengan suhu jauh lebih dingin dibanding 7800X3D.",
            )],
            benchmarks: vec![
                bench("cinebench_r23", "single_core", 2140.0, "pts", "notebookcheck"),
                bench("cinebench_r23", "multi_core", 23200.0, "pts", "notebookcheck"),
            ],
        },
        ProductSeed {
            category_slug: "cpus",
            brand_slug: "amd",
            brand_name: "AMD",
            slug: "amd-ryzen-9-9950x",
            model_code: "100-100001277WOF",
            name: "AMD Ryzen 9 9950X",
            summary: loc(
                "16-core / 32-thread AM5 flagship delivering peak multi-threaded throughput for compilation and 3D rendering.",
                "Flagship AM5 16-core / 32-thread untuk kompilasi dan rendering 3D maksimal.",
                "コンパイルと3Dレンダリングで最高峰の性能を発揮する16コアAM5フラッグシップ。",
                "معالج رائد 16 نواة و32 خيطاً لمنصة AM5 للتصيير والمهام الثقيلة.",
            ),
            release_date: "2024-08-15",
            base_specs: json!({
                "socket": "am5",
                "process_nm": 4.0,
                "architecture": "Zen 5",
                "has_igpu": true,
                "cores": 16,
                "threads": 32,
                "boost_clock_ghz": 5.7,
                "l3_cache_mb": 64,
                "cinebench_r23_single": 2270,
                "cinebench_r23_multi": 42500,
                "memory_type": "ddr5",
                "max_memory_speed_mts": 5600,
                "pcie_version": "pcie_5",
                "tdp_w": 170,
                "max_power_w": 230
            }),
            spec_provenance: json!({
                "cores": "official",
                "boost_clock_ghz": "official",
                "cinebench_r23_single": "benchmark",
                "cinebench_r23_multi": "benchmark"
            }),
            variants: vec![
                var(
                    "wof-box",
                    "Boxed Processor (No Cooler)",
                    "100-100001277WOF",
                    true,
                    64_900,
                    json!({}),
                ),
                var("tray-oem", "Tray / OEM", "100-000001277", false, 61_900, json!({})),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/9/90/Video_zur_AMD_Zen_5-Mikroarchitektur_%28%E6%9E%81%E5%AE%A2%E6%B9%BEGeekerwan%29_01.png/1280px-Video_zur_AMD_Zen_5-Mikroarchitektur_%28%E6%9E%81%E5%AE%A2%E6%B9%BEGeekerwan%29_01.png",
                    "AMD Zen 5 Ryzen 9000 architecture",
                    "Arsitektur AMD Zen 5 Ryzen 9000",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/a/a3/AMD_Ryzen_9_7900X.jpg/1280px-AMD_Ryzen_9_7900X.jpg",
                    "AMD AM5 Ryzen 9 processor",
                    "Prosesor AMD AM5 Ryzen 9",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=43DFYvOoRhY",
                "AMD Ryzen 9 9950X Review - We've Seen This Before...",
                "Hardware Unboxed",
                "en",
                "Dominant productivity chip on the upgradeable AM5 socket at lower power than 14900K.",
                "CPU produktivitas dominan di soket AM5 dengan daya lebih hemat daripada 14900K.",
            )],
            benchmarks: vec![
                bench("cinebench_r23", "single_core", 2270.0, "pts", "hardware_unboxed"),
                bench("cinebench_r23", "multi_core", 42500.0, "pts", "hardware_unboxed"),
            ],
        },
        ProductSeed {
            category_slug: "cpus",
            brand_slug: "intel",
            brand_name: "Intel",
            slug: "intel-core-ultra-9-285k",
            model_code: "BX80768285K",
            name: "Intel Core Ultra 9 285K",
            summary: loc(
                "24-core Arrow Lake desktop CPU on LGA1851 focused on efficiency and heavy creative workloads.",
                "CPU desktop Arrow Lake 24-core di LGA1851 dengan fokus efisiensi dan workload kreatif.",
                "電力効率とクリエイティブ処理に注力したLGA1851の24コアArrow Lake CPU。",
                "معالج Arrow Lake بـ 24 نواة على مقبس LGA1851 موجه للكفاءة والإنتاجية.",
            ),
            release_date: "2024-10-24",
            base_specs: json!({
                "socket": "lga1851",
                "process_nm": 3.0,
                "architecture": "Arrow Lake-S",
                "has_igpu": true,
                "cores": 24,
                "threads": 24,
                "boost_clock_ghz": 5.7,
                "l3_cache_mb": 36,
                "cinebench_r23_single": 2310,
                "cinebench_r23_multi": 42800,
                "memory_type": "ddr5",
                "max_memory_speed_mts": 6400,
                "pcie_version": "pcie_5",
                "tdp_w": 125,
                "max_power_w": 250
            }),
            spec_provenance: json!({
                "process_nm": "official",
                "max_memory_speed_mts": "official",
                "cinebench_r23_multi": "benchmark"
            }),
            variants: vec![
                var(
                    "box",
                    "Boxed Processor (Unlocked)",
                    "BX80768285K",
                    true,
                    58_900,
                    json!({}),
                ),
                var("tray", "Tray / OEM", "CM8076806419600", false, 56_400, json!({})),
            ],
            images: vec![
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/b/b2/Intel-Core-Ultra-5-Badge-2023.png",
                    "Intel Core Ultra series emblem",
                    "Emblem seri Intel Core Ultra",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/a/a4/Intel_Core_i9-13900K_Labelled_Die_Shot.jpg/1280px-Intel_Core_i9-13900K_Labelled_Die_Shot.jpg",
                    "Intel hybrid desktop processor die",
                    "Die shot prosesor desktop hybrid Intel",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=XXLY8kEdR1c",
                "Get It Together, Intel: Core Ultra 9 285K CPU Review & Benchmarks vs. 7800X3D, 9950X, More",
                "Gamers Nexus",
                "en",
                "Strong multi-core efficiency and DDR5-6400 support, but gaming regresses behind X3D.",
                "Efisiensi multi-core kuat dan mendukung DDR5-6400, namun gaming tertinggal dari X3D.",
            )],
            benchmarks: vec![
                bench("cinebench_r23", "single_core", 2310.0, "pts", "gamers_nexus"),
                bench("cinebench_r23", "multi_core", 42800.0, "pts", "gamers_nexus"),
            ],
        },
        ProductSeed {
            category_slug: "cpus",
            brand_slug: "intel",
            brand_name: "Intel",
            slug: "intel-core-i9-14900k",
            model_code: "BX8071514900K",
            name: "Intel Core i9-14900K",
            summary: loc(
                "6.0 GHz 24-core / 32-thread LGA1700 flagship offering high raw throughput at elevated wattage.",
                "Flagship LGA1700 24-core / 32-thread 6,0 GHz dengan throughput tinggi dan daya puncak besar.",
                "6.0GHz駆動・24コア32スレッドのLGA1700最上位CPU。",
                "معالج LGA1700 رائد بتردد 6.0 جيجاهرتز و24 نواة و32 خيطاً.",
            ),
            release_date: "2023-10-17",
            base_specs: json!({
                "socket": "lga1700",
                "process_nm": 10.0,
                "architecture": "Raptor Lake Refresh",
                "has_igpu": true,
                "cores": 24,
                "threads": 32,
                "boost_clock_ghz": 6.0,
                "l3_cache_mb": 36,
                "cinebench_r23_single": 2290,
                "cinebench_r23_multi": 40500,
                "memory_type": "ddr4_ddr5",
                "max_memory_speed_mts": 5600,
                "pcie_version": "pcie_5",
                "tdp_w": 125,
                "max_power_w": 253
            }),
            spec_provenance: json!({
                "boost_clock_ghz": "official",
                "max_power_w": "official",
                "cinebench_r23_multi": "benchmark"
            }),
            variants: vec![
                var(
                    "14900k",
                    "i9-14900K (With iGPU)",
                    "BX8071514900K",
                    true,
                    48_900,
                    json!({ "has_igpu": true }),
                ),
                var(
                    "14900kf",
                    "i9-14900KF (No iGPU)",
                    "BX8071514900KF",
                    false,
                    45_900,
                    json!({ "has_igpu": false }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/0/01/Intel_Core_i9-14900K_%28INVADERPC%29.png/1280px-Intel_Core_i9-14900K_%28INVADERPC%29.png",
                    "Intel Core i9-14900K processor",
                    "Prosesor Intel Core i9-14900K",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/4/4e/Intel_Core_14_Generation_First_Review_%E2%80%93_i7_Slightly_Upgraded_%28%E6%9E%81%E5%AE%A2%E6%B9%BEGeekerwan%29_02.png/1280px-Intel_Core_14_Generation_First_Review_%E2%80%93_i7_Slightly_Upgraded_%28%E6%9E%81%E5%AE%A2%E6%B9%BEGeekerwan%29_02.png",
                    "Intel 14th Gen desktop silicon",
                    "Silikon Intel Generasi ke-14",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=2MvvCr-thM8",
                "Intel's 300W Core i9-14900K: CPU Review, Benchmarks, Gaming, & Power",
                "Gamers Nexus",
                "en",
                "Blazing raw multi-core output on DDR4/DDR5 boards, demanding serious cooling.",
                "Throughput multi-core sangat kencang, namun membutuhkan pendinginan berat.",
            )],
            benchmarks: vec![
                bench("cinebench_r23", "single_core", 2290.0, "pts", "hardware_unboxed"),
                bench("cinebench_r23", "multi_core", 40500.0, "pts", "hardware_unboxed"),
            ],
        },
        ProductSeed {
            category_slug: "cpus",
            brand_slug: "amd",
            brand_name: "AMD",
            slug: "amd-ryzen-5-9600x",
            model_code: "100-100001405WOF",
            name: "AMD Ryzen 5 9600X",
            summary: loc(
                "65W 6-core Zen 5 entry point into the AM5 ecosystem with low heat and brisk single-thread speed.",
                "CPU Zen 5 6-core 65W yang hemat daya, dingin, dan responsif untuk platform AM5.",
                "65W TDPで扱いやすい6コアZen 5エントリーAM5プロセッサー。",
                "معالج Zen 5 بـ 6 أنوية و65 واط مثالي لبناء حاسوب AM5 اقتصادي وبارد.",
            ),
            release_date: "2024-08-08",
            base_specs: json!({
                "socket": "am5",
                "process_nm": 4.0,
                "architecture": "Zen 5",
                "has_igpu": true,
                "cores": 6,
                "threads": 12,
                "boost_clock_ghz": 5.4,
                "l3_cache_mb": 32,
                "cinebench_r23_single": 2190,
                "cinebench_r23_multi": 17100,
                "memory_type": "ddr5",
                "max_memory_speed_mts": 5600,
                "pcie_version": "pcie_5",
                "tdp_w": 65,
                "max_power_w": 88
            }),
            spec_provenance: json!({
                "tdp_w": "official",
                "cinebench_r23_single": "benchmark",
                "cinebench_r23_multi": "benchmark"
            }),
            variants: vec![
                var(
                    "wof-box",
                    "Boxed Processor (No Cooler)",
                    "100-100001405WOF",
                    true,
                    24_900,
                    json!({}),
                ),
                var("tray-oem", "Tray / OEM", "100-000001405", false, 22_900, json!({})),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/3/31/Video_zur_AMD_Zen_5-Mikroarchitektur_%28%E6%9E%81%E5%AE%A2%E6%B9%BEGeekerwan%29_04.png/1280px-Video_zur_AMD_Zen_5-Mikroarchitektur_%28%E6%9E%81%E5%AE%A2%E6%B9%BEGeekerwan%29_04.png",
                    "AMD Zen 5 core overview",
                    "Tinjauan core AMD Zen 5",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/8/8e/AMD_Ryzen_7_3700X_top_IMGP3165_smial_wp.jpg/1280px-AMD_Ryzen_7_3700X_top_IMGP3165_smial_wp.jpg",
                    "AMD Ryzen desktop heatspreader",
                    "Heatspreader prosesor AMD Ryzen",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=AAzstB2BxAk",
                "AMD Ryzen 5 9600X Review: great performance, low power",
                "KitGuruTech",
                "en",
                "Cool, quiet 88W PPT operation with long-term AM5 upgrade headroom.",
                "Suhu dingin dengan PPT 88W dan jalur upgrade AM5 panjang.",
            )],
            benchmarks: vec![
                bench("cinebench_r23", "single_core", 2190.0, "pts", "hardware_unboxed"),
                bench("cinebench_r23", "multi_core", 17100.0, "pts", "hardware_unboxed"),
            ],
        },
        ProductSeed {
            category_slug: "cpus",
            brand_slug: "intel",
            brand_name: "Intel",
            slug: "intel-core-i5-14600k",
            model_code: "BX8071514600K",
            name: "Intel Core i5-14600K",
            summary: loc(
                "14-core hybrid mid-range CPU combining DDR4/DDR5 flexibility with strong gaming and creator value.",
                "CPU kelas menengah 14-core hybrid dengan fleksibilitas DDR4/DDR5 untuk gaming dan kreator.",
                "DDR4/DDR5両対応でゲームと制作をバランスよくこなす14コア中堅CPU。",
                "معالج فئة متوسطة بـ 14 نواة هجينة ومرونة دعم DDR4 وDDR5.",
            ),
            release_date: "2023-10-17",
            base_specs: json!({
                "socket": "lga1700",
                "process_nm": 10.0,
                "architecture": "Raptor Lake Refresh",
                "has_igpu": true,
                "cores": 14,
                "threads": 20,
                "boost_clock_ghz": 5.3,
                "l3_cache_mb": 24,
                "cinebench_r23_single": 2060,
                "cinebench_r23_multi": 24500,
                "memory_type": "ddr4_ddr5",
                "max_memory_speed_mts": 5600,
                "pcie_version": "pcie_5",
                "tdp_w": 125,
                "max_power_w": 181
            }),
            spec_provenance: json!({
                "cores": "official",
                "cinebench_r23_multi": "benchmark"
            }),
            variants: vec![
                var(
                    "14600k",
                    "i5-14600K (With iGPU)",
                    "BX8071514600K",
                    true,
                    24_900,
                    json!({ "has_igpu": true }),
                ),
                var(
                    "14600kf",
                    "i5-14600KF (No iGPU)",
                    "BX8071514600KF",
                    false,
                    22_900,
                    json!({ "has_igpu": false }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/3/3e/Intel_Core_14_Generation_First_Review_%E2%80%93_i7_Slightly_Upgraded_%28%E6%9E%81%E5%AE%A2%E6%B9%BEGeekerwan%29_03.png/1280px-Intel_Core_14_Generation_First_Review_%E2%80%93_i7_Slightly_Upgraded_%28%E6%9E%81%E5%AE%A2%E6%B9%BEGeekerwan%29_03.png",
                    "Intel 14th Gen desktop CPU closeup",
                    "Detail CPU desktop Intel Generasi ke-14",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/0/0c/Intel_Core_i7_13700K.jpg/1280px-Intel_Core_i7_13700K.jpg",
                    "Intel LGA1700 desktop processor",
                    "Prosesor desktop Intel LGA1700",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=4XscfA1dT60",
                "The Last Hope for Intel 14th \"Gen\" - Core i5-14600K Review, Benchmarks, & Discussion",
                "Gamers Nexus",
                "en",
                "Strong multi-thread value for budget DDR4 rebuilds despite higher power draw.",
                "Nilai multi-thread tinggi untuk upgrade DDR4 meski konsumsi daya lebih besar.",
            )],
            benchmarks: vec![
                bench("cinebench_r23", "single_core", 2060.0, "pts", "gamers_nexus"),
                bench("cinebench_r23", "multi_core", 24500.0, "pts", "gamers_nexus"),
            ],
        },
    ]
}

fn gpus() -> Vec<ProductSeed> {
    vec![
        ProductSeed {
            category_slug: "gpus",
            brand_slug: "nvidia",
            brand_name: "NVIDIA",
            slug: "nvidia-rtx-5090",
            model_code: "RTX5090-FE",
            name: "NVIDIA GeForce RTX 5090",
            summary: loc(
                "Blackwell flagship featuring 32 GB GDDR7 across a 512-bit bus and massive 4K/AI throughput.",
                "Flagship Blackwell dengan 32 GB GDDR7 di bus 512-bit untuk gaming 4K dan AI ekstrem.",
                "32GB GDDR7・512bitバスを搭載する4K/AI向けBlackwellフラッグシップGPU。",
                "بطاقة Blackwell الرائدة بذاكرة 32 جيجابايت GDDR7 وناقل 512 بت.",
            ),
            release_date: "2025-01-30",
            base_specs: json!({
                "architecture": "Blackwell",
                "cuda_or_stream_cores": 21760,
                "boost_clock_mhz": 2407,
                "timespy_score": 48500,
                "ray_tracing_tier": "flagship",
                "vram_gb": 32,
                "memory_type": "gddr7",
                "memory_bus_bit": 512,
                "memory_bandwidth_gbs": 1792,
                "pcie_interface": "pcie_5_x16",
                "hdmi_2_1_ports": 1,
                "displayport_version": "dp_2_1b",
                "tgp_w": 575,
                "recommended_psu_w": 1000,
                "slot_width": 2.0
            }),
            spec_provenance: json!({
                "vram_gb": "official",
                "tgp_w": "official",
                "memory_bandwidth_gbs": "official",
                "timespy_score": "benchmark"
            }),
            variants: vec![
                var(
                    "founders-edition",
                    "Founders Edition (32GB)",
                    "900-1G144-2530-000",
                    true,
                    199_900,
                    json!({ "slot_width": 2.0 }),
                ),
                var(
                    "oc-triple-fan",
                    "AIB Triple-Fan OC (32GB)",
                    "RTX5090-OC32",
                    false,
                    239_900,
                    json!({ "boost_clock_mhz": 2580, "slot_width": 3.5 }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/9/9a/Palit_GeForce_RTX_5090_Gamerock_20250530_HOF3963_RAW-Export.png/1280px-Palit_GeForce_RTX_5090_Gamerock_20250530_HOF3963_RAW-Export.png",
                    "GeForce RTX 5090 graphics card",
                    "Kartu grafis GeForce RTX 5090",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/c/c1/Nvidia_RTX_5080_5090_FE_PCB.png/1280px-Nvidia_RTX_5080_5090_FE_PCB.png",
                    "NVIDIA RTX 5090/5080 Founders Edition PCB",
                    "PCB NVIDIA RTX 5090/5080 Founders Edition",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=VWSlOC_jiLQ",
                "NVIDIA GeForce RTX 5090 Founders Edition Review & Benchmarks: Gaming, Thermals, & Power",
                "Gamers Nexus",
                "en",
                "Unrivaled 4K raster, RT, and 32GB AI headroom; requires a 1000W PSU.",
                "Performa 4K, ray tracing, dan VRAM 32GB tanpa tandingan; wajib PSU 1000W.",
            )],
            benchmarks: vec![bench("3dmark", "timespy_graphics", 48500.0, "pts", "gamers_nexus")],
        },
        ProductSeed {
            category_slug: "gpus",
            brand_slug: "nvidia",
            brand_name: "NVIDIA",
            slug: "nvidia-rtx-5080",
            model_code: "RTX5080-FE",
            name: "NVIDIA GeForce RTX 5080",
            summary: loc(
                "High-end 16 GB GDDR7 GPU designed for 4K ray-traced gaming inside a compact 2-slot FE cooler.",
                "GPU high-end 16 GB GDDR7 untuk gaming 4K ray tracing dalam desain ringkas 2-slot.",
                "2スロット設計に収まる16GB GDDR7搭載の4KゲーミングGPU。",
                "بطاقة عالية الأداء بذاكرة 16 جيجابايت GDDR7 لدقة 4K.",
            ),
            release_date: "2025-01-30",
            base_specs: json!({
                "architecture": "Blackwell",
                "cuda_or_stream_cores": 10752,
                "boost_clock_mhz": 2617,
                "timespy_score": 32900,
                "ray_tracing_tier": "flagship",
                "vram_gb": 16,
                "memory_type": "gddr7",
                "memory_bus_bit": 256,
                "memory_bandwidth_gbs": 960,
                "pcie_interface": "pcie_5_x16",
                "hdmi_2_1_ports": 1,
                "displayport_version": "dp_2_1b",
                "tgp_w": 360,
                "recommended_psu_w": 850,
                "slot_width": 2.0
            }),
            spec_provenance: json!({
                "vram_gb": "official",
                "tgp_w": "official",
                "timespy_score": "benchmark"
            }),
            variants: vec![
                var(
                    "founders-edition",
                    "Founders Edition (16GB)",
                    "900-1G144-2545-000",
                    true,
                    99_900,
                    json!({ "slot_width": 2.0 }),
                ),
                var(
                    "oc-triple-fan",
                    "AIB Triple-Fan OC (16GB)",
                    "RTX5080-OC16",
                    false,
                    119_900,
                    json!({ "boost_clock_mhz": 2730, "slot_width": 3.0 }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/c/c1/Nvidia_RTX_5080_5090_FE_PCB.png/1280px-Nvidia_RTX_5080_5090_FE_PCB.png",
                    "NVIDIA RTX 5080/5090 FE hardware layout",
                    "Tata letak PCB NVIDIA RTX 5080/5090 FE",
                ),
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/1/1c/Nvidia_12VHPWR_adapter.jpg",
                    "NVIDIA 12VHPWR power connector",
                    "Konektor daya NVIDIA 12VHPWR",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=nShh_j4s2YE",
                "NVIDIA GeForce RTX 5080 Founders Edition Review & Benchmarks vs 5090, 7900 XTX, 4080, & More",
                "Gamers Nexus",
                "en",
                "Strong efficiency and DP 2.1b output; 16GB limits extreme 4K mods.",
                "Efisiensi solid dan port DP 2.1b; VRAM 16GB membatasi mod 4K ekstrem.",
            )],
            benchmarks: vec![bench("3dmark", "timespy_graphics", 32900.0, "pts", "hardware_unboxed")],
        },
        ProductSeed {
            category_slug: "gpus",
            brand_slug: "nvidia",
            brand_name: "NVIDIA",
            slug: "nvidia-rtx-4070-ti-super",
            model_code: "RTX4070TIS-16G",
            name: "NVIDIA GeForce RTX 4070 Ti Super",
            summary: loc(
                "Upper mid-range Ada Lovelace GPU pairing 16 GB GDDR6X with a 285W efficiency envelope.",
                "GPU Ada Lovelace menengah-atas dengan 16 GB GDDR6X dan efisiensi daya 285W.",
                "16GB GDDR6Xと285W電力枠で人気のAda Lovelace上位ミドルGPU。",
                "بطاقة فئة عليا متوسطة بذاكرة 16 جيجابايت GDDR6X واستهلاك 285 واط.",
            ),
            release_date: "2024-01-24",
            base_specs: json!({
                "architecture": "Ada Lovelace",
                "cuda_or_stream_cores": 8448,
                "boost_clock_mhz": 2610,
                "timespy_score": 24400,
                "ray_tracing_tier": "high",
                "vram_gb": 16,
                "memory_type": "gddr6x",
                "memory_bus_bit": 256,
                "memory_bandwidth_gbs": 672,
                "pcie_interface": "pcie_4_x16",
                "hdmi_2_1_ports": 1,
                "displayport_version": "dp_1_4a",
                "tgp_w": 285,
                "recommended_psu_w": 700,
                "slot_width": 2.5
            }),
            spec_provenance: json!({
                "vram_gb": "official",
                "tgp_w": "official",
                "timespy_score": "benchmark"
            }),
            variants: vec![
                var(
                    "ref-16gb",
                    "Dual-Fan SFF (16GB)",
                    "RTX4070TIS-SFF",
                    true,
                    79_900,
                    json!({ "slot_width": 2.5 }),
                ),
                var(
                    "oc-16gb",
                    "Triple-Fan OC (16GB)",
                    "RTX4070TIS-OC",
                    false,
                    84_900,
                    json!({ "boost_clock_mhz": 2670, "slot_width": 3.0 }),
                ),
            ],
            images: vec![
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/7/76/Asus_Strix_RTX_4090.jpg",
                    "NVIDIA Ada Lovelace triple-fan cooler",
                    "Pendingin triple-fan NVIDIA Ada Lovelace",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/6/64/Asus_Strix_RTX_4090_operational.jpg/1280px-Asus_Strix_RTX_4090_operational.jpg",
                    "NVIDIA Ada Lovelace GPU installed",
                    "GPU NVIDIA Ada Lovelace terpasang",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=QruyaA0ZrLk",
                "NVIDIA GeForce RTX 4070 Ti Super GPU Review & Benchmarks: Power Efficiency & Gaming",
                "Gamers Nexus",
                "en",
                "Sweet-spot 16GB buffer for 1440p high-refresh and local creative work.",
                "Kapasitas VRAM 16GB ideal untuk gaming 1440p refresh tinggi dan kreator.",
            )],
            benchmarks: vec![bench("3dmark", "timespy_graphics", 24400.0, "pts", "hardware_unboxed")],
        },
        ProductSeed {
            category_slug: "gpus",
            brand_slug: "amd",
            brand_name: "AMD",
            slug: "amd-radeon-rx-9070-xt",
            model_code: "RX9070XT-16G",
            name: "AMD Radeon RX 9070 XT",
            summary: loc(
                "RDNA 4 contender delivering sharp 1440p/4K value, 16 GB VRAM, and vastly improved ray tracing.",
                "GPU RDNA 4 bernilai tinggi untuk 1440p/4K dengan 16 GB VRAM dan ray tracing jauh lebih baik.",
                "16GB VRAMと大幅強化されたRT性能を持つ高コスパRDNA 4 GPU。",
                "بطاقة RDNA 4 بقيمة قوية لدقة 1440p و4K مع 16 جيجابايت VRAM.",
            ),
            release_date: "2025-03-06",
            base_specs: json!({
                "architecture": "RDNA 4",
                "cuda_or_stream_cores": 4096,
                "boost_clock_mhz": 2970,
                "timespy_score": 29800,
                "ray_tracing_tier": "high",
                "vram_gb": 16,
                "memory_type": "gddr6",
                "memory_bus_bit": 256,
                "memory_bandwidth_gbs": 640,
                "pcie_interface": "pcie_5_x16",
                "hdmi_2_1_ports": 2,
                "displayport_version": "dp_2_1",
                "tgp_w": 304,
                "recommended_psu_w": 750,
                "slot_width": 2.5
            }),
            spec_provenance: json!({
                "vram_gb": "official",
                "tgp_w": "official",
                "timespy_score": "benchmark"
            }),
            variants: vec![
                var(
                    "ref-16gb",
                    "Standard Clock (16GB)",
                    "RX9070XT-STD",
                    true,
                    59_900,
                    json!({}),
                ),
                var(
                    "oc-16gb",
                    "Factory OC (16GB)",
                    "RX9070XT-OC",
                    false,
                    67_900,
                    json!({ "boost_clock_mhz": 3100, "tgp_w": 330 }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/1/11/AMD_Radeon_RX9060XT.png/1280px-AMD_Radeon_RX9060XT.png",
                    "AMD RDNA 4 Radeon RX 9000 series card",
                    "Kartu AMD RDNA 4 Radeon RX seri 9000",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/5/50/7900XT_4.jpg/1280px-7900XT_4.jpg",
                    "AMD Radeon reference cooler design",
                    "Desain pendingin referensi AMD Radeon",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=VQB0i0v2mkg",
                "AMD Radeon RX 9070 XT Review, Have They Finally Done It?",
                "Hardware Unboxed",
                "en",
                "Standout price-to-performance champion with dual HDMI 2.1 outputs and strong 1% lows.",
                "Juara performa per harga dengan dua port HDMI 2.1 dan frame time stabil.",
            )],
            benchmarks: vec![bench("3dmark", "timespy_graphics", 29800.0, "pts", "hardware_unboxed")],
        },
        ProductSeed {
            category_slug: "gpus",
            brand_slug: "amd",
            brand_name: "AMD",
            slug: "amd-radeon-rx-7900-xtx",
            model_code: "RX7900XTX-24G",
            name: "AMD Radeon RX 7900 XTX",
            summary: loc(
                "24 GB RDNA 3 powerhouse offering wide 384-bit bandwidth and high pure-raster longevity.",
                "Kartu grafis RDNA 3 24 GB dengan bus lebar 384-bit untuk rasterisasi jangka panjang.",
                "24GB VRAMと384bitバス幅で高いラスタライズ性能を持つRDNA 3最上位機。",
                "بطاقة RDNA 3 بذاكرة 24 جيجابايت وناقل عريض 384 بت.",
            ),
            release_date: "2022-12-13",
            base_specs: json!({
                "architecture": "RDNA 3",
                "cuda_or_stream_cores": 6144,
                "boost_clock_mhz": 2500,
                "timespy_score": 28600,
                "ray_tracing_tier": "mid",
                "vram_gb": 24,
                "memory_type": "gddr6",
                "memory_bus_bit": 384,
                "memory_bandwidth_gbs": 960,
                "pcie_interface": "pcie_4_x16",
                "hdmi_2_1_ports": 1,
                "displayport_version": "dp_2_1",
                "tgp_w": 355,
                "recommended_psu_w": 800,
                "slot_width": 2.5
            }),
            spec_provenance: json!({
                "vram_gb": "official",
                "memory_bandwidth_gbs": "official",
                "timespy_score": "benchmark"
            }),
            variants: vec![
                var(
                    "mba-24gb",
                    "Reference MBA (24GB)",
                    "100-300000053",
                    true,
                    89_900,
                    json!({}),
                ),
                var(
                    "oc-24gb",
                    "Custom Triple-Fan OC (24GB)",
                    "RX7900XTX-OC",
                    false,
                    95_900,
                    json!({ "boost_clock_mhz": 2615, "slot_width": 3.5 }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/a/a8/Sapphire_AMD_Radeon_RX_7900_XTX.jpg/1280px-Sapphire_AMD_Radeon_RX_7900_XTX.jpg",
                    "AMD Radeon RX 7900 XTX graphics card",
                    "Kartu grafis AMD Radeon RX 7900 XTX",
                ),
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/6/6a/RX7900XT_crop.jpg",
                    "AMD Radeon RX 7900 series shroud",
                    "Shroud AMD Radeon RX seri 7900",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=We71eXwKODw",
                "AMD Radeon RX 7900 XTX Review & GPU Benchmarks: Gaming, Thermals, Power, & Noise",
                "Gamers Nexus",
                "en",
                "Generous 24GB VRAM and 960 GB/s bandwidth keep it relevant for 4K raster.",
                "VRAM 24GB dan bandwidth 960 GB/s membuatnya tetap relevan untuk raster 4K.",
            )],
            benchmarks: vec![bench("3dmark", "timespy_graphics", 28600.0, "pts", "gamers_nexus")],
        },
        ProductSeed {
            category_slug: "gpus",
            brand_slug: "intel",
            brand_name: "Intel",
            slug: "intel-arc-b580",
            model_code: "31P06HB0BA",
            name: "Intel Arc B580 Limited Edition",
            summary: loc(
                "Budget Battlemage GPU disrupting 1080p/1440p builds with 12 GB VRAM and 190W board power.",
                "GPU Battlemage terjangkau dengan 12 GB VRAM dan daya 190W untuk gaming 1080p/1440p.",
                "12GB VRAM・190Wでエントリー市場を席巻するBattlemage GPU。",
                "بطاقة اقتصادية من معمارية Battlemage بذاكرة 12 جيجابايت وطاقة 190 واط.",
            ),
            release_date: "2024-12-13",
            base_specs: json!({
                "architecture": "Battlemage Xe2",
                "cuda_or_stream_cores": 2560,
                "boost_clock_mhz": 2670,
                "timespy_score": 14500,
                "ray_tracing_tier": "entry",
                "vram_gb": 12,
                "memory_type": "gddr6",
                "memory_bus_bit": 192,
                "memory_bandwidth_gbs": 456,
                "pcie_interface": "pcie_4_x8",
                "hdmi_2_1_ports": 1,
                "displayport_version": "dp_2_1",
                "tgp_w": 190,
                "recommended_psu_w": 600,
                "slot_width": 2.0
            }),
            spec_provenance: json!({
                "vram_gb": "official",
                "tgp_w": "official",
                "timespy_score": "benchmark"
            }),
            variants: vec![
                var(
                    "limited-edition",
                    "Limited Edition (12GB)",
                    "31P06HB0BA",
                    true,
                    24_900,
                    json!({}),
                ),
                var(
                    "partner-oc",
                    "Partner OC Dual-Fan (12GB)",
                    "B580-OC12",
                    false,
                    26_900,
                    json!({ "boost_clock_mhz": 2740 }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/9/97/Intel_Arc_Battlemage_B580_Limited_Edition.jpg/1280px-Intel_Arc_Battlemage_B580_Limited_Edition.jpg",
                    "Intel Arc B580 Limited Edition",
                    "Intel Arc B580 Limited Edition",
                ),
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/4/4d/Arc-b580-shroud-alpha-00007-4.webp",
                    "Intel Arc B580 shroud view",
                    "Shroud Intel Arc B580",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=aV_xL88vcAQ",
                "Intel Arc B580 Review, The Best Value GPU! 1080P & 1440p Gaming Benchmarks",
                "Hardware Unboxed",
                "en",
                "Best sub-$300 12GB GPU for modern CPUs supporting Resizable BAR.",
                "GPU 12GB terbaik di bawah $300 untuk sistem modern dengan Resizable BAR.",
            )],
            benchmarks: vec![bench("3dmark", "timespy_graphics", 14500.0, "pts", "hardware_unboxed")],
        },
    ]
}

fn smart_tvs() -> Vec<ProductSeed> {
    vec![
        ProductSeed {
            category_slug: "smart-tvs",
            brand_slug: "lg",
            brand_name: "LG",
            slug: "lg-g4-oled",
            model_code: "OLED65G4PSA",
            name: "LG OLED evo G4",
            summary: loc(
                "Micro Lens Array WOLED flagship with 144Hz VRR, four HDMI 2.1 ports, and Dolby Vision.",
                "TV flagship WOLED Micro Lens Array dengan 144Hz VRR, 4 port HDMI 2.1, dan Dolby Vision.",
                "MLA採用WOLEDパネル・4K/144Hz・HDMI 2.1×4搭載のフラッグシップテレビ。",
                "تلفزيون WOLED رائد بتقنية MLA ومعدل 144 هرتز و4 منافذ HDMI 2.1.",
            ),
            release_date: "2024-04-01",
            base_specs: json!({
                "screen_size_in": 65,
                "panel_type": "mla_woled",
                "resolution": "4k",
                "peak_brightness_nits": 1520,
                "hdr_formats": ["hdr10", "hlg", "dolby_vision"],
                "local_dimming": "pixel_level",
                "refresh_rate_hz": 144,
                "hdmi_2_1_ports": 4,
                "input_lag_ms": 5.3,
                "vrr_support": true,
                "speaker_power_w": 60,
                "dolby_atmos": true,
                "smart_os": "webos",
                "eprel_registration_number": "1889042",
                "energy_class": "F",
                "energy_kwh_year": 103.0,
                "noise_dba": 0.0
            }),
            spec_provenance: json!({
                "peak_brightness_nits": "lab_tested",
                "input_lag_ms": "lab_tested",
                "eprel_registration_number": "official",
                "energy_class": "official",
                "energy_kwh_year": "official"
            }),
            variants: vec![
                var(
                    "55in",
                    "55 inch — Wall Mount",
                    "OLED55G46LS",
                    false,
                    249_900,
                    json!({ "screen_size_in": 55, "energy_kwh_year": 81.0 }),
                ),
                var(
                    "65in",
                    "65 inch — Wall Mount",
                    "OLED65G46LS",
                    true,
                    329_900,
                    json!({ "screen_size_in": 65, "energy_kwh_year": 103.0 }),
                ),
            ],
            images: vec![
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/4/45/CES_2012_-_LG_world%27s_largest_OLED_TV_55%22_%286764014593%29.jpg",
                    "LG OLED TV display panel",
                    "Panel TV OLED LG",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/c/ce/Dynamic_AMOLED.jpg/1280px-Dynamic_AMOLED.jpg",
                    "Self-emissive OLED panel contrast",
                    "Kontras panel OLED self-emissive",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=rUt8e3IL2ZI",
                "LG G4 OLED Review: LG Is Back With A Vengeance",
                "RTINGS Home Theater",
                "en",
                "Reference-grade color accuracy, bright MLA highlights, and 4x full-bandwidth HDMI 2.1.",
                "Akurasi warna referensi, highlight MLA terang, dan 4 port HDMI 2.1 penuh.",
            )],
            benchmarks: vec![],
        },
        ProductSeed {
            category_slug: "smart-tvs",
            brand_slug: "lg",
            brand_name: "LG",
            slug: "lg-c4-oled",
            model_code: "OLED65C4PSA",
            name: "LG OLED evo C4",
            summary: loc(
                "All-round 4K 144Hz OLED favorite balancing Dolby Vision cinema and low-latency PC gaming.",
                "TV OLED 4K 144Hz serba bisa yang menyeimbangkan bioskop Dolby Vision dan gaming latensi rendah.",
                "Dolby Vision映画鑑賞と低遅延PCゲームを両立する定番4K/144Hz OLED。",
                "تلفزيون OLED 4K بتردد 144 هرتز يوازن بين السينما والألعاب.",
            ),
            release_date: "2024-03-18",
            base_specs: json!({
                "screen_size_in": 65,
                "panel_type": "woled",
                "resolution": "4k",
                "peak_brightness_nits": 1060,
                "hdr_formats": ["hdr10", "hlg", "dolby_vision"],
                "local_dimming": "pixel_level",
                "refresh_rate_hz": 144,
                "hdmi_2_1_ports": 4,
                "input_lag_ms": 5.3,
                "vrr_support": true,
                "speaker_power_w": 40,
                "dolby_atmos": true,
                "smart_os": "webos",
                "eprel_registration_number": "1889019",
                "energy_class": "F",
                "energy_kwh_year": 100.0,
                "noise_dba": 0.0
            }),
            spec_provenance: json!({
                "peak_brightness_nits": "lab_tested",
                "input_lag_ms": "lab_tested",
                "energy_class": "official",
                "energy_kwh_year": "official"
            }),
            variants: vec![
                var(
                    "55in",
                    "55 inch",
                    "OLED55C4PSA",
                    false,
                    159_900,
                    json!({ "screen_size_in": 55, "energy_kwh_year": 81.0 }),
                ),
                var(
                    "65in",
                    "65 inch",
                    "OLED65C4PSA",
                    true,
                    219_900,
                    json!({ "screen_size_in": 65, "energy_kwh_year": 100.0 }),
                ),
            ],
            images: vec![
                img(
                    "https://www.lg.com/content/dam/channel/wcms/in/images/tv-images/revised/oled65c46la/OLED65C46LA-450X450.jpg",
                    "LG OLED evo C4 official image",
                    "Gambar resmi LG OLED evo C4",
                ),
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/f/ff/Samsung_AMOLED.jpg",
                    "4K OLED self-lit pixels",
                    "Piksel OLED 4K",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=rG-gtP2370w",
                "LG C4 Oled Review I Raja Baru Buat Gamers PC",
                "Haielektronik ID",
                "id",
                "Sweet-spot mid-range OLED with zero compromise on gaming connectivity.",
                "OLED menengah paling seimbang tanpa kompromi di konektivitas gaming.",
            )],
            benchmarks: vec![],
        },
        ProductSeed {
            category_slug: "smart-tvs",
            brand_slug: "samsung",
            brand_name: "Samsung",
            slug: "samsung-s90d-oled",
            model_code: "QN65S90DAFXZA",
            name: "Samsung S90D QD-OLED",
            summary: loc(
                "Vivid QD-OLED 4K television delivering rich HDR color volume and 144Hz gaming without Dolby Vision.",
                "TV QD-OLED 4K dengan volume warna HDR sangat kaya dan 144Hz gaming.",
                "豊かなHDR色ボリュームと144Hzゲーム性能を備えるQD-OLEDテレビ。",
                "تلفزيون QD-OLED بألوان HDR نابضة ومعدل تحديث 144 هرتز.",
            ),
            release_date: "2024-04-12",
            base_specs: json!({
                "screen_size_in": 65,
                "panel_type": "qd_oled",
                "resolution": "4k",
                "peak_brightness_nits": 1220,
                "hdr_formats": ["hdr10", "hdr10_plus", "hlg"],
                "local_dimming": "pixel_level",
                "refresh_rate_hz": 144,
                "hdmi_2_1_ports": 4,
                "input_lag_ms": 5.3,
                "vrr_support": true,
                "speaker_power_w": 40,
                "dolby_atmos": true,
                "smart_os": "tizen",
                "eprel_registration_number": "1903410",
                "energy_class": "G",
                "energy_kwh_year": 107.0,
                "noise_dba": 0.0
            }),
            spec_provenance: json!({
                "peak_brightness_nits": "lab_tested",
                "energy_class": "official",
                "energy_kwh_year": "official"
            }),
            variants: vec![
                var(
                    "55in",
                    "55 inch — QD-OLED",
                    "QN55S90DA",
                    false,
                    159_900,
                    json!({ "screen_size_in": 55, "energy_kwh_year": 85.0 }),
                ),
                var(
                    "65in",
                    "65 inch — QD-OLED",
                    "QN65S90DA",
                    true,
                    209_900,
                    json!({ "screen_size_in": 65, "energy_kwh_year": 107.0 }),
                ),
            ],
            images: vec![
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/f/ff/Samsung_AMOLED.jpg",
                    "Samsung self-emissive OLED panel",
                    "Panel OLED Samsung",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/c/ce/Dynamic_AMOLED.jpg/1280px-Dynamic_AMOLED.jpg",
                    "QD-OLED color reproduction demo",
                    "Demo warna OLED",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=AZaoJXBxM-I",
                "Samsung S90D OLED Review - A Worthy Upgrade?",
                "RTINGS Home Theater",
                "en",
                "Higher HDR color saturation than WOLED rivals; no Dolby Vision license.",
                "Saturasi warna HDR lebih tinggi dari WOLED; tanpa lisensi Dolby Vision.",
            )],
            benchmarks: vec![],
        },
        ProductSeed {
            category_slug: "smart-tvs",
            brand_slug: "sony",
            brand_name: "Sony",
            slug: "sony-bravia-8-oled",
            model_code: "K-65XR80",
            name: "Sony Bravia 8 OLED",
            summary: loc(
                "Cinephile OLED featuring Sony XR image processing, Acoustic Surface Audio+, and Google TV.",
                "TV OLED pilihan sinefil dengan pemrosesan XR Sony, Acoustic Surface Audio+, dan Google TV.",
                "XR映像エンジンと画面振動スピーカーを備えたシネマ志向OLEDテレビ。",
                "تلفزيون OLED لعشاق السينما بمعالجة Sony XR ونظام Google TV.",
            ),
            release_date: "2024-06-03",
            base_specs: json!({
                "screen_size_in": 65,
                "panel_type": "woled",
                "resolution": "4k",
                "peak_brightness_nits": 820,
                "hdr_formats": ["hdr10", "hlg", "dolby_vision"],
                "local_dimming": "pixel_level",
                "refresh_rate_hz": 120,
                "hdmi_2_1_ports": 2,
                "input_lag_ms": 8.4,
                "vrr_support": true,
                "speaker_power_w": 50,
                "dolby_atmos": true,
                "smart_os": "google_tv",
                "eprel_registration_number": "1951284",
                "energy_class": "F",
                "energy_kwh_year": 95.0,
                "noise_dba": 0.0
            }),
            spec_provenance: json!({
                "peak_brightness_nits": "lab_tested",
                "input_lag_ms": "lab_tested",
                "energy_class": "official"
            }),
            variants: vec![
                var(
                    "55in",
                    "55 inch",
                    "K-55XR80",
                    false,
                    179_900,
                    json!({ "screen_size_in": 55, "energy_kwh_year": 78.0 }),
                ),
                var(
                    "65in",
                    "65 inch",
                    "K-65XR80",
                    true,
                    229_900,
                    json!({ "screen_size_in": 65, "energy_kwh_year": 95.0 }),
                ),
            ],
            images: vec![
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/6/61/Sony_Bravia_S-4100_series_20080612.jpg",
                    "Sony Bravia flat-panel TV",
                    "TV layar datar Sony Bravia",
                ),
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/2/25/Televisore_Sony_da_43_pollici.jpg",
                    "Sony Bravia television display",
                    "Layar televisi Sony Bravia",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=zuVMBLW1ARg",
                "Reviewing the Original Sony BRAVIA 8 - Worth It?",
                "AVForums",
                "en",
                "Class-leading upscaling and organic motion; only 2 HDMI 2.1 inputs at 120Hz.",
                "Upscaling dan motion terbaik di kelasnya; hanya 2 port HDMI 2.1 120Hz.",
            )],
            benchmarks: vec![],
        },
        ProductSeed {
            category_slug: "smart-tvs",
            brand_slug: "hisense",
            brand_name: "Hisense",
            slug: "hisense-u8n",
            model_code: "65U8N",
            name: "Hisense U8N Mini-LED",
            summary: loc(
                "High-brightness 144Hz Mini-LED built for sunlit living rooms at mid-range pricing.",
                "TV Mini-LED 144Hz super terang untuk ruang keluarga bercahaya terang dengan harga menengah.",
                "明るいリビングに強い高輝度144Hz Mini-LED高コスパモデル。",
                "تلفزيون Mini-LED فائق السطوع بتردد 144 هرتز للغرف المضيئة.",
            ),
            release_date: "2024-05-01",
            base_specs: json!({
                "screen_size_in": 65,
                "panel_type": "mini_led",
                "resolution": "4k",
                "peak_brightness_nits": 2800,
                "hdr_formats": ["hdr10", "hdr10_plus", "hlg", "dolby_vision"],
                "local_dimming": "fald_mini_led",
                "refresh_rate_hz": 144,
                "hdmi_2_1_ports": 2,
                "input_lag_ms": 6.4,
                "vrr_support": true,
                "speaker_power_w": 50,
                "dolby_atmos": true,
                "smart_os": "google_tv",
                "eprel_registration_number": "1981120",
                "energy_class": "E",
                "energy_kwh_year": 89.0,
                "noise_dba": 0.0
            }),
            spec_provenance: json!({
                "peak_brightness_nits": "lab_tested",
                "input_lag_ms": "lab_tested",
                "energy_class": "official"
            }),
            variants: vec![
                var(
                    "55in",
                    "55 inch",
                    "55U8N",
                    false,
                    89_900,
                    json!({ "screen_size_in": 55, "energy_kwh_year": 74.0 }),
                ),
                var(
                    "65in",
                    "65 inch",
                    "65U8N",
                    true,
                    119_900,
                    json!({ "screen_size_in": 65, "energy_kwh_year": 89.0 }),
                ),
            ],
            images: vec![
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/f/f1/CES_2012_-_Hisense_%286764177895%29.jpg",
                    "Hisense TV exhibition showcase",
                    "Showcase TV Hisense",
                ),
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/3/3a/CES_2012_-_Hisense_%286937823053%29.jpg",
                    "Hisense display lineup",
                    "Jajaran layar Hisense",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=rx-9Y8Uw7Ik",
                "Hisense U8N Review | Dangerously Close to OLED?",
                "Digital Trends",
                "en",
                "Crushes daytime glare with blazing HDR brightness; narrower viewing angles than OLED.",
                "Mampu melawan silau siang hari dengan HDR sangat terang; sudut pandang lebih sempit.",
            )],
            benchmarks: vec![],
        },
        ProductSeed {
            category_slug: "smart-tvs",
            brand_slug: "tcl",
            brand_name: "TCL",
            slug: "tcl-qm851g",
            model_code: "65QM851G",
            name: "TCL QM851G QD-Mini LED",
            summary: loc(
                "Ultra-bright QD-Mini LED packing dense local dimming zones and 144Hz VRR support.",
                "TV QD-Mini LED super terang dengan ribuan zona dimming dan dukungan 144Hz VRR.",
                "高密度ローカルディミングゾーンと144Hz VRRを備える高輝度QD-Mini LED。",
                "تلفزيون QD-Mini LED فائق السطوع بمناطق تعتيم كثيفة ومعدل 144 هرتز.",
            ),
            release_date: "2024-05-20",
            base_specs: json!({
                "screen_size_in": 65,
                "panel_type": "mini_led",
                "resolution": "4k",
                "peak_brightness_nits": 3400,
                "hdr_formats": ["hdr10", "hdr10_plus", "hlg", "dolby_vision"],
                "local_dimming": "fald_mini_led",
                "refresh_rate_hz": 144,
                "hdmi_2_1_ports": 2,
                "input_lag_ms": 6.8,
                "vrr_support": true,
                "speaker_power_w": 60,
                "dolby_atmos": true,
                "smart_os": "google_tv",
                "eprel_registration_number": "1994503",
                "energy_class": "E",
                "energy_kwh_year": 92.0,
                "noise_dba": 0.0
            }),
            spec_provenance: json!({
                "peak_brightness_nits": "lab_tested",
                "input_lag_ms": "lab_tested",
                "energy_class": "official"
            }),
            variants: vec![
                var(
                    "65in",
                    "65 inch",
                    "65QM851G",
                    true,
                    129_900,
                    json!({ "screen_size_in": 65, "energy_kwh_year": 92.0 }),
                ),
                var(
                    "75in",
                    "75 inch",
                    "75QM851G",
                    false,
                    179_900,
                    json!({ "screen_size_in": 75, "energy_kwh_year": 115.0 }),
                ),
            ],
            images: vec![
                img(
                    "https://upload.wikimedia.org/wikipedia/commons/d/d1/FFalcon_TV.jpg",
                    "TCL / FFalcon smart television",
                    "Smart TV TCL / FFalcon",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/f/fe/Sony_kdl_46x2000_bravia_display_dreambox_dm7000_receiver_by_hdtvtotal_dot_com.jpg/1280px-Sony_kdl_46x2000_bravia_display_dreambox_dm7000_receiver_by_hdtvtotal_dot_com.jpg",
                    "Large-screen 4K living room display",
                    "Layar TV ruang keluarga",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=wMYqnkl-6A4",
                "TCL QM8/QM851G Review - The Brightest TV We've Tested!",
                "RTINGS Home Theater",
                "en",
                "Blinding HDR highlights for bright rooms and deep black levels for LCD.",
                "Kecerahan HDR luar biasa untuk ruang terang dan warna hitam dalam untuk LCD.",
            )],
            benchmarks: vec![],
        },
    ]
}

fn refrigerators() -> Vec<ProductSeed> {
    vec![
        ProductSeed {
            category_slug: "refrigerators",
            brand_slug: "bosch",
            brand_name: "Bosch",
            slug: "bosch-serie-8-kgn86aidp",
            model_code: "KGN86AIDP",
            name: "Bosch Serie 8 KGN86AIDP",
            summary: loc(
                "XL 631 L combi refrigerator with VitaFresh drawers, NoFrost cooling, and dual-loop temperature stability.",
                "Kulkas combi XL 631 L dengan laci VitaFresh, NoFrost, dan stabilitas suhu presisi.",
                "631L大容量にVitaFreshとNoFrostを備えたBosch最上位コンビ冷蔵庫。",
                "ثلاجة بسعة 631 لتر وأدراج VitaFresh وتبريد NoFrost مستقر.",
            ),
            release_date: "2024-02-10",
            base_specs: json!({
                "form_factor": "bottom_freezer",
                "net_capacity_l": 631,
                "fridge_capacity_l": 479,
                "freezer_capacity_l": 152,
                "width_cm": 86.0,
                "eprel_registration_number": "1489320",
                "energy_class": "D",
                "energy_kwh_year": 246.0,
                "noise_dba": 39.0,
                "inverter_compressor": true,
                "no_frost": true,
                "climate_class": "sn_t",
                "multi_air_flow": true,
                "ice_water_dispenser": false,
                "smart_connectivity": true,
                "door_alarm": true,
                "finish": "brushed_steel"
            }),
            spec_provenance: json!({
                "eprel_registration_number": "official",
                "energy_class": "official",
                "energy_kwh_year": "official",
                "noise_dba": "official",
                "net_capacity_l": "official"
            }),
            variants: vec![
                var(
                    "steel-86cm",
                    "Brushed Steel — 86cm",
                    "KGN86AIDP",
                    true,
                    169_900,
                    json!({ "finish": "brushed_steel" }),
                ),
                var(
                    "black-86cm",
                    "Black Inox — 86cm",
                    "KGN86AIDP-BLK",
                    false,
                    179_900,
                    json!({ "finish": "black_inox" }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/0/03/Large_Household_Appliances_in_a_Home_Improvement_Store_in_California%2C_in_2024_%2803%29.jpg/1280px-Large_Household_Appliances_in_a_Home_Improvement_Store_in_California%2C_in_2024_%2803%29.jpg",
                    "Freestanding stainless steel refrigerator",
                    "Kulkas freestanding stainless steel",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/f/f7/Refridgirator.jpg/1280px-Refridgirator.jpg",
                    "Modern combi refrigerator exterior",
                    "Eksterior kulkas combi modern",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=Fc0bdgEvo94",
                "Lodówka Bosch KGN86AIDP - pojemność XXL I Pani AGD",
                "Pani AGD",
                "pl",
                "Reliable dual-loop temperature stability and generous 479 L fresh food space.",
                "Stabilitas suhu sangat baik dan ruang chiller luas 479 L.",
            )],
            benchmarks: vec![],
        },
        ProductSeed {
            category_slug: "refrigerators",
            brand_slug: "lg",
            brand_name: "LG",
            slug: "lg-instaview-gsxv90mcad",
            model_code: "GSXV90MCAD",
            name: "LG InstaView Door-in-Door",
            summary: loc(
                "635 L side-by-side fridge featuring knock-twice InstaView glass, ThinQ Wi-Fi, and UVnano water dispenser.",
                "Kulkas side-by-side 635 L dengan kaca InstaView, Wi-Fi ThinQ, dan dispenser air UVnano.",
                "635LサイドバイサイドにInstaViewガラスとUVnano給水を備えたLG人気モデル。",
                "ثلاجة 635 لتر بزجاج InstaView وموزع مياه UVnano وربط ThinQ.",
            ),
            release_date: "2024-03-05",
            base_specs: json!({
                "form_factor": "side_by_side",
                "net_capacity_l": 635,
                "fridge_capacity_l": 416,
                "freezer_capacity_l": 219,
                "width_cm": 91.3,
                "eprel_registration_number": "1598412",
                "energy_class": "E",
                "energy_kwh_year": 348.0,
                "noise_dba": 36.0,
                "inverter_compressor": true,
                "no_frost": true,
                "climate_class": "sn_t",
                "multi_air_flow": true,
                "ice_water_dispenser": true,
                "smart_connectivity": true,
                "door_alarm": true,
                "finish": "matte_black"
            }),
            spec_provenance: json!({
                "eprel_registration_number": "official",
                "energy_class": "official",
                "energy_kwh_year": "official",
                "noise_dba": "official"
            }),
            variants: vec![
                var(
                    "matte-black",
                    "Matte Black Steel — 635L",
                    "GSXV90MCAD",
                    true,
                    189_900,
                    json!({ "finish": "matte_black" }),
                ),
                var(
                    "silver",
                    "Noble Steel — 635L",
                    "GSXV90MCDE",
                    false,
                    184_900,
                    json!({ "finish": "brushed_steel" }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/b/bf/Large_Household_Appliances_in_a_Home_Improvement_Store_in_California%2C_in_2024_%2819%29.jpg/1280px-Large_Household_Appliances_in_a_Home_Improvement_Store_in_California%2C_in_2024_%2819%29.jpg",
                    "Side-by-side smart refrigerator display",
                    "Display kulkas side-by-side",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/3/33/Fridge_with_Water_Jar.jpg/1280px-Fridge_with_Water_Jar.jpg",
                    "Refrigerator dispenser and interior view",
                    "Tampilan dispenser dan interior kulkas",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=4ApZec2X-FY",
                "LG GSXV90MCDE Side-by-Side – Test & Review | elektrotrends.app",
                "Elektrotrends",
                "de",
                "Quiet 36 dBA operation and spacious freezer; slightly higher annual kWh draw.",
                "Operasi senyap 36 dBA dan freezer lega; konsumsi kWh tahunan sedikit lebih tinggi.",
            )],
            benchmarks: vec![],
        },
        ProductSeed {
            category_slug: "refrigerators",
            brand_slug: "samsung",
            brand_name: "Samsung",
            slug: "samsung-bespoke-rf65dg9h0esr",
            model_code: "RF65DG9H0ESR",
            name: "Samsung Bespoke AI French Door",
            summary: loc(
                "640 L multi-door Bespoke fridge with customizable panels, Beverage Center, and SmartThings Energy.",
                "Kulkas multi-door Bespoke 640 L dengan panel custom, Beverage Center, dan SmartThings Energy.",
                "パネル変更対応・Beverage Center搭載の640Lフレンチドア冷蔵庫。",
                "ثلاجة Bespoke بأربعة أبواب وسعة 640 لتر ومركز مشروبات وتحكم ذكي.",
            ),
            release_date: "2024-04-22",
            base_specs: json!({
                "form_factor": "french_door",
                "net_capacity_l": 640,
                "fridge_capacity_l": 390,
                "freezer_capacity_l": 250,
                "width_cm": 91.2,
                "eprel_registration_number": "1820411",
                "energy_class": "E",
                "energy_kwh_year": 362.0,
                "noise_dba": 37.0,
                "inverter_compressor": true,
                "no_frost": true,
                "climate_class": "sn_t",
                "multi_air_flow": true,
                "ice_water_dispenser": true,
                "smart_connectivity": true,
                "door_alarm": true,
                "finish": "glass_panel"
            }),
            spec_provenance: json!({
                "eprel_registration_number": "official",
                "energy_class": "official",
                "energy_kwh_year": "official",
                "noise_dba": "official"
            }),
            variants: vec![
                var(
                    "clean-gray",
                    "Clean Gray Glass — 640L",
                    "RF65DG9H0ESR",
                    true,
                    219_900,
                    json!({ "finish": "glass_panel" }),
                ),
                var(
                    "brushed-inox",
                    "Brushed Steel — 640L",
                    "RF65DG9H0EWW",
                    false,
                    214_900,
                    json!({ "finish": "brushed_steel" }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/a/ab/A_Samsung_Refrigerator.jpg/1280px-A_Samsung_Refrigerator.jpg",
                    "Samsung stainless refrigerator",
                    "Kulkas stainless Samsung",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/4/4c/Custom_Door_Fridge_1.jpg/1280px-Custom_Door_Fridge_1.jpg",
                    "Samsung Bespoke customizable panel fridge",
                    "Kulkas panel custom Samsung Bespoke",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=vNITv95bjI0",
                "The Shocking Truth About Samsung Bespoke Fridge After 1 Year of Use",
                "Joe's Phenomenal",
                "en",
                "Excellent interior flexibility and auto-fill pitcher; complex electronics warrant extended care.",
                "Fleksibilitas interior dan auto-fill pitcher sangat praktis.",
            )],
            benchmarks: vec![],
        },
        ProductSeed {
            category_slug: "refrigerators",
            brand_slug: "miele",
            brand_name: "Miele",
            slug: "miele-kfn-4795-dd",
            model_code: "KFN4795DD",
            name: "Miele KFN 4795 DD",
            summary: loc(
                "Whisper-quiet 33 dBA European combi refrigerator built with DynaCool and PerfectFresh Pro.",
                "Kulkas combi Eropa sangat senyap 33 dBA dengan DynaCool dan PerfectFresh Pro.",
                "33dBAの圧倒的静音性とPerfectFresh Proを備える欧州プレミアム冷蔵庫。",
                "ثلاجة أوروبية فائقة الهدوء بمستوى 33 ديسيبل وتقنية PerfectFresh Pro.",
            ),
            release_date: "2024-01-15",
            base_specs: json!({
                "form_factor": "bottom_freezer",
                "net_capacity_l": 371,
                "fridge_capacity_l": 268,
                "freezer_capacity_l": 103,
                "width_cm": 59.7,
                "eprel_registration_number": "1390455",
                "energy_class": "B",
                "energy_kwh_year": 134.0,
                "noise_dba": 33.0,
                "inverter_compressor": true,
                "no_frost": true,
                "climate_class": "sn_t",
                "multi_air_flow": true,
                "ice_water_dispenser": false,
                "smart_connectivity": true,
                "door_alarm": true,
                "finish": "brushed_steel"
            }),
            spec_provenance: json!({
                "eprel_registration_number": "official",
                "energy_class": "official",
                "energy_kwh_year": "official",
                "noise_dba": "official"
            }),
            variants: vec![
                var(
                    "steel-60cm",
                    "CleanSteel — 371L",
                    "KFN4795DD-CS",
                    true,
                    189_900,
                    json!({ "finish": "brushed_steel" }),
                ),
                var(
                    "white-60cm",
                    "Pure White — 371L",
                    "KFN4795DD-WH",
                    false,
                    179_900,
                    json!({ "finish": "glass_panel" }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/1/10/Mein_liebster_Kuehli.jpg/1280px-Mein_liebster_Kuehli.jpg",
                    "Miele freestanding fridge-freezer",
                    "Kulkas freestanding Miele",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/f/f2/HK_Central_IFC_showflat_The_Henley_II_by_Henderson_Land_April_2022_Px3_T2C32_015.jpg/1280px-HK_Central_IFC_showflat_The_Henley_II_by_Henderson_Land_April_2022_Px3_T2C32_015.jpg",
                    "Built-in luxury kitchen refrigerator",
                    "Kulkas dapur modern Miele",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=VQj7_38SEjQ",
                "▶ Miele Kühlschrank Test 2025 | 3 Beste Miele Kühlschränke",
                "ProduktChampion",
                "de",
                "Outstanding Class B 134 kWh/yr efficiency and near-silent 33 dBA acoustic rating.",
                "Efisiensi Kelas B 134 kWh/thn sangat unggul dan nyaris tanpa suara di 33 dBA.",
            )],
            benchmarks: vec![],
        },
        ProductSeed {
            category_slug: "refrigerators",
            brand_slug: "panasonic",
            brand_name: "Panasonic",
            slug: "panasonic-nr-wy720zmma",
            model_code: "NR-WY720ZMMA",
            name: "Panasonic PRIME+ NR-WY720",
            summary: loc(
                "650 L French-door flagship featuring -3C Prime Fresh soft-freezing, Econavi sensors, and nanoe X.",
                "Kulkas French-door 650 L dengan Prime Fresh -3C, sensor Econavi, dan teknologi nanoe X.",
                "-3℃微凍結パーシャルとEconavi・nanoe Xを備えた650Lフレンチドア冷蔵庫。",
                "ثلاجة 650 لتر بتجميد لطيف -3 مئوية ومستشعرات Econavi وتقنية nanoe X.",
            ),
            release_date: "2024-06-12",
            base_specs: json!({
                "form_factor": "french_door",
                "net_capacity_l": 650,
                "fridge_capacity_l": 412,
                "freezer_capacity_l": 238,
                "width_cm": 89.5,
                "eprel_registration_number": "1711208",
                "energy_class": "C",
                "energy_kwh_year": 198.0,
                "noise_dba": 35.0,
                "inverter_compressor": true,
                "no_frost": true,
                "climate_class": "sn_t",
                "multi_air_flow": true,
                "ice_water_dispenser": true,
                "smart_connectivity": true,
                "door_alarm": true,
                "finish": "glass_panel"
            }),
            spec_provenance: json!({
                "net_capacity_l": "official",
                "energy_class": "official",
                "energy_kwh_year": "official",
                "noise_dba": "official"
            }),
            variants: vec![
                var(
                    "dark-glass",
                    "Mirror Dark Glass — 650L",
                    "NR-WY720ZMMA",
                    true,
                    199_900,
                    json!({ "finish": "glass_panel" }),
                ),
                var(
                    "matte-black",
                    "Matte Black — 650L",
                    "NR-WY720ZMBK",
                    false,
                    194_900,
                    json!({ "finish": "matte_black" }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/3/35/Custom_Door_Fridge_2.jpg/1280px-Custom_Door_Fridge_2.jpg",
                    "Multi-door glass panel refrigerator",
                    "Kulkas multi-door panel kaca",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/a/a9/2_NEVERA.jpg/1280px-2_NEVERA.jpg",
                    "Contemporary kitchen refrigerator",
                    "Kulkas dapur kontemporer",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=3K2xPlpPxOc",
                "PRIME+ edition NR-WY720ZMM",
                "Panasonic Indonesia",
                "id",
                "Low 198 kWh/yr draw for a 650 L multi-door unit with practical -3C meat drawer.",
                "Konsumsi 198 kWh/thn sangat hemat untuk kelas 650 L dengan laci daging -3C.",
            )],
            benchmarks: vec![],
        },
        ProductSeed {
            category_slug: "refrigerators",
            brand_slug: "liebherr",
            brand_name: "Liebherr",
            slug: "liebherr-cbnbsa-5753",
            model_code: "CBNBSA5753",
            name: "Liebherr BioFresh CBNbsa 5753",
            summary: loc(
                "Class A efficiency leader delivering 116 kWh/yr consumption, BioFresh near-0C drawers, and 33 dBA hush.",
                "Pemimpin efisiensi Kelas A dengan konsumsi 116 kWh/thn, laci BioFresh 0C, dan suara 33 dBA.",
                "年間116kWhのClass A省エネとBioFresh 0℃保存・33dBA静音を実現。",
                "رائدة الكفاءة بفئة A واستهلاك 116 كيلوواط/ساعة سنوياً وأدراج BioFresh.",
            ),
            release_date: "2024-03-01",
            base_specs: json!({
                "form_factor": "bottom_freezer",
                "net_capacity_l": 362,
                "fridge_capacity_l": 259,
                "freezer_capacity_l": 103,
                "width_cm": 59.7,
                "eprel_registration_number": "1448901",
                "energy_class": "A",
                "energy_kwh_year": 116.0,
                "noise_dba": 33.0,
                "inverter_compressor": true,
                "no_frost": true,
                "climate_class": "sn_t",
                "multi_air_flow": true,
                "ice_water_dispenser": false,
                "smart_connectivity": true,
                "door_alarm": true,
                "finish": "black_inox"
            }),
            spec_provenance: json!({
                "eprel_registration_number": "official",
                "energy_class": "official",
                "energy_kwh_year": "official",
                "noise_dba": "official"
            }),
            variants: vec![
                var(
                    "black-steel",
                    "BlackSteel — 362L",
                    "CBNBSA5753",
                    true,
                    209_900,
                    json!({ "finish": "black_inox" }),
                ),
                var(
                    "smart-steel",
                    "SmartSteel — 362L",
                    "CBNES5753",
                    false,
                    199_900,
                    json!({ "finish": "brushed_steel" }),
                ),
            ],
            images: vec![
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/1/10/Mein_liebster_Kuehli.jpg/1280px-Mein_liebster_Kuehli.jpg",
                    "European tall combi refrigerator",
                    "Kulkas combi Eropa",
                ),
                img(
                    "https://thumb.wikimedia.org/wikipedia/commons/thumb/f/f7/Refridgirator.jpg/1280px-Refridgirator.jpg",
                    "Energy-efficient upright fridge-freezer",
                    "Kulkas hemat energi",
                ),
            ],
            reviews: vec![rev(
                "https://www.youtube.com/watch?v=JptGNR6dnt8",
                "Холодильники Liebherr BioFresh: что это, зачем и кому нужно",
                "Tostr",
                "ru",
                "Lowest annual electricity consumption in the catalog alongside whisper-quiet 33 dBA cooling.",
                "Konsumsi listrik tahunan terendah di katalog dengan operasi sangat senyap 33 dBA.",
            )],
            benchmarks: vec![],
        },
    ]
}
