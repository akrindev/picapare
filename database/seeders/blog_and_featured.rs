use std::collections::{BTreeSet, HashMap};

use laravel::db::seeder;

use crate::actions::blog::{
    UpsertBlogCategoryInput, UpsertBlogPostInput, UpsertBlogTagInput, upsert_category, upsert_post, upsert_tag,
};
use crate::actions::comparisons::{ComparisonItemInput, resolve_and_upsert_featured};
use crate::models::{BlogStatus, Category, Product, ProductStatus, User, UserRole};

use super::loc;

async fn resolve_slot_products(category_slug: &str, slot_candidates: &[&[&str]]) -> laravel::Result<Vec<Product>> {
    let category = Category::query()
        .filter(Category::slug.eq(category_slug))
        .first()
        .await?;
    let Some(category) = category else {
        return Ok(Vec::new());
    };

    let mut chosen: Vec<Product> = Vec::new();
    let mut chosen_ids: BTreeSet<u64> = BTreeSet::new();

    for candidates in slot_candidates {
        let mut found: Option<Product> = None;

        // Pass 1: prefer published candidates in priority order.
        for slug in *candidates {
            let product = Product::query()
                .filter(
                    Product::category_id.eq(category.id)
                        & Product::slug.eq(*slug)
                        & Product::status.eq(ProductStatus::Published),
                )
                .first()
                .await?;
            if let Some(p) = product
                && !chosen_ids.contains(&p.id)
            {
                found = Some(p);
                break;
            }
        }

        // Pass 2: allow any status (preserves tests/seeders.rs idempotency when a seeded product is drafted).
        if found.is_none() {
            for slug in *candidates {
                let product = Product::query()
                    .filter(Product::category_id.eq(category.id) & Product::slug.eq(*slug))
                    .first()
                    .await?;
                if let Some(p) = product
                    && !chosen_ids.contains(&p.id)
                {
                    found = Some(p);
                    break;
                }
            }
        }

        if let Some(p) = found {
            chosen_ids.insert(p.id);
            chosen.push(p);
        }
    }

    // Pass 3: if fewer than 2 resolved, fill up to 4 from top published products (distinct brands first).
    if chosen.len() < 2 {
        let fallback_pool = Product::query()
            .filter(Product::category_id.eq(category.id) & Product::status.eq(ProductStatus::Published))
            .order_by(Product::data_completeness.desc())
            .order_by(Product::id.desc())
            .limit(32)
            .get()
            .await?;

        let mut seen_brands: BTreeSet<u64> = chosen.iter().map(|p| p.brand_id).collect();
        for product in &fallback_pool {
            if chosen.len() >= 4 {
                break;
            }
            if !chosen_ids.contains(&product.id) && seen_brands.insert(product.brand_id) {
                chosen_ids.insert(product.id);
                chosen.push(product.clone());
            }
        }
        for product in fallback_pool {
            if chosen.len() >= 4 {
                break;
            }
            if chosen_ids.insert(product.id) {
                chosen.push(product);
            }
        }
    }

    Ok(chosen)
}

