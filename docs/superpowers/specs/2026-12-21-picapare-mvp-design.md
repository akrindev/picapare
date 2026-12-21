# Picapare MVP — Dokumen Desain Sistem & Produk

**Tanggal:** 2026-12-21  
**Status:** Disetujui Pengguna  
**Ukuran Proyek:** Proyek penuh (Full-stack modular monolith)  
**Repository:** `git@github.com:akrindev/picapare.git` (branch `main`)

---

## 1. Intent & Why

**Picapare** adalah platform komparasi produk multi-kategori global yang memungkinkan pengguna membandingkan **2 hingga 10 produk sekaligus**, menjelajahi halaman detail produk 1-per-1 dengan **live variant switcher**, membaca editorial blog yang tertaut langsung ke data produk, serta menikmati lokalisasi global (4 bahasa termasuk Arab RTL dan 6 mata uang) dengan tampilan tajam bergaya *Swiss technical blueprint* tanpa `border-radius`.

Alasan arsitektur ini dipilih dibanding meniru langsung kompetitor:
- **Versus.com** memiliki bias jumlah fitur/angka mentah (mis. megapiksel besar mengalahkan ukuran sensor) dan radar chart yang menjadi tidak terbaca saat lebih dari 3–4 item.
- **GSMArena.com** akurat tetapi terbatas 3 item, berat di mobile, dan tidak mencakup multi-kategori lintas elektronik rumah tangga hingga komponen PC.
- **Platform referensi lain** (RTINGS, NanoReview, TechPowerUp, Notebookcheck, DisplaySpecifications, SoundGuys, EU EPREL) masing-masing unggul di satu silo, namun belum ada yang menggabungkan akurasi schema-driven multi-kategori, perbandingan 2–10 item yang enak di mobile/tablet/desktop, multi-currency + RTL global, scheduled ingestion anti-duplikasi, dan **Admin MCP** dalam satu codebase terpadu.

Stack dasar mengikuti starter yang sudah terpasang di repo:
- **Backend:** `laravel-rust` 0.4 (`database-sqlite`, `redis`, `sqs`, **`s3`**), **SQLite (WAL mode)** dengan kolom `JSON` + B-Tree indexes + partial/expression unique indexes, Tokio, Serde, S3-compatible object storage (AWS S3 / Cloudflare R2 / MinIO via `AWS_*` & `AWS_URL`), serta deployment berbasis **Docker**.
- **Frontend:** Inertia v3 (SSR-ready), React 19, TypeScript, Tailwind CSS v4, `vite-plus`, **Bun** sebagai JS package manager & runner, **shadcn/ui Base UI** (`@base-ui/react`, style `base-lyra`), `motion` (`motion/react`).

---

## 2. Goals, Non-Goals & Anti-Goals

### Goals (Gelombang MVP)
1. **6 leaf-category MVP** lintas 4 arketipe produk di dalam hierarki kategori:
   - Langsung: `smartphones`, `laptops`.
   - Di bawah parent `hardware`: `cpus`, `gpus`.
   - Di bawah parent `home-appliances`: `smart-tvs`, `refrigerators`.
   - Schema-driven sepenuhnya: kategori baru (`smartwatches`, `tws`, `ssds`, `monitors`, `ac`, `washing-machines`, dll.) dapat ditambahkan tanpa migrasi tabel.
2. **Standalone Product Detail Page** (1-per-1, tidak harus langsung masuk halaman compare) lengkap dengan galeri multi-gambar, **live Variant Switcher**, harga regional, skor + preset use-case, tabel spek terstruktur, dan link review eksternal.
3. **Compare Engine 2–10 Produk** (ketat dalam 1 leaf-category per sesi) yang nyaman di **Mobile** (`2-Up Focus` + `Ranking Card`), **Tablet** (`2–3 kolom + frozen baseline`), dan **Desktop** (`4–5 kolom terlihat + scroll halus hingga 10 + frozen baseline`), lengkap dengan *Diff Only*, *Auto-Winner*, *Delta Mode vs Baseline*, *Search Spec*, *Use-Case Weighting*, dan *Shareable Short-Slug*.
4. **Adaptive Chart Suite** (Sorted Horizontal Bar, Adaptive Radar `<= 4` item / Score Heatmap `5–10` item + Spotlight Radar, Interactive Value/Trade-Off Scatter Plot, Inline Spec Micro-Sparkbar) — seluruhnya flat kotak `0px` radius.
5. **Main Landing Page** + **Standalone Category Landing Pages** (`/{locale}/c/{category_slug}`) dengan kedalaman editorial, top picks, dan filter spesifik kategori yang tetap terhubung ke Compare Tray global yang sama.
6. **6 Mata Uang (`IDR`, `EUR`, `USD`, `JPY`, `SAR`, `AED`) & 4 Bahasa UI (`id`, `en`, `ja`, `ar` dengan full RTL `dir="rtl"`)**, deteksi otomatis via Geo-IP header + `Accept-Language` + switcher manual persisten di cookie.
7. **Blog CMS** dengan **Kategori**, **Tags**, konten terlokalisasi (`Markdown`), dan kartu produk / preset komparasi yang tertaut.
8. **Gambar Produk Wajib, Terkompresi & Multiple (Mirror ke S3 + Always-On Fallback)** (invarian publish: wajib `>= 1` gambar; galeri berurutan + dukungan gambar spesifik varian; seluruh foto produk asli dari sumber resmi/terverifikasi diunduh, **dikompresi otomatis** menjadi WebP maks lebar `1600px`, dan disimpan ke **penyimpanan S3 kita** melalui `actions::media::mirror_from_url` / `MirrorProductImageJob`, dengan fallback disk `public` hanya untuk dev/test lokal tanpa kredensial S3; UI selalu merender komponen `<ProductImage />` dengan fallback SVG `0px` bila URL kosong atau gagal muat) & **Multiple Link Review Asli** (`youtube`, `tiktok`, `instagram`, `article`, `other` dengan parsing platform/embed ID & dedup per produk).
9. **Scheduled Ingestion & Deduplikasi Ketat** (`#[schedule::tasks]` + Queue): sync kurs harian 6 mata uang, arsitektur `SourceConnector` modular (`EprelConnector` mingguan **enrich-only** untuk Smart TV/Lemari Es + `StructuredFeedConnector` harian untuk Ponsel/Laptop/CPU/GPU), upsert kanonik 3-lapis, dan proteksi `locked_fields`.
10. **Web Admin Panel + Admin MCP Server (AI-Harness Ready):**
    - **Web Admin Panel (`/admin/...`)** dengan session auth (`user.role == 'admin'`, tanpa registrasi publik), dibangun dengan shadcn Base UI `base-lyra` `0px` flat boxy untuk mengelola produk, varian, gambar (upload + mirror URL ke S3), link review, benchmark, blog (kategori & tags), featured comparisons, riwayat sync, dan **token MCP**.
    - **Admin MCP Server** terintegrasi langsung di `laravel-rust`: Streamable HTTP (`POST/GET/DELETE /mcp`, spesifikasi MCP `2025-03-26`, JSON-RPC 2.0, Bearer token auth) + stdio CLI (`laravel mcp:serve`) yang siap dipasang ke AI harness seperti **Muse, Grok bot, OpenClaw, Hermes, Claude, dan Cursor**. Web Admin, Scheduler, dan MCP seluruhnya memanggil `src/actions/*` yang sama.
11. **Design System & Motion**: shadcn Base UI (`base-lyra`), **Bun**, **nol border-radius (`0px` / flat kotak)** di seluruh komponen & grafik, animasi section **in & out** terinspirasi `laravel.com/rust`, animasi mount/unmount UI, dan **animasi ASCII di footer**.
12. **Dokumentasi Agent & Rules**: pembaruan `AGENTS.md` + `.agents/rules/` modular berbasis prinsip *writing-for-agents*.

### Non-Goals (Pasca-MVP)
- Registrasi, komentar, rating, atau voting pengguna publik.
- Keranjang belanja, checkout, atau afiliasi otomatis.
- Scraping langsung terhadap GSMArena, RTINGS, atau Versus.com.
- Scheduled LLM web-crawler otomatis dari halaman rilis pabrikan.
- Scraping harga marketplace real-time (Tokopedia, Shopee, Amazon, dll.).
- Grafik perbandingan siluet fisik 1:1 dan kurva uji lab audio TWS (frequency response / ANC attenuation).

### Anti-Goals (Kondisi Gagal Meskipun Secara Teknis Jalan)
- Bocornya `border-radius > 0` pada komponen UI, input, badge, modal, tooltip, atau bar grafik mana pun.
- Memaksa 10 kolom tabel horizontal ke dalam viewport mobile `< 768px`.
- Menampilkan 10 poligon bertumpuk sekaligus di satu radar chart statis.
- Duplikasi entri produk saat scheduled sync atau Admin MCP dipanggil berulang untuk produk yang sama.
- Produk berstatus `published` tanpa minimal 1 gambar.
- Menyajikan hotlink gambar eksternal mentah yang belum di-mirror & dikompresi ke storage S3 kita pada produk `published`.
- Menampilkan ikon *broken image* bawaan browser tanpa fallback SVG flat `0px` ketika gambar kosong atau gagal dimuat.
- Celah SSRF pada downloader gambar dari URL (wajib blokir skema non-`https` dan IP privat/loopback/link-local).
- Menghukum data kosong (`null`) menjadi skor `0` dalam kalkulasi ranking.
- Layout bahasa Arab (`ar`) yang tidak ter-mirror penuh secara RTL (termasuk arah tabel, ikon panah, padding, dan alignment teks).

---

## 3. Approaches Considered & Decision

| Pendekatan | Ringkasan | Trade-off |
| :--- | :--- | :--- |
| **A — Modular Monolith `laravel-rust` + Admin MCP Terintegrasi + Multi-Connector Terjadwal *(Dipilih)*** | Web, standalone pages, compare 2–10, blog, scheduler, queue, dan Admin MCP (HTTP + stdio) hidup di satu codebase & binary `laravel-rust`. Semua jalur mutasi memakai `src/actions/*`. | Satu deployment, validasi/dedup/publish-invariant tunggal, pondasi connector publik siap jalan sejak hari pertama. Produk rilis baru yang belum tersedia di API publik diisi melalui Admin MCP atau feed terkurasi. |
| **B — `laravel-rust` Core + Worker AI-Extraction + Node MCP Terpisah** | Core web & DB di Rust, crawler LLM terjadwal mengekstrak spek dari web pabrikan, dan Admin MCP dibangun di Node/TypeScript. | Bisa menarik spek terbaru tanpa API publik, namun menambah biaya token rutin, risiko halusinasi spek, serta beban sinkronisasi dua runtime (Rust + Node). |
| **C — MVP Cepat: Core Web + Admin MCP, Scheduler Fokus Kurs & Feed Lokal** | Satu app `laravel-rust` + Admin MCP, tetapi scheduler MVP hanya kurs dan feed JSON/CSV internal tanpa connector eksternal. | Rilis awal lebih cepat, namun arsitektur connector API eksternal harus ditambahkan belakangan. |

**Keputusan:** **Pendekatan A.** Arsitektur `SourceConnector` memungkinkan pengisian awal yang akurat dan deterministik lewat Admin MCP maupun `StructuredFeedConnector`, sambil langsung menyediakan kontrak connector publik terjadwal (`EprelConnector`) dan deduplikasi kanonik tanpa bongkar ulang di fase berikutnya.

---

## 4. Arsitektur Aplikasi & Routing (`laravel-rust` 0.4 + Inertia v3)

### Struktur Direktori
Mengikuti konvensi `AGENTS.md` starter `laravel-rust`:
- `src/app.rs` — registrasi migrasi, auth guard (`session` + `admin_token`), routes, middleware, dan scheduler.
- `src/config/` — `database.rs`, `cors.rs`, `services.rs`, `filesystems.rs`, **`picapare.rs`** (config FX API, EPREL endpoint, feed path/URL, GeoIP header list, default locale/currency, MCP rate limit).
- `src/routes/` — `web.rs`, `api.rs`, `channels.rs`.
- `src/http/middleware/` — `handle_inertia_requests.rs`, `resolve_locale_and_currency.rs`, **`ensure_admin.rs`**.
- `src/http/handlers/` — resource-oriented lean handlers publik (landing, categories, products, comparisons, shared_comparisons, preferences, blog_posts, search, mcp) serta **`src/http/handlers/admin/`** (sessions, dashboard, products, variants, images, reviews, benchmarks, blog_posts, blog_taxonomies, comparisons, sync_runs, mcp_tokens).
- `src/models/` — model, enum, policy, dan factory per file domain (`category.rs`, `brand.rs`, `spec_schema.rs`, `product.rs`, `product_media.rs`, `comparison.rs`, `blog.rs`, `exchange_rate.rs`, `sync_run.rs`, `admin_api_token.rs`, `user.rs`).
- `src/actions/` — logika bisnis reusable tunggal untuk HTTP Publik, Web Admin, Scheduler, dan MCP (`products.rs`, `variants.rs`, `media.rs`, `reviews.rs`, `scoring.rs`, `comparisons.rs`, `ingestion.rs`, `blog.rs`, `exchange_rates.rs`, `localization.rs`, `admin_tokens.rs`).
- `src/jobs/` — `SyncExchangeRatesJob`, `RunSourceConnectorJob`, `RecalculateCategoryScoresJob`, **`MirrorProductImageJob`**.
- `src/services/ingestion/` — trait `SourceConnector`, `eprel.rs`, `structured_feed.rs`.
- `src/mcp/` — protocol JSON-RPC 2.0 handler (`2025-03-26`), tool registry, schema definitions (`mod.rs`, `tools.rs`, `protocol.rs`).
- `src/console/` — `mod.rs` (`#[schedule::tasks]`), `mcp_serve.rs` (`laravel mcp:serve`), `sync_run.rs`, `admin_create.rs` (`laravel picapare:admin`), `token_create.rs` (`laravel mcp:token`).
- `resources/js/` — Inertia pages publik & **`pages/Admin/`** (`pages/`), layout & ASCII footer (`layouts/`), shadcn Base UI primitives (`components/ui/`), domain components (`components/compare/`, `components/charts/`, `components/product/`, `components/motion/`, `components/blog/`, `components/admin/`), shared helpers/i18n (`lib/`).

### Web Routes & Standalone Pages