#[seeder(without_events)]
pub async fn blog_and_featured() -> laravel::Result<()> {
    let admin = User::query()
        .filter(User::role.eq(UserRole::Admin))
        .first_or_fail()
        .await?;

    let featured_specs: [(&str, &str, _, &[&[&str]]); 6] = [
        (
            "smartphones",
            "flagship-phones-2025",
            loc(
                "2025 Flagship Camera & Battery Showdown",
                "Duel Kamera & Baterai Ponsel Flagship 2025",
                "2025年フラッグシップスマホ カメラ＆電池比較",
                "مقارنة كاميرات وبطاريات الهواتف الرائدة 2025",
            ),
            &[
                &["iphone-16-pro-max", "apple-iphone-16-pro-max"],
                &["samsung-galaxy-s25-ultra"],
                &["xiaomi-15-ultra"],
                &["oneplus-13"],
            ],
        ),
        (
            "laptops",
            "pro-ultrabooks-2025",
            loc(
                "Pro Ultrabooks & Compact Workstations Compared",
                "Perbandingan Ultrabook Pro & Workstation Ringkas",
                "プロ向けモバイルノート徹底比較",
                "مقارنة الحواسيب المحمولة الاحترافية الخفيفة",
            ),
            &[
                &[
                    "macbook-pro-14-m4-pro",
                    "apple-macbook-pro-14-apple-m4-max-14-core-cpu",
                    "apple-macbook-air-13-2026-apple-m5-10-core-cpu",
                    "apple-macbook-air-apple-m1",
                ],
                &[
                    "lenovo-thinkpad-x1-carbon-gen-12",
                    "lenovo-thinkpad-t14-gen-5-intel-core-ultra-7-165u",
                    "asus-expertbook-b6-flip-b6602fc2-mh0248x-intel-core-i7-12850hx",
                ],
                &[
                    "dell-xps-13-9350",
                    "dell-xps-14-da14260-intel-core-ultra-x9-388h",
                    "dell-precision-5470-intel-core-i7-12800h",
                ],
                &[
                    "microsoft-surface-laptop-7",
                    "asus-rog-flow-z13-gz302-amd-ryzen-ai-max-395",
                    "gigabyte-aero-14-oled-bmf-72esbb4sh-intel-core-i7-13700h",
                ],
            ],
        ),
        (
            "cpus",
            "desktop-cpus-2025",
            loc(
                "Gaming vs Workstation Desktop CPUs",
                "CPU Desktop Gaming vs Workstation",
                "ゲーミング vs ワークステーションCPU比較",
                "معالجات سطح المكتب للألعاب ومحطات العمل",
            ),
            &[
                &["amd-ryzen-7-9800x3d"],
                &["amd-ryzen-9-9950x"],
                &["intel-core-ultra-9-285k", "intel-core-ultra-9-processor-285k"],
                &["intel-core-i9-14900k", "intel-core-i9-processor-14900k"],
            ],
        ),
        (
            "gpus",
            "desktop-gpus-2025",
            loc(
                "4K & Value Graphics Cards Head-to-Head",
                "Duel Kartu Grafis 4K & Value",
                "4K・コスパ重視GPU徹底比較",
                "مقارنة بطاقات الرسومات لدقة 4K والقيمة",
            ),
            &[
                &["nvidia-rtx-5090", "geforce-rtx-5090"],
                &["nvidia-rtx-5080", "geforce-rtx-5080"],
                &["amd-radeon-rx-9070-xt", "radeon-rx-9070-xt"],
                &["intel-arc-b580", "arc-b580"],
            ],
        ),
        (
            "smart-tvs",
            "oled-vs-miniled-tvs-2025",
            loc(
                "OLED vs Mini-LED Flagship TVs",
                "TV Flagship OLED vs Mini-LED",
                "OLED vs Mini-LED テレビ徹底比較",
                "تلفزيونات OLED مقابل Mini-LED الرائدة",
            ),
            &[
                &["lg-g4-oled", "lg-oled48g5su", "lg-oled48c6pu"],
                &["samsung-s90d-oled", "samsung-qn48s90hae", "samsung-qn42s90hae"],
                &["lg-c4-oled", "lg-oled48c4pu", "lg-oled42c4pu"],
                &["tcl-qm851g", "loewe-stellar-55", "loewe-stellar-42"],
            ],
        ),
        (
            "refrigerators",
            "family-refrigerators-2025",
            loc(
                "Quiet Energy-Rated Family Refrigerators",
                "Kulkas Keluarga Hemat Energi & Senyap",
                "省エネ・静音ファミリー冷蔵庫比較",
                "ثلاجات عائلية هادئة وموفرة للطاقة",
            ),
            &[
                &["bosch-serie-8-kgn86aidp", "bosch-b36fd10en"],
                &["lg-instaview-gsxv90mcad", "lg-lcfc26xs", "lg-lf26c6230"],
                &["samsung-bespoke-rf65dg9h0esr", "samsung-rf27cg5400"],
                &["miele-kfn-4795-dd", "miele-k-2902-vi", "whirlpool-wrf995fif"],
            ],
        ),
    ];

    let mut resolved_by_cmp: HashMap<&str, Vec<u64>> = HashMap::new();
    for (cat_slug, short_slug, title, slot_candidates) in featured_specs {
        let products = resolve_slot_products(cat_slug, slot_candidates).await?;
        if products.len() < 2 {
            continue;
        }
        let product_ids: Vec<u64> = products.iter().map(|p| p.id).collect();
        let items: Vec<ComparisonItemInput> = product_ids
            .iter()
            .map(|pid| ComparisonItemInput {
                product_id: Some(*pid),
                ..Default::default()
            })
            .collect();
        resolve_and_upsert_featured(cat_slug, Some(short_slug.to_owned()), Some(title), &items, true).await?;
        resolved_by_cmp.insert(short_slug, product_ids);
    }

    // 3 blog categories
    let blog_categories = [
        UpsertBlogCategoryInput {
            slug: "buying-guides".to_owned(),
            name: loc("Buying Guides", "Panduan Beli", "購入ガイド", "أدلة الشراء"),
            description: loc(
                "Structured hardware and appliance buying guides backed by normalized specs.",
                "Panduan pembelian terstruktur berbasis spesifikasi ternormalisasi.",
                "正規化スペックに基づく購入ガイド。",
                "أدلة شراء مبنية على مواصفات معيارية دقيقة.",
            ),
            sort_order: 1,
        },
        UpsertBlogCategoryInput {
            slug: "deep-dives".to_owned(),
            name: loc("Deep Dives", "Analisis Mendalam", "徹底解説", "تحليلات معمقة"),
            description: loc(
                "Engineering teardowns explaining why sensor size, cache, or EU EPREL labels matter.",
                "Analisis teknis mengenai ukuran sensor, cache, dan label energi EU EPREL.",
                "センサーサイズ・キャッシュ・EU EPRELの意味を紐解く解説記事。",
                "شروحات تقنية حول المستشعرات والذاكرة المخبئية وملصقات الطاقة.",
            ),
            sort_order: 2,
        },
        UpsertBlogCategoryInput {
            slug: "benchmarks".to_owned(),
            name: loc("Benchmarks", "Benchmark", "ベンチマーク", "اختبارات الأداء"),
            description: loc(
                "Normalized Cinebench, Geekbench, and 3DMark rankings across categories.",
                "Peringkat benchmark Cinebench, Geekbench, dan 3DMark lintas kategori.",
                "Cinebench・Geekbench・3DMarkの横断ランキング。",
                "تصنيفات الأداء الموحدة عبر جميع الفئات.",
            ),
            sort_order: 3,
        },
    ];
    for category in blog_categories {
        upsert_category(category).await?;
    }

    // 8 blog tags
    let blog_tags = [
        ("smartphones", "Smartphones", "Ponsel", "スマホ", "هواتف"),
        ("laptops", "Laptops", "Laptop", "ノートPC", "لابتوب"),
        ("cpus", "CPUs", "CPU", "CPU", "معالجات"),
        ("gpus", "GPUs", "GPU", "GPU", "رسومات"),
        ("smart-tvs", "Smart TVs", "Smart TV", "テレビ", "تلفزيونات"),
        ("refrigerators", "Refrigerators", "Kulkas", "冷蔵庫", "ثلاجات"),
        ("efficiency", "Efficiency", "Efisiensi", "省エネ", "الكفاءة"),
        ("buying-tips", "Buying Tips", "Tips Beli", "選び方", "نصائح الشراء"),
    ];
    for (slug, en, id, ja, ar) in blog_tags {
        upsert_tag(UpsertBlogTagInput {
            slug: slug.to_owned(),
            name: loc(en, id, ja, ar),
        })
        .await?;
    }

    // 6 localized blog posts linked to resolved products and featured comparisons
    let post_specs = [
        (
            "sensor-size-beats-megapixels",
            "deep-dives",
            "smartphones",
            "flagship-phones-2025",
            vec!["smartphones", "buying-tips"],
            3_usize,
            loc(
                "Why Optical Sensor Size Beats Raw Megapixels in 2025 Flagships",
                "Mengapa Ukuran Sensor Optik Mengalahkan Megapiksel Mentah di Flagship 2025",
                "2025年フラッグシップで画素数よりセンサーサイズが重要な理由",
                "لماذا يتفوق حجم المستشعر البصري على عدد الميجابكسل في هواتف 2025",
            ),
            loc(
                "Compare real optical sensor sizes across the Xiaomi 15 Ultra, Galaxy S25 Ultra, and iPhone 16 Pro Max.",
                "Bandingkan ukuran sensor optik asli pada Xiaomi 15 Ultra, Galaxy S25 Ultra, dan iPhone 16 Pro Max.",
                "Xiaomi 15 Ultra・Galaxy S25 Ultra・iPhone 16 Pro Maxのセンサーサイズを比較。",
                "قارن أحجام المستشعرات الحقيقية بين Xiaomi 15 Ultra وGalaxy S25 Ultra وiPhone 16 Pro Max.",
            ),
            loc(
                "# Sensor Area Matters\n\nA 1-inch type sensor collects significantly more photons than a smaller sensor carrying higher nominal megapixels. On Picapare, `main_sensor_in` carries higher camera weight than raw `main_camera_mp`.\n\n## Key Takeaway\nSwitch the scoring preset to **Camera** on our featured flagship phone comparison to see how optical hardware shifts the ranking.",
                "# Luas Sensor Menentukan Cahaya\n\nSensor tipe 1 inci menangkap jauh lebih banyak cahaya dibanding sensor kecil dengan megapiksel besar. Di Picapare, `main_sensor_in` memiliki bobot lebih tinggi daripada `main_camera_mp`.\n\n## Kesimpulan\nAktifkan preset skor **Camera** di komparasi unggulan ponsel untuk melihat perubahan peringkat.",
                "# センサー面積が画質を決める\n\n1インチ型センサーは、小サイズ高画素センサーより圧倒的に多くの光を取り込みます。Picapareでは`main_sensor_in`の重みを`main_camera_mp`より高く設定しています。\n\n## ポイント\n比較ページで**Camera**プリセットに切り替えて順位の変化を確認しましょう。",
                "# مساحة المستشعر هي الأساس\n\nيلتقط مستشعر 1 بوصة ضوءاً أكبر بكثير من المستشعرات الصغيرة عالية الميجابكسل. لذلك يمنح Picapare وزناً أعلى لمواصفة `main_sensor_in`.\n\n## الخلاصة\nجرّب نمط التقييم **Camera** في المقارنة المميزة لملاحظة تغير الترتيب.",
            ),
        ),
        (
            "choosing-an-ultrabook-2025",
            "buying-guides",
            "laptops",
            "pro-ultrabooks-2025",
            vec!["laptops", "efficiency", "buying-tips"],
            3_usize,
            loc(
                "How to Pick a Pro Ultrabook: Battery Endurance vs Sustained Load",
                "Cara Memilih Ultrabook Pro: Baterai vs Beban Kerja Berat",
                "プロ向けモバイルノートの選び方：駆動時間と持続性能",
                "كيف تختار حاسوباً محمولاً احترافياً: البطارية مقابل الأداء المستمر",
            ),
            loc(
                "Balancing weight, OLED brightness, Thunderbolt ports, and RAM upgrades across M4 Pro, Lunar Lake, and Snapdragon X.",
                "Menyeimbangkan bobot, kecerahan OLED, port Thunderbolt, dan upgrade RAM antara M4 Pro, Lunar Lake, dan Snapdragon X.",
                "重量・OLED輝度・ポート・メモリ構成をM4 Pro・Lunar Lake・Snapdragon Xで整理。",
                "الموازنة بين الوزن وسطوع OLED والمنافذ وسعة الذاكرة عبر أحدث المعالجات.",
            ),
            loc(
                "# Pick the Trade-Off That Matches Your Bag\n\nWeight deltas of 0.4 kg add up during daily commuting, yet sustained multi-core rendering favors active dual-fan designs like the MacBook Pro 14.\n\n## Variant Pricing\nUse the inline **Variant Switcher** on every laptop page to compare 16 GB vs 32 GB upgrades directly in your currency.",
                "# Pilih Trade-Off Sesuai Mobilitas\n\nSelisih bobot 0,4 kg terasa saat dibawa harian, sementara rendering multi-core berat diuntungkan oleh sistem kipas ganda seperti MacBook Pro 14.\n\n## Harga Varian\nGunakan **Variant Switcher** di halaman detail untuk membandingkan opsi RAM 16 GB dan 32 GB secara langsung.",
                "# 用途に合わせてトレードオフを選ぶ\n\n0.4kgの重量差は毎日の持ち運びで大きく響く一方、長時間のマルチコア処理には冷却余裕のある筐体が有利です。\n\n## バリアント価格\n詳細ページの切り替え機能でメモリ増設時の価格差を即時確認できます。",
                "# اختر التوازن المناسب لاستخدامك\n\nيُحدث فرق وزن 0.4 كجم أثراً واضحاً أثناء التنقل اليومي، بينما تفضل مهام المعالجة المستمرة أنظمة التبريد القوية.\n\n## أسعار الإصدارات\nاستخدم محوّل الإصدارات لمقارنة ترقيات الذاكرة مباشرة بعملتك.",
            ),
        ),
        (
            "3d-vcache-vs-core-count",
            "benchmarks",
            "cpus",
            "desktop-cpus-2025",
            vec!["cpus", "efficiency"],
            3_usize,
            loc(
                "3D V-Cache vs High Core Counts: Gaming and Render Benchmarks",
                "3D V-Cache vs Banyak Core: Benchmark Gaming & Render",
                "3D V-Cache vs 多コア：ゲームとレンダリング比較",
                "ذاكرة 3D V-Cache مقابل تعدد الأنوية في الألعاب والتصيير",
            ),
            loc(
                "Why the 8-core Ryzen 7 9800X3D leads gaming while 16- to 24-core chips dominate Cinebench R23 Multi.",
                "Mengapa Ryzen 7 9800X3D 8-core unggul di gaming sementara CPU 16–24 core mendominasi Cinebench R23 Multi.",
                "8コアの9800X3Dがゲームで強い理由と多コアCPUのCinebench性能差。",
                "لماذا يتفوق Ryzen 7 9800X3D في الألعاب بينما تتصدر المعالجات متعددة الأنوية التصيير.",
            ),
            loc(
                "# Two Very Different Bottlenecks\n\nGames thrive on low memory latency and massive L3 cache (96 MB on the 9800X3D), while Blender and code builds scale linearly with thread count.\n\n## Preset Tip\nToggle between **Gaming** and **Workstation** presets in the comparison view to see rankings invert cleanly.",
                "# Dua Bottleneck Berbeda\n\nGame sangat diuntungkan oleh latensi memori rendah dan cache L3 besar (96 MB pada 9800X3D), sedangkan Blender dan kompilasi kode mengandalkan jumlah thread.\n\n## Tips Preset\nBeralih antara preset **Gaming** dan **Workstation** untuk melihat perubahan urutan ranking.",
                "# 異なる2つのボトルネック\n\nゲームは低遅延と大容量L3キャッシュが効き、レンダリングやビルドはスレッド数に比例して伸びます。\n\n## プリセット活用\n比較画面で**Gaming**と**Workstation**を切り替えて比較してください。",
                "# عنق زجاجة مختلف لكل مهمة\n\nتستفيد الألعاب من انخفاض زمن الوصول وسعة L3 الكبيرة، بينما تعتمد برامج التصيير والترجمة على عدد الخيوط.\n\n## نصيحة\nبدّل بين **Gaming** و**Workstation** لمشاهدة تغير الترتيب فوراً.",
            ),
        ),
        (
            "gpu-vram-and-power-guide",
            "benchmarks",
            "gpus",
            "desktop-gpus-2025",
            vec!["gpus", "efficiency", "buying-tips"],
            4_usize,
            loc(
                "GPU VRAM, Memory Bandwidth & TGP: Picking the Right Tier",
                "VRAM GPU, Bandwidth Memori & TGP: Memilih Tier yang Tepat",
                "GPUのVRAM・帯域幅・TGPから選ぶ最適クラス",
                "ذاكرة VRAM وعرض النطاق واستهلاك الطاقة: كيف تختار بطاقتك",
            ),
            loc(
                "From the budget Intel Arc B580 to the 575 W RTX 5090, plot 3DMark Time Spy against real price.",
                "Dari Intel Arc B580 yang terjangkau hingga RTX 5090 575 W, bandingkan skor 3DMark Time Spy terhadap harga.",
                "Arc B580からRTX 5090まで、Time Spyスコアと価格を散布図で比較。",
                "من Arc B580 الاقتصادية إلى RTX 5090، قارن الأداء الفعلي مقابل السعر.",
            ),
            loc(
                "# Watch Bandwidth and Power Envelope\n\nHigh resolution gaming and local AI inference quickly saturate narrow memory buses. Check `memory_bandwidth_gbs` alongside `tgp_w` before upgrading your PSU.\n\n## Value Scatter Plot\nOpen the **Price vs Score** scatter view on Picapare to spot efficiency standouts.",
                "# Perhatikan Bandwidth dan Daya\n\nGaming resolusi tinggi dan inferensi AI lokal cepat memenuhi bus memori sempit. Periksa `memory_bandwidth_gbs` dan `tgp_w` sebelum mengganti PSU.\n\n## Scatter Plot Value\nGunakan grafik **Harga vs Skor** di Picapare untuk menemukan GPU paling efisien.",
                "# 帯域幅と電源要件を確認\n\n高解像度ゲームやローカルAI推論ではVRAM帯域が効きます。電源容量とあわせて`tgp_w`を確認しましょう。\n\n## 散布図\n**価格 vs スコア**の散布図でコスパに優れるモデルを特定できます。",
                "# راقب عرض النطاق ومتطلبات الطاقة\n\nتحتاج ألعاب 4K ونماذج الذكاء الاصطناعي المحلية إلى عرض نطاق ذاكرة مرتفع. راجع `tgp_w` قبل اختيار مزود الطاقة.\n\n## مخطط التشتت\nافتح مخطط **السعر مقابل النتيجة** لرصد أفضل قيمة.",
            ),
        ),
        (
            "oled-vs-miniled-living-room",
            "buying-guides",
            "smart-tvs",
            "oled-vs-miniled-tvs-2025",
            vec!["smart-tvs", "efficiency"],
            3_usize,
            loc(
                "OLED vs Mini-LED in 2025: Brightness, Contrast, and Energy Draw",
                "OLED vs Mini-LED 2025: Kecerahan, Kontras, dan Konsumsi Daya",
                "OLED vs Mini-LED 2025：輝度・コントラスト・消費電力",
                "شاشات OLED مقابل Mini-LED في 2025: السطوع والتباين والطاقة",
            ),
            loc(
                "Match panel physics to your living room lighting while tracking EU EPREL kWh/1000h ratings.",
                "Sesuaikan jenis panel dengan pencahayaan ruang tamu sekaligus memantau label kWh/1000 jam EU EPREL.",
                "部屋の明るさに合わせたパネル選びとEU EPREL消費電力の読み方。",
                "اختر اللوحة المناسبة لإضاءة غرفتك مع متابعة تصنيف EU EPREL.",
            ),
            loc(
                "# Dark Room vs Sunlit Living Room\n\nPixel-level OLED panels deliver infinite contrast and ultra-low input lag, while high-zone Mini-LED TVs crush glare in sunlit spaces.\n\n## EU EPREL Data\nEvery Smart TV record reserves standardized EPREL fields so official updates enrich without overwriting curated scores.",
                "# Ruang Gelap vs Ruang Terang\n\nPanel OLED menghadirkan kontras tak terbatas dan input lag sangat rendah, sementara Mini-LED unggul melawan pantulan cahaya ruang terang.\n\n## Data EU EPREL\nSetiap produk Smart TV memiliki field EPREL standar untuk pengayaan data energi resmi.",
                "# 暗室と明るいリビングの違い\n\nOLEDは無限コントラストと低遅延に優れ、Mini-LEDは高輝度で外光反射を抑えます。\n\n## EU EPREL連携\n公式エネルギーラベル項目を保持し、自動で正確に補完できる設計です。",
                "# الغرفة المظلمة مقابل الغرفة المضيئة\n\nتوفر لوحات OLED تبايناً مثالياً واستجابة سريعة، بينما تتفوق Mini-LED في الغرف كثيرة الإضاءة.\n\n## بيانات EU EPREL\nيحتفظ كل تلفزيون بحقول EPREL القياسية لتحديث بيانات الطاقة رسمياً.",
            ),
        ),
        (
            "reading-eu-eprel-fridge-labels",
            "deep-dives",
            "refrigerators",
            "family-refrigerators-2025",
            vec!["refrigerators", "efficiency", "buying-tips"],
            3_usize,
            loc(
                "Reading EU EPREL Refrigerator Labels: kWh/yr, dBA, and Net Liters",
                "Memahami Label Kulkas EU EPREL: kWh/thn, dBA, dan Liter Bersih",
                "EU EPREL冷蔵庫ラベルの読み方：年間消費電力・静音性・有効容量",
                "فهم ملصق EU EPREL للثلاجات: الطاقة السنوية والضوضاء والسعة الصافية",
            ),
            loc(
                "Compare annual electricity cost and noise levels accurately across Bosch, LG, Samsung, and Miele.",
                "Bandingkan biaya listrik tahunan dan kebisingan secara akurat di Bosch, LG, Samsung, dan Miele.",
                "Bosch・LG・Samsung・Mieleの年間電気代と運転音を正確に比較。",
                "قارن تكلفة الكهرباء السنوية ومستوى الضوضاء بدقة بين أبرز العلامات.",
            ),
            loc(
                "# Efficiency Pays Every Hour\n\nUnlike occasional appliances, refrigerators run 24/7. Dropping from 350 kWh/year to 160 kWh/year lowers electricity costs for a decade.\n\n## Quiet Kitchens\nIn open-plan apartments, every 3 dBA drop roughly halves perceived acoustic loudness.",
                "# Efisiensi Berjalan 24 Jam\n\nKulkas menyala nonstop sepanjang tahun. Menurunkan konsumsi dari 350 kWh/tahun ke 160 kWh/tahun menghemat biaya listrik dalam jangka panjang.\n\n## Dapur Tenang\nPada dapur terbuka, penurunan 3 dBA terasa jauh lebih senyap.",
                "# 24時間動くから省エネが効く\n\n冷蔵庫は年中無休で稼働します。年間350kWhから160kWhへの削減は長期的な節約に直結します。\n\n## 静音性の目安\nオープンキッチンでは3dBAの差が体感騒音を大きく変えます。",
                "# الكفاءة تعمل على مدار الساعة\n\nتعمل الثلاجة بلا توقف طوال العام، لذا فإن خفض الاستهلاك من 350 إلى 160 كيلوواط/ساعة سنوياً يحقق توفيراً كبيراً.\n\n## مطبخ هادئ\nفي المطابخ المفتوحة يقلل خفض 3 ديسيبل الإزعاج الصوتي بوضوح.",
            ),
        ),
    ];

    for (slug, blog_cat_slug, related_cat_slug, related_cmp_slug, tags, max_related_products, title, excerpt, body) in
        post_specs
    {
        let related_product_ids: Vec<u64> = resolved_by_cmp
            .get(related_cmp_slug)
            .map(|ids| ids.iter().take(max_related_products).copied().collect())
            .unwrap_or_default();
        let has_comparison = resolved_by_cmp.contains_key(related_cmp_slug);
        let related_comparison_slug = has_comparison.then(|| related_cmp_slug.to_owned());
        let related_category_slug = has_comparison.then(|| related_cat_slug.to_owned());

        upsert_post(
            admin.id,
            UpsertBlogPostInput {
                slug: slug.to_owned(),
                blog_category_slug: blog_cat_slug.to_owned(),
                title,
                excerpt,
                body_markdown: body,
                cover_image_url: None,
                status: Some(BlogStatus::Published),
                published_at: None,
                reading_time_min: Some(4),
                related_category_slug,
                related_product_ids,
                related_comparison_slug,
                tag_slugs: Some(tags.into_iter().map(str::to_owned).collect()),
            },
        )
        .await?;
    }

    Ok(())
}