| Method & Path | Handler | Deskripsi |
| :--- | :--- | :--- |
| `GET /` | `home::redirect_locale` | Redirect `302` ke `/{resolved_locale}` dengan header `Vary: Accept-Language, CF-IPCountry, Cookie`. |
| `GET /{locale}` | `home::show` | **Main Landing Page** — hero komparasi + quick compare launcher, showcase kategori MVP, duel komparasi populer, highlight produk terbaru, cuplikan artikel blog. |
| `GET /{locale}/c/{category}` | `categories::show` | **Standalone Category Landing Page** — editorial hero khusus kategori, quick comparison presets, top picks per use-case, faceted filter dinamis dari `spec_definitions.is_filterable`, daftar produk + tombol `+ Compare`, dan artikel blog terkait kategori. Parent category (`hardware`, `home-appliances`) menampilkan hub sub-kategori leaf-nya. |
| `GET /{locale}/p/{product}` | `products::show` | **Standalone Product Detail Page** (`?variant={variant_slug}` opsional) — galeri multi-gambar, **live Variant Switcher**, harga 6 mata uang (override regional / konversi FX), skor & use-case switcher, tabel spek lengkap ber-badge provenance, seksi link review eksternal (YT/TikTok/IG/artikel), rekomendasi pesaing terdekat, dan CTA *Tambah ke Compare* / *Bandingkan Langsung*. |
| `GET /{locale}/compare/{category}` | `comparisons::show` | **Compare Engine 2–10 Produk** (`?items=slug1[:var1],slug2[:var2],...`). Validasi ketat: seluruh item wajib berasal dari 1 leaf-category `{category}`, minimal 2 dan maksimal 10 (1 item tetap menampilkan halaman compare dengan prompt slot #2 kosong agar UX mulus). |
| `GET /{locale}/compare/s/{short_slug}` | `shared_comparisons::show` | Membuka komparasi tersimpan/featured melalui short-slug ringkas. |
| `POST /compare/share` | `shared_comparisons::store` | Menyimpan atau memakai ulang `comparisons.short_slug` berdasarkan `items_hash` kanonik (mengembalikan JSON `{ short_slug, url }`). |
| `GET /{locale}/blog` | `blog_posts::index` | Indeks blog editorial + filter kategori/tag + paginasi deterministik. |
| `GET /{locale}/blog/category/{slug}` | `blog_posts::by_category` | Halaman arsip kategori blog. |
| `GET /{locale}/blog/tag/{slug}` | `blog_posts::by_tag` | Halaman arsip tag blog. |
| `GET /{locale}/blog/{post}` | `blog_posts::show` | Detail artikel Markdown terlokalisasi + seksi kartu produk terkait & CTA preset komparasi terkait di luar body Markdown *(keputusan desain: tanpa shortcode inline pada MVP agar parsing aman dan SSR-clean)*. |
| `POST /preferences` | `preferences::store` | Menyimpan pilihan manual `locale` dan/atau `currency` ke cookie HttpOnly-off/Lax (dapat dibaca server & klien) berumur 1 tahun. |

### Web Admin Routes (`/admin/...`)
Seluruh route di bawah `/admin` (kecuali `/admin/login`) dilindungi middleware session auth + `ensure_admin` (`user.role == 'admin'`). Tidak ada registrasi publik; akun admin pertama dibuat lewat seeder atau CLI `laravel picapare:admin --email=... --password=...`.

| Method & Path | Handler | Deskripsi |
| :--- | :--- | :--- |
| `GET /admin/login`, `POST /admin/login` | `admin::sessions` | Form & autentikasi session admin (flat `0px` boxy). |
| `POST /admin/logout` | `admin::sessions::destroy` | Logout & invalidasi session admin. |
| `GET /admin` | `admin::dashboard::show` | Ringkasan katalog, produk `draft` tanpa gambar, status `sync_runs` terakhir, kurs aktif, dan token MCP aktif. |
| `GET/POST/PUT/DELETE /admin/products` | `admin::products` | List, filter kategori/status, tambah, edit spek dinamis berbasis `spec_definitions` (`locked_fields` otomatis ditandai), ubah status `draft|published|archived`, hapus. |
| `POST/PUT/DELETE /admin/products/{product}/variants` | `admin::variants` | Kelola varian, `spec_overrides`, `is_default`, `base_price_usd_cents`, dan `variant_regional_prices`. |
| `POST/PUT/DELETE /admin/products/{product}/images` | `admin::images` | Upload multipart langsung (`UploadedFile`) **atau** import dari `source_url` (otomatis diunduh & di-mirror ke S3 via `actions::media::mirror_from_url`), reorder, set primary, hapus (tolak hapus gambar terakhir produk `published`). |
| `POST/PUT/DELETE /admin/products/{product}/reviews` | `admin::reviews` | Kelola multiple link review YT/TikTok/IG/artikel dengan auto-parse `platform` & `embed_id`. |
| `POST/PUT/DELETE /admin/products/{product}/benchmarks` | `admin::benchmarks` | Kelola skor benchmark per suite/metric/source. |
| `GET/POST/PUT/DELETE /admin/blog` | `admin::blog_posts` | CRUD artikel Markdown terlokalisasi (`id`/`en`/`ja`/`ar`), cover (mirror S3/upload), kategori, tags, produk & komparasi terkait. |
| `GET/POST/PUT/DELETE /admin/blog/taxonomies` | `admin::blog_taxonomies` | CRUD `blog_categories` dan `blog_tags`. |
| `GET/POST/PUT/DELETE /admin/comparisons` | `admin::comparisons` | Kelola `comparisons` featured untuk Landing Page & Category Page. |
| `GET /admin/sync`, `POST /admin/sync` | `admin::sync_runs` | Pantau riwayat `sync_runs` & picu manual `exchange_rates`, `eprel` (enrich-only), atau `structured_feed`. |
| `GET/POST/DELETE /admin/mcp-tokens` | `admin::mcp_tokens` | Buat/cabut token Bearer `admin_api_tokens` (plaintext tampil sekali) + **generator snippet konfigurasi MCP siap salin** untuk **Muse, Grok bot, OpenClaw, Hermes, Claude, dan Cursor**. |

### API & MCP Routes

| Method & Path | Auth | Deskripsi |
| :--- | :--- | :--- |
| `GET /api/search?q=&category=&limit=` | Publik (rate limited) | Instant search produk (beserta default variant, gambar primer, harga terkonversi, skor) & kategori untuk header search dan modal Compare Tray. |
| `POST /mcp` | `Authorization: Bearer <token>` (`admin_token` guard) | Admin MCP Streamable HTTP endpoint (`2025-03-26`, JSON-RPC 2.0: `initialize`, `notifications/initialized`, `tools/list`, `tools/call`). |
| `GET /mcp`, `DELETE /mcp` | `Authorization: Bearer <token>` | Endpoint SSE / penutupan sesi sesuai spesifikasi MCP Streamable HTTP (`2025-03-26`). |

---

## 5. Lokalisasi, Deteksi IP, RTL & 6 Mata Uang

### Cakupan Locale & Currency
- **4 Bahasa UI:** `id` (`ltr`), `en` (`ltr`), `ja` (`ltr`), `ar` (`rtl`).
- **6 Mata Uang:** `IDR`, `EUR`, `USD`, `JPY`, `SAR`, `AED`.

### Urutan Resolusi (`ResolveLocaleAndCurrency` Middleware)
1. **Locale:** prefix path `/{locale}` (jika valid `id|en|ja|ar`) → cookie `picapare_locale` → header Geo-IP → `Accept-Language` → default `en`.
2. **Currency:** query `?currency=` (jika valid & diizinkan) → cookie `picapare_currency` → header Geo-IP → pemetaan fallback dari locale (`id→IDR`, `ja→JPY`, `ar→SAR`, `en→USD`) → default `USD`.

### Pemetaan Geo-IP Header
Middleware membaca urutan header proxy terpercaya (dikonfigurasi di `src/config/picapare.rs`): `CF-IPCountry`, `X-Vercel-IP-Country`, `X-Country-Code`.
- `ID` → `id` / `IDR`
- `JP` → `ja` / `JPY`
- `SA` → `ar` / `SAR`
- `AE` → `ar` / `AED`
- Negara anggota EU/EEA (daftar ISO-2 di config, termasuk `DE`, `FR`, `NL`, `ES`, `IT`, `BE`, `AT`, `PT`, `IE`, `FI`, `SE`, `DK`, `PL`, dll.) → `en` / `EUR`
- `US` dan kode negara lain → `en` / `USD`

### Zero-Flicker RTL & Styling Logis
- `HandleInertiaRequests` meneruskan `locale` dan `dir` (`"ltr"` atau `"rtl"`) ke `resources/views/app.html` (`<html lang="{{ locale }}" dir="{{ dir }}">`) dan ke Inertia shared props (`i18n`, `currency`, `exchangeRates`).
- Di seluruh frontend, wajib memakai Tailwind CSS **logical properties** (`ms-*`, `me-*`, `ps-*`, `pe-*`, `start-*`, `end-*`, `text-start`, `text-end`, `border-s`, `border-e`, `inset-s-*`, `inset-e-*`) alih-alih `ml-*`/`mr-*`/`left-*`/`right-*`.
- Ikon arah (panah kanan/kiri, chevron navigasi) otomatis di-mirror pada `[dir="rtl"]`.
- Font fallback khusus skrip aktif: `IBM Plex Sans Arabic` untuk `ar`, `Noto Sans JP` untuk `ja`.

### Konten Terlokalisasi (`LocalizedText`)
Struct Rust `LocalizedText` (`#[derive(Clone, Debug, Serialize, Deserialize, db::Json)]`) menyimpan map `{ "id"?: string, "en"?: string, "ja"?: string, "ar"?: string }` di kolom `JSONB`.
Aturan fallback deterministik: `requested_locale` → `en` → `id` → nilai non-kosong pertama.

### Perhitungan & Format Harga
- Setiap varian menyimpan `base_price_usd_cents` (`bigint`, harga dasar kanonik dalam sen USD).
- Tabel `variant_regional_prices` menyimpan override harga lokal resmi/kurasi opsional per mata uang (`amount_minor` dalam unit terkecil: rupiah utuh untuk `IDR`, yen utuh untuk `JPY`, sen/fils/halala untuk `USD`, `EUR`, `SAR`, `AED`).
- Aturan tampilan harga untuk mata uang aktif `C`:
  1. Jika ada baris `variant_regional_prices` untuk `(variant_id, C)`, gunakan harga tersebut (flag `is_regional_override: true`).
  2. Jika tidak ada, konversi `base_price_usd_cents` menggunakan `exchange_rates` terbaru (`USD → C`) (flag `is_regional_override: false`, tampilkan indikator halus *est.*).
- Formatting di frontend via `Intl.NumberFormat`: `IDR` & `JPY` `0` desimal; `USD`, `EUR`, `SAR`, `AED` `2` desimal.

---

## 6. Skema Database SQLite (WAL Mode — Hybrid Relational + Typed Spec Schema + JSON)

Konfigurasi koneksi default:
- `DB_CONNECTION=sqlite`
- `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000`
- `SESSION_DRIVER=database`, `CACHE_STORE=database`, `QUEUE_CONNECTION=database` (nol dependency DB eksternal wajib saat deployment Docker satu node; opsional Redis bila scale-out).
- Filtering dinamis di kolom JSON memakai `json_extract(base_specs, '$.<key>')` dengan allow-list key dari `spec_definitions.is_filterable` + indeks B-Tree pada kolom relasional utama. Partial unique index & expression unique index didukung penuh oleh SQLite (`WHERE is_default = 1`, `WHERE is_primary = 1 AND variant_id IS NULL`, `COALESCE(variant_id, 0)`).

```mermaid
erDiagram
    USERS ||--o{ ADMIN_API_TOKENS : "owns"
    USERS ||--o{ BLOG_POSTS : "authors"
    CATEGORIES ||--o{ CATEGORIES : "parent_id"
    CATEGORIES ||--o{ SPEC_GROUPS : "has"
    SPEC_GROUPS ||--o{ SPEC_DEFINITIONS : "groups"
    CATEGORIES ||--o{ PRODUCTS : "contains leaf"
    BRANDS ||--o{ PRODUCTS : "manufactures"
    PRODUCTS ||--o{ PRODUCT_VARIANTS : "has variants"
    PRODUCT_VARIANTS ||--o{ VARIANT_REGIONAL_PRICES : "regional overrides"
    PRODUCTS ||--o{ PRODUCT_IMAGES : "gallery"
    PRODUCT_VARIANTS ||--o{ PRODUCT_IMAGES : "variant photos"
    PRODUCTS ||--o{ PRODUCT_REVIEWS : "external reviews"
    PRODUCTS ||--o{ PRODUCT_BENCHMARKS : "benchmarks"
    PRODUCTS ||--o{ PRODUCT_EXTERNAL_REFS : "sync refs"
    CATEGORIES ||--o{ COMPARISONS : "scopes"
    BLOG_CATEGORIES ||--o{ BLOG_POSTS : "categorizes"
    BLOG_POSTS ||--o{ BLOG_POST_TAG : "tagged"
    BLOG_TAGS ||--o{ BLOG_POST_TAG : "tagged"

    CATEGORIES {
        bigint id PK
        bigint parent_id FK
        string slug UK
        jsonb name
        jsonb tagline
        jsonb landing_config
        boolean is_comparable
        jsonb scoring_presets
        int sort_order
    }
    SPEC_GROUPS {
        bigint id PK
        bigint category_id FK
        string slug
        jsonb name
        float score_weight
        int sort_order
    }
    SPEC_DEFINITIONS {
        bigint id PK
        bigint category_id FK
        bigint spec_group_id FK
        string key
        jsonb label
        jsonb tooltip
        string data_type
        string unit
        string polarity
        jsonb enum_rank_map
        float scoring_weight
        jsonb norm_config
        boolean is_key_spec
        boolean is_chartable
        boolean is_filterable
        int sort_order
    }
    PRODUCTS {
        bigint id PK
        bigint category_id FK
        bigint brand_id FK
        string slug UK
        string canonical_key UK
        string gtin UK
        string model_code
        string name
        jsonb summary
        date release_date
        string status
        jsonb base_specs
        jsonb spec_provenance
        jsonb locked_fields
        jsonb computed_scores
        float data_completeness
    }
    PRODUCT_VARIANTS {
        bigint id PK
        bigint product_id FK
        string slug
        string label
        string sku
        string gtin UK
        boolean is_default
        bigint base_price_usd_cents
        jsonb spec_overrides
        jsonb computed_scores
        int sort_order
    }
    PRODUCT_IMAGES {
        bigint id PK
        bigint product_id FK
        bigint variant_id FK
        string storage_disk
        string path_or_url
        string source_url
        string content_hash
        jsonb alt_text
        boolean is_primary
        int sort_order
    }
    PRODUCT_REVIEWS {
        bigint id PK
        bigint product_id FK
        string platform
        string url
        string canonical_url
        string embed_id
        string title
        string creator_name
        string locale
        jsonb verdict_summary
    }
    COMPARISONS {
        bigint id PK
        bigint category_id FK
        string short_slug UK
        string items_hash UK
        jsonb items
        jsonb title
        boolean is_featured
        bigint views_count
    }
```

### Detail Tabel, Indeks & Invarian Kunci

1. **`users` (alter migrasi baru):** tambah kolom `role` (`string`, default `'user'`, indeks). Nilai `'admin'` memberi hak Admin MCP.
2. **`admin_api_tokens`:** `id`, `user_id` FK `users`, `name`, `token_hash` (SHA-256 hex, unique), `abilities` JSONB (mis. `["mcp:admin"]`), `last_used_at` nullable, `expires_at` nullable, timestamps. Token plaintext hanya ditampilkan sekali saat dibuat via `laravel mcp:token`.
3. **`exchange_rates`:** `id`, `base_currency` (`'USD'`), `target_currency`, `rate` (`numeric(18,8)`), `source`, `fetched_at`, timestamps. Unique `(base_currency, target_currency)`.
4. **`categories`:** `id`, `parent_id` nullable FK self, `slug` unique, `name` JSONB (`LocalizedText`), `tagline` JSONB, `landing_config` JSONB (hero accent, copy highlights, filter defaults, featured comparison slugs), `is_comparable` bool (`false` untuk parent `hardware` dan `home-appliances`, `true` untuk leaf), `scoring_presets` JSONB (array preset bobot per `spec_group.slug`), `sort_order`, timestamps.
5. **`brands`:** `id`, `slug` unique, `name`, `logo_url` nullable, `website_url` nullable, `country_code` nullable, timestamps.
6. **`spec_groups`:** `id`, `category_id` FK, `slug`, `name` JSONB, `score_weight` float, `sort_order`, timestamps. Unique `(category_id, slug)`.
7. **`spec_definitions`:** `id`, `category_id` FK, `spec_group_id` FK, `key`, `label` JSONB, `tooltip` JSONB, `data_type` (`number|integer|boolean|string|enum|multi_enum`), `unit` nullable, `polarity` (`higher_better|lower_better|enum_rank|boolean_yes|info_only`), `enum_rank_map` JSONB (map nilai enum → angka rank), `scoring_weight` float, `norm_config` JSONB (`{ "min": f64, "max": f64, "curve": "linear"|"log"|"percentile" }`), `is_key_spec` bool, `is_chartable` bool, `is_filterable` bool, `sort_order`, timestamps. Unique `(category_id, key)`.
8. **`products`:** `id`, `category_id` FK, `brand_id` FK, `slug` unique, `canonical_key` unique (`{brand_slug}:{normalized_model_code}`), `gtin` nullable unique, `model_code`, `name`, `summary` JSON, `release_date` nullable, `status` (`draft|published|archived`), `base_specs` JSON, `spec_provenance` JSON (map `spec_key -> "official"|"lab_tested"|"benchmark"|"estimated"`), `locked_fields` JSON (array string nama field / `specs.{key}` yang tidak boleh ditimpa sync otomatis), `computed_scores` JSON (skor total default + map `group_slug -> 0..100`), `data_completeness` float (`0.0..100.0`), timestamps. Index B-Tree pada `(category_id, status)`, `(brand_id)`, `(data_completeness)`.
9. **`product_variants`:** `id`, `product_id` FK cascade, `slug`, `label` (mis. `"12GB / 256GB — Titanium Black"` atau `"65 inch"`), `sku` nullable, `gtin` nullable unique, `is_default` bool, `base_price_usd_cents` bigint, `spec_overrides` JSONB, `computed_scores` JSONB, `sort_order`, timestamps. Unique `(product_id, slug)` + **partial unique index** `ON product_variants (product_id) WHERE is_default = true`.
10. **`variant_regional_prices`:** `id`, `variant_id` FK cascade, `currency` (`IDR|EUR|USD|JPY|SAR|AED`), `amount_minor` bigint, `source` (`manual|mcp|connector`), `updated_at`. Unique `(variant_id, currency)`.
11. **`product_images`:** `id`, `product_id` FK cascade, `variant_id` nullable FK set null, `storage_disk` (`s3|public`, dikontrol `PICAPARE_MEDIA_DISK`: default `s3` di produksi via `AWS_BUCKET`/`AWS_ENDPOINT`/`AWS_URL`, fallback `public` untuk dev/test lokal tanpa kredensial S3), `path_or_url` (key objek kanonik `products/{category_slug}/{product_slug}/{content_hash}.webp`; pola serupa `blog/{post_slug}/{content_hash}.webp` untuk cover blog), `source_url` nullable (URL resmi asal sebelum di-mirror), `content_hash` (SHA-256 isi file gambar **setelah kompresi** untuk dedup aset di S3), `alt_text` JSONB, `is_primary` bool, `sort_order`, timestamps. Unique `(product_id, content_hash)`. **Invarian domain & keamanan (`src/actions/products.rs` dan `src/actions/media.rs`):**
    - Produk tidak bisa berstatus `published` jika jumlah `product_images` untuk `product_id` adalah `0`.
    - Menghapus gambar terakhir pada produk yang sedang `published` ditolak dengan error validasi eksplisit.
    - Partial unique index `ON product_images (product_id) WHERE is_primary = true AND variant_id IS NULL`.
    - **Kompresi Otomatis (`actions::media::compress_image`):** setiap gambar upload (`UploadedFile` / `data_base64`) maupun hasil mirror (`source_url`) di-decode memakai crate `image`, di-resize proporsional bila lebar `> 1600px` (tidak melakukan upscale), dan dikompresi ke **WebP** (kualitas `~82`, atau fallback JPEG teroptimasi bila encoder WebP gagal) sebelum disimpan ke disk S3/public. `content_hash` dihitung dari bytes hasil kompresi.
    - **Upload Guard (Web Admin):** `UploadedFile` dengan validasi `#[validate(required, image, max_kilobytes(5120))]`.
    - **Image Mirror & SSRF Guard (`actions::media::mirror_from_url`):** dipakai oleh seeder, Web Admin, MCP, dan `StructuredFeedConnector`. Hanya menerima skema `https://`, melakukan DNS resolve dan **menolak IP privat/loopback/link-local/metadata** (anti-SSRF), membatasi redirect, memverifikasi `Content-Type` (`image/jpeg|png|webp|avif`), batas ukuran **5 MB**, menjalankan kompresi WebP otomatis, menghitung `content_hash` (idempoten: skip upload bila hash sudah ada), lalu menyimpan ke disk `s3` (atau `public` di dev lokal).
12. **`product_reviews`:** `id`, `product_id` FK cascade, `platform` (`youtube|tiktok|instagram|article|other`), `url`, `canonical_url` (URL ter-normalisasi tanpa parameter tracking `utm_*`/`si`/`fbclid`), `embed_id` nullable (mis. YouTube video ID, TikTok video ID, Instagram shortcode), `title`, `creator_name` nullable, `thumbnail_url` nullable, `locale` nullable, `verdict_summary` JSONB, `sort_order`, timestamps. Unique `(product_id, canonical_url)`. *(Keputusan desain: UI memakai **click-to-embed facade** `0px` radius — tidak memuat iframe/script pihak ketiga sebelum diklik; YouTube memakai thumbnail otomatis `https://i.ytimg.com/vi/{embed_id}/hqdefault.jpg` bila `thumbnail_url` kosong, sedangkan TikTok/IG/artikel membuka kartu + tautan eksternal langsung tanpa ketergantungan API oEmbed.)*
13. **`product_benchmarks`:** `id`, `product_id` FK cascade, `variant_id` nullable FK cascade, `suite`, `metric`, `score` double precision, `unit` nullable, `source`, `tested_at` nullable, timestamps. Unique expression index `(product_id, COALESCE(variant_id, 0), suite, metric, source)`. *(Keputusan desain: **tetap dipakai di MVP** — ditampilkan sebagai sub-seksi Benchmarks di halaman Product Detail & Compare bila tersedia, dan dapat diisi lewat field opsional `benchmarks[]` pada `upsert_product` maupun `CanonicalProductPayload`.)*
14. **`product_external_refs`:** `id`, `product_id` FK cascade, `source_name`, `external_id`, `source_hash` (SHA-256 payload kanonik), `last_synced_at`, timestamps. Unique `(source_name, external_id)`.
15. **`sync_runs`:** `id`, `connector`, `status` (`running|succeeded|partial|failed`), `started_at`, `finished_at` nullable, `items_processed`, `items_created`, `items_updated`, `items_skipped`, `error_summary` nullable text, timestamps.
16. **`comparisons`:** `id`, `category_id` FK, `short_slug` unique, `items_hash` unique (SHA-256 dari daftar `(product_id, variant_id)` yang diurutkan atau sesuai canonical compare key), `items` JSONB (`[{ "product_id", "variant_id" }]`, panjang `2..10`), `title` JSONB nullable, `is_featured` bool, `views_count` bigint default `0`, timestamps.
17. **Blog:**
    - `blog_categories`: `id`, `slug` unique, `name` JSONB, `description` JSONB, `sort_order`, timestamps.
    - `blog_tags`: `id`, `slug` unique, `name` JSONB, timestamps.
    - `blog_posts`: `id`, `blog_category_id` FK, `author_id` FK `users`, `slug` unique, `title` JSONB, `excerpt` JSONB, `body_markdown` JSONB, `cover_image_url`, `status` (`draft|published|archived`), `published_at` nullable, `reading_time_min` int, `related_category_id` nullable FK `categories`, `related_product_ids` JSONB, `related_comparison_slug` nullable, timestamps.
    - `blog_post_tag`: pivot `blog_post_id` FK cascade, `blog_tag_id` FK cascade, primary key `(blog_post_id, blog_tag_id)`.

---

## 7. Varian, Scoring Anti-Bias, Compare Engine 2–10 & Grafik Adaptif

### Variant Merge & Live Switch
- Spesifikasi efektif varian = `deep_merge(product.base_specs, variant.spec_overrides)` (di-compute di server melalui `actions::variants::effective_specs`).
- Galeri aktif varian = seluruh gambar dengan `variant_id == active_variant.id` (jika ada) didahulukan, diikuti gambar produk umum (`variant_id IS NULL`).
- Switching varian di halaman detail (`?variant=`) maupun di salah satu slot compare (`items=slug:variant_slug`) memperbarui harga, gambar, spek efektif, skor, delta, dan grafik secara instan tanpa kehilangan item lain.

### Scoring Engine Anti-Bias (`src/actions/scoring.rs`)
1. **Normalisasi berbasis `spec_definitions.norm_config`:** `linear`, `log` (meredam outlier seperti baterai 7000mAh atau CPU 192 core), atau `percentile` (dihitung atas **pool default variant dari produk `published`** di leaf-category yang sama agar produk dengan banyak varian tidak mendistorsi distribusi *(keputusan desain)*).
2. **`null != 0`:** Jika suatu metrik tidak tersedia (`null`), bobot metrik tersebut **direnormalisasi** ke metrik yang tersedia di grupnya sehingga produk tidak dihukum nol. Nilai `data_completeness` (`%`) selalu ditampilkan secara transparan.
3. **Sub-Skor Dimensi + Use-Case Weighting Real-Time:** Server menghitung skor per `spec_group` (`0..100`) dan mengirim `scoring_presets` kategori (contoh: *Seimbang*, *Gaming*, *Kamera*, *Hemat Listrik*). Saat pengguna mengganti preset di halaman compare/detail, skor total dan ranking dihitung ulang langsung di React tanpa roundtrip server.
4. **Preset *Value* (Performa-per-Harga) *(keputusan desain)*:** *Value* dipisahkan dari bobot `spec_group` statis dan dihitung dinamis di klien berdasarkan skor *Seimbang* dibagi logaritma harga aktif (dalam mata uang terpilih / regional override relatif terhadap median harga kategori), sehingga switching varian maupun mata uang langsung memperbarui ranking *Value* secara konsisten dengan Scatter Plot Harga vs Skor.
5. **Transparansi Provenance:** Badge tipis `OFFICIAL`, `LAB`, `BENCH`, atau `EST` ditampilkan di samping nilai spek.

### Compare UX Responsif (2–10 Produk)
- **Global Compare Tray (Floating Dock, `0px` radius):** Muncul saat `>= 1` item dipilih, mendukung multi-tray terpisah per leaf-category agar item yang sudah dipilih di kategori lain tidak hilang, menampilkan badge `X/10`, modal search cepat, reorder, hapus, dan tombol *Compare*. State tray disimpan di `localStorage` dan disinkronkan ke URL saat masuk halaman compare.
- **Desktop (`>= 1280px`):** Sticky header produk (gambar, nama, **inline variant switcher**, skor, harga, tombol **Pin Baseline**, reorder, hapus `×`), sticky left label column (`~240px`), optional **Frozen Pinned Baseline**, `4–5` kolom terlihat tanpa sesak, horizontal scroll halus hingga `10` item + fade edge + quick-jump pill bar.
- **Tablet (`768px–1279px`):** `2–3` kolom simultan + optional frozen baseline + horizontal snap-scroll + compare tray.
- **Mobile (`< 768px`):** Segmented toggle antara:
  1. **2-Up Focus (Default):** 2 kolom berdampingan dengan switcher cepat **Slot A** (bisa di-pin) dan **Slot B** untuk swipe/lompat melewati item `#2..#10`.
  2. **Ranking Card:** Setiap baris spesifikasi dirender sebagai kartu mini-leaderboard vertikal berisi seluruh `2–10` produk terurut terbaik ke terendah lengkap dengan bar proporsional — nol scroll horizontal.
- **Sticky Control Bar:** Toggle *Diff Only*, *Auto-Winner*, *Delta Mode vs Baseline* (`+15%`, `-40g`, `-Rp1.2jt`), *Search Spec*, *Expand/Collapse Semua Grup*, *Use-Case Preset*, dan tombol *Share Link* (memanggil `POST /compare/share`).

### Adaptive Chart Suite (Semua `0px` Radius)
1. **Sorted Horizontal Bar Chart (Utama — 2–10 item, semua layar):** Ranking skor total & per dimensi terurut tinggi → rendah dengan angka eksak.
2. **Adaptive Radar (`2–4` item) ↔ Score Heatmap Matrix (`5–10` item):**
   - Otomatis beralih ke **Heatmap Matrix** saat item `>= 5` agar tidak menjadi spaghetti chart.
   - Menyediakan toggle **Spotlight Radar** (menampilkan 1 Baseline + 1–2 item yang di-hover/dipilih, sisanya `10%` opacity).
3. **Interactive Value / Trade-Off Scatter Plot:** Pengguna memilih sumbu X & Y dari metrik numerik (`is_chartable` atau harga aktif; default: **Harga vs Skor Total**).
4. **Inline Micro-Sparkbar:** Mini-bar proporsional rata-tepi (`0px` radius) di dalam setiap sel spesifikasi numerik.
5. **Palet 10 Warna Aksesibel (Colorblind-Safe):** Setiap slot item memakai kombinasi warna kontras tinggi + kode indeks (`#1..#10`) yang konsisten di header, grafik, dan heatmap.

---

## 8. Scheduled Ingestion & Deduplication Pipeline

### Penjadwalan (`src/console/mod.rs`)
- `#[schedule::tasks]` memanggil job tipis:
  - `SyncExchangeRatesJob` — **harian** (tarik kurs `USD -> IDR, EUR, JPY, SAR, AED` dari endpoint default bebas-key yang mendukung keenam mata uang: `https://open.er-api.com/v6/latest/USD`, dapat dioverride via `PICAPARE_FX_API_URL` & opsional `PICAPARE_FX_API_KEY` di `src/config/picapare.rs`; simpan ke `exchange_rates` + invalidate cache Redis; bila gagal tetap pakai kurs tersimpan terakhir *(keputusan desain)*).
  - `RunSourceConnectorJob("eprel")` — **mingguan, *enrich-only*** (`EprelConnector` hanya memperkaya produk **`smart-tvs`** dan **`refrigerators`** yang **sudah ada** di database melalui pencocokan `product_external_refs("eprel", id)`, `gtin`, atau `canonical_key`). Field regulasi resmi yang diperkaya (`provenance = "official"`): `eprel_registration_number`, `energy_class`, `energy_kwh_year`, `noise_dba`, serta khusus kulkas `net_capacity_l`, `fridge_capacity_l`, dan `freezer_capacity_l` (tetap menghormati `locked_fields`). **Tidak pernah membuat baris produk baru dari EPREL.**
  - `RunSourceConnectorJob("structured_feed")` — **harian** (connector `StructuredFeedConnector` membaca file/URL JSON dari `PICAPARE_FEED_SOURCE` yang langsung mengikuti skema `CanonicalProductPayload[]`, termasuk auth bearer opsional bila berasal dari URL privat; setiap `images[].source_url` otomatis diunduh & di-mirror ke S3 lewat `actions::media::mirror_from_url` *(keputusan desain)*).
  - `RecalculateCategoryScoresJob` — otomatis di-dispatch setiap kali satu `sync_run` menghasilkan create/update.
- Semua task dapat dipicu manual lewat CLI (`laravel picapare:sync <connector>`) atau MCP tool `trigger_sync`.

### Kontrak `SourceConnector` (`src/services/ingestion/mod.rs`)
Trait async Rust yang menerima konfigurasi & HTTP client, mengembalikan daftar `CanonicalProductPayload` (termasuk `source_name`, `external_id`, `gtin`, `brand_slug`, `model_code`, `category_slug`, `name`, `specs`, `provenance`, `variants`, `images`, `reviews`).

### Algoritma Deduplikasi 3-Lapis (`src/actions/ingestion.rs`)
Setiap record diproses dalam transaksi SQLite:
1. Cari `product_external_refs(source_name, external_id)`.
2. Jika tidak ketemu dan `gtin` ada, cari `products.gtin`.
3. Jika tidak ketemu, cari `products.canonical_key` (`normalize(brand_slug) + ":" + normalize(model_code)`).
4. Jika produk sudah ada: hitung `source_hash` (SHA-256 payload kanonik). Jika sama dengan `product_external_refs.source_hash`, increment `items_skipped` dan lanjutkan.
5. Saat update: **lewati seluruh key yang tercatat di `products.locked_fields`** (data hasil kurasi admin/MCP tidak tertimpa sync otomatis).
6. Upsert varian berdasarkan `(product_id, slug)` atau `gtin`; upsert gambar dengan mengunduh `source_url` via `actions::media::mirror_from_url` (dedup lewat `(product_id, content_hash)` di S3); upsert review berdasarkan `(product_id, canonical_url)`.
7. **Invarian gambar wajib:** produk baru dari sync otomatis yang tidak menyertakan gambar tetap disimpan sebagai `status = 'draft'` (tidak pernah langsung `published`).
8. Catat ringkasan ke `sync_runs` (`items_processed`, `items_created`, `items_updated`, `items_skipped`, `error_summary`).

---

## 9. Admin MCP Server (`src/mcp/`)

### Transport, Keamanan & Kompatibilitas AI Harness
- **Dual transport, satu dispatcher:**
  - **Streamable HTTP (`POST/GET/DELETE /mcp`):** mematuhi spesifikasi **MCP `2025-03-26`**, JSON-RPC 2.0, dilindungi request guard `admin_token` (`Authorization: Bearer <token>`, verifikasi hash SHA-256 terhadap `admin_api_tokens`, cek `expires_at`, dan verifikasi `user.role == 'admin'`), header `Mcp-Session-Id` opsional, **CORS terkonfigurasi** (`PICAPARE_MCP_ALLOWED_ORIGINS`) untuk koneksi remote AI harness, serta rate limiter.
  - **Stdio CLI (`laravel mcp:serve`):** menjalankan handler JSON-RPC yang sama lewat `stdin`/`stdout` untuk integrasi agen lokal.
- **Kompatibilitas AI Harness:** Dirancang langsung untuk dipasang ke **Muse, Grok bot, OpenClaw, Hermes, Claude Desktop/Code, dan Cursor**. Setiap tool menyediakan `inputSchema` JSON Schema ketat lengkap dengan deskripsi field & contoh nilai valid. Halaman Web Admin `/admin/mcp-tokens` menyediakan tombol buat/cabut token sekaligus **generator snippet konfigurasi siap salin** (format HTTP Bearer & stdio).
- **Auditability:** setiap pemanggilan tool mencatat log terstruktur (`tool_name`, `actor_user_id`, `token_name`, `status`).

### Kontrak 11 Tools MCP
Seluruh tool memanggil fungsi di `src/actions/*` yang sama dengan HTTP handler dan scheduler:

1. `list_categories` — mengembalikan pohon kategori (`parent_id`, `is_comparable`, `slug`, `name`).
2. `get_category_spec_schema` — menerima `category_slug`, mengembalikan `spec_groups`, `spec_definitions` (beserta `key`, `data_type`, `unit`, `polarity`, `enum_rank_map`), dan `scoring_presets` agar agen tidak mengarang key spek. *(Keputusan desain: penambahan kategori/spec_group/spec_definition baru dilakukan lewat migrasi/seeder agar integritas skema & kalkulasi skor terjaga.)*
3. `upsert_product` — validasi ketat terhadap `spec_definitions`, **auto-upsert `brands` bila `brand_slug` belum ada** *(keputusan desain)*, dedup kanonik (`gtin` / `canonical_key`), menerima array opsional `benchmarks[]`, menandai field yang diedit manual ke `locked_fields`, menegakkan invarian `>= 1` gambar saat `status = "published"`, dan menghitung ulang skor.
4. `upsert_product_variant` — menambah/memperbarui varian (`spec_overrides`, `is_default`, `base_price_usd_cents`, `regional_prices`) dan menghitung ulang skor varian.
5. `manage_product_images` — aksi `add | reorder | set_primary | delete`; menerima `source_url` resmi (`https://`, otomatis diunduh dengan SSRF guard + validasi MIME/ukuran 5MB, **dikompresi otomatis ke WebP maks 1600px**, lalu **disimpan ke S3** via `actions::media::mirror_from_url`) **atau** payload `data_base64` + `mime_type` (`image/jpeg|png|webp|avif`, maks 5MB, dikompresi ke WebP dan disimpan ke **S3**); menolak penghapusan gambar terakhir jika produk berstatus `published`.
6. `manage_product_reviews` — aksi `upsert | delete`; menormalisasi `canonical_url`, mengekstrak `platform` (`youtube`, `tiktok`, `instagram`, `article`, `other`) dan `embed_id`, dedup per `(product_id, canonical_url)`.
7. `upsert_blog_post` — membuat/memperbarui artikel dengan konten `LocalizedText`, `blog_category_slug`, `tag_slugs`, `cover_image_url`, `related_product_ids`, dan `related_comparison_slug`.
8. `manage_blog_taxonomy` — upsert `blog_categories` dan `blog_tags`.
9. `upsert_featured_comparison` — membuat/memperbarui `comparisons` bertanda `is_featured` beserta `title` terlokalisasi untuk ditampilkan di Landing Page & Category Page *(keputusan desain)*.
10. `trigger_sync` — memicu `exchange_rates`, `eprel`, atau `structured_feed` sync (mode sync/queue) dan mengembalikan `sync_run_id`.
11. `list_sync_runs` — menampilkan riwayat & metrik `sync_runs` terbaru.

---

## 10. UI Design System, Bun, Motion & Animated ASCII Footer

### Toolchain JS: Bun
- Migrasi dari npm ke **Bun**: hapus `package-lock.json`, hasilkan `bun.lock`.
- Semua script `package.json`, dev flow, dan GitHub Actions CI menggunakan `bun install`, `bun run`, dan `bunx`.
- `vite-plus` dan Tailwind CSS v4 tetap berjalan bersama `@inertiajs/vite`.

### UI Primitives: shadcn/ui Base UI (`base-lyra`)
- Inisialisasi menggunakan `bunx --bun shadcn@latest init` dengan `components.json`:
  - `"style": "base-lyra"` (primitive `@base-ui/react`, estetika tajam/boxy cocok dengan monospace dan data teknis).
  - `"rsc": false`, `"tsx": true`.
  - `"tailwind": { "config": "", "css": "resources/css/app.css", "cssVariables": true }`.
  - `"aliases": { "components": "@/components", "utils": "@/lib/utils", "ui": "@/components/ui", "lib": "@/lib", "hooks": "@/hooks" }`.

### Zero Border-Radius Invariant (`0px` Flat Boxy)
- Di `resources/css/app.css`: setel `--radius: 0px;` dan override seluruh token radius (`--radius-sm`, `--radius-md`, `--radius-lg`, `--radius-xl`, `--radius-2xl`, `--radius-full`) untuk komponen UI menjadi `0px` (atau gunakan class `rounded-none` eksplisit di setiap primitive shadcn yang ditambahkan).
- Audit komponen shadcn setelah instalasi agar nol class `rounded-sm|md|lg|xl|full` tersisa pada tombol, card, dialog, drawer, select, tab, badge, input, tooltip, progress bar, dan grafik SVG.
- **Identitas Visual:** Terinspirasi *Swiss technical blueprint* + *Laravel Rust*:
  - Light canvas `#F7F7F5`, surface `#FFFFFF`, border hairline `#D8D8D2`, tinta `#141413`.
  - Dark canvas `#0C0C0B`, surface `#141413`, border hairline `#2B2B28`, tinta `#EEEEEC`.
  - Aksen primer rust/vermilion `#D94E2A`.
  - Tipografi: `Instrument Sans` (UI), `Instrument Serif` (display accent), `JetBrains Mono` (angka spek, skor, harga, metadata, ASCII), `IBM Plex Sans Arabic` (AR), `Noto Sans JP` (JA).
- **Always-On Image Fallback (`<ProductImage />`):** setiap gambar produk, thumbnail varian, cover blog, dan thumbnail review wajib dirender lewat komponen bersama `resources/js/components/ui/product-image.tsx`. Bila URL kosong atau memicu `onError`, komponen otomatis beralih ke fallback SVG flat `0px` bernuansa skematik blueprint (sesuai kategori/monogram produk) tanpa *layout shift*.

### Sistem Animasi (`laravel.com/rust` + In & Out)
- Library: `motion` (`motion/react`) dengan easing mekanis tajam `EASE_MECHANICAL = [0.22, 1, 0.36, 1]` (durasi `0.25–0.45s`, tanpa efek bouncy/spring lembek).
- **Section In & Out (`<MotionSection>`):** Membungkus setiap section pada Landing Page, Standalone Category Page, Product Detail, Compare, dan Blog. Menggunakan viewport tracking dua arah (`viewport={{ once: false, amount: 0.15 }}`) + transisi opacity/translateY/stepped hairline reveal sehingga section menganimasikan **masuk (`in`)** saat memasuki layar dan **keluar (`out`)** saat ditinggalkan.
- **UI & View In/Out:** `<AnimatePresence mode="wait">` pada pergantian tab mode mobile (`2-Up Focus` ↔ `Ranking Card`), variant switch, perubahan panel grafik, tambah/hapus slot compare `2–10`, dialog/drawer/popover Base UI (`data-[starting-style]` / `data-[ending-style]`), serta transisi konten antar halaman Inertia.
- **Aksesibilitas:** `<MotionConfig reducedMotion="user">` membungkus root app React; animasi otomatis dinonaktifkan saat `prefers-reduced-motion: reduce`.

### Animated ASCII Footer (`<AsciiFooter />`)
- Tampil konsisten di seluruh halaman publik (Main Landing, Category, Product Detail, Compare, Blog) bergaya terminal-blueprint:
  - Grid `<pre aria-hidden="true">` berisi wordmark **`PICAPARE`** + pola shimmer/lattice ASCII monospaced (`·`, `:`, `+`, `#`, `=`, `/`, `\`) yang beranimasi halus.
  - Digerakkan `requestAnimationFrame` di-throttle `12–15 fps` (hemat CPU & baterai).
  - Memakai `IntersectionObserver` untuk **otomatis pause** ketika footer di luar viewport, dan merender frame statis bersih saat `prefers-reduced-motion: reduce` aktif.
  - Bagian bawah menampilkan readout metadata sistem ala `laravel.com/rust` (locale/dir aktif, mata uang aktif, kurs terakhir disinkronkan, status connector) serta kolom tautan kategori, compare populer, dan blog.

---

## 11. Dokumentasi `AGENTS.md` & Project Rules (Prinsip *Writing for Agents*)

Di fase awal implementasi, dokumentasi agen disusun ringkas dengan *progressive disclosure* dan *single source of truth*:
- **`AGENTS.md`** (selalu dimuat):
  - Stack & perintah aktual (`bun`, `bunx`, `cargo test`, `laravel`, `cargo clippy --all-targets`).
  - Peta struktur proyek yang sudah disesuaikan (termasuk `src/actions/`, `src/mcp/`, `src/services/ingestion/`, `resources/js/components/`).
  - Invarian keras singkat (flat `0px` radius, shadcn Base UI `base-lyra`, CSS logical properties RTL, `>= 1` gambar untuk publish, `null != 0`, reuse `src/actions/*` untuk HTTP/Scheduler/MCP, dedup kanonik + `locked_fields`).
  - *Context pointers* tajam menuju `.agents/rules/*.md` dan `.agents/skills/*/SKILL.md`.
- **`.agents/rules/design-system.md`:** detail aturan `base-lyra` (`@base-ui/react`), audit `rounded-none`, token warna/tipografi, RTL logical properties, `<MotionSection>` in/out, `<AsciiFooter />`, dan aturan grafik adaptif 2–10 item.
- **`.agents/rules/domain-and-data.md`:** kontrak `spec_definitions`, merge `product_variants`, `variant_regional_prices` + 6 mata uang, algoritma scoring `null != 0`, invarian gambar wajib & mirroring S3 (+ SSRF guard), normalisasi link review YT/TikTok/IG, dan aturan `LocalizedText`.
- **`.agents/rules/admin-mcp-and-sync.md`:** autentikasi Web Admin (`ensure_admin`), protokol MCP `2025-03-26` (Streamable HTTP + stdio) untuk Muse/Grok bot/OpenClaw/Hermes/Claude/Cursor, token auth SHA-256, kontrak 11 tools, `EprelConnector` *enrich-only*, `SourceConnector`, dedup 3-lapis, dan proteksi `locked_fields`.

---

## 12. Deployment Docker

Picapare dideploy sebagai container Docker terpadu dengan volume persisten untuk file SQLite WAL dan media lokal dev/fallback:
- **`Dockerfile` (multi-stage):** stage 1 (`oven/bun`) menjalankan `bun install --frozen-lockfile && bun run build:ssr`; stage 2 (`rust`) membangun binary release (`cargo build --release`); stage 3 (`debian:bookworm-slim`) hanya membawa binary release, `public/`, `resources/views/`, `bootstrap/ssr/`, `docker/entrypoint.sh`, serta runtime `ca-certificates` & `curl` untuk healthcheck.
- **`.dockerignore`:** mengecualikan `target/`, `node_modules/`, `.git/`, `.worktrees/`, `.env`, dan file database lokal `storage/app/*.sqlite*`.
- **`docker/entrypoint.sh`:** membuat direktori `storage/app` dan `storage/logs`, menjalankan `./picabooth-compare migrate --force` (atau perintah override bila container dipakai sebagai `queue` / `scheduler`), lalu `exec` proses utama.
- **`docker-compose.yml`:** mendefinisikan service `app` (`SERVER_HOST=0.0.0.0`, `SERVER_PORT=8000`, healthcheck `GET /up`), `queue` (`./picabooth-compare queue:work`), `scheduler` (`./picabooth-compare schedule:work`), seluruhnya berbagi volume persisten `picapare_storage:/app/storage` untuk SQLite WAL, ditambah profil opsional `s3` (`minio`) untuk pengujian S3-compatible lokal.

---

## 13. What's Left to the Builder

Hal-hal berikut sengaja diserahkan kepada implementer tanpa perlu kembali ke pengguna:
- Nilai presisi palet warna 10 seri grafik & rasio kontras light/dark selama lulus **WCAG AA**.
- Teks copywriting UI (4 bahasa: `id`, `en`, `ja`, `ar`) dan data seed representatif (minimal **6 produk per leaf-category MVP** dengan **spesifikasi asli, foto produk asli dari sumber resmi/terverifikasi yang diunduh & disimpan ke penyimpanan S3/media kita (`>= 2` gambar per produk), dan link review asli YT/TikTok/IG (`>= 1` per produk)**). Pengujian otomatis (`cargo test`) tetap menggunakan fake HTTP + local/in-memory storage disk agar deterministik tanpa akses internet.
- Implementasi internal komponen grafik (custom SVG + `motion` direkomendasikan agar nol dependency berat, SSR-safe, dan presisi `0px` radius; alternatif Recharts diperbolehkan selama memenuhi seluruh aturan grafik adaptif & `0px` radius).
- Pola animasi karakter ASCII spesifik di footer (selama memuat wordmark `PICAPARE`, `<= 15 fps`, `aria-hidden`, pause offscreen & reduced-motion).
- Detail provider S3-compatible produksi (AWS S3 / Cloudflare R2 / MinIO dikonfigurasi via `AWS_*` & `AWS_URL` di `.env`; disk `public` sebagai fallback dev lokal).
- Ukuran halaman paginasi, TTL cache Redis untuk skor/kurs/search, dan detail factory pengujian Rust (`#[laravel::test]`).
