# Picapare MVP Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build Picapare MVP — a global multi-category product comparison platform (`2..=10` items) with standalone category/product pages, live variant switching, adaptive flat-boxy charts, 4-language RTL + 6-currency pricing, blog CMS, S3 compressed image mirroring with always-on UI fallback, scheduled enrich-only/feed ingestion with 3-tier deduplication, Web Admin panel (`/admin`), and an AI-harness-ready Admin MCP server (`2025-03-26`).

**Architecture:** Single `laravel-rust` 0.4 modular monolith (`database-sqlite`, `redis`, `sqs`, `s3`) backed by **SQLite (WAL mode)** hybrid relational + `JSON` schema registry (`spec_definitions`), packaged for **Docker** deployment. All mutation paths (Web Admin, public share endpoint, Scheduler/Jobs, and dual-transport MCP HTTP/stdio) share `src/actions/*`. The Inertia v3 + React 19 + Tailwind v4 frontend uses Bun, shadcn/ui Base UI (`base-lyra`, `0px` radius), `motion/react` section in/out animations, and a throttled animated ASCII footer.

**Tech Stack:** Rust (`laravel-rust` 0.4, Tokio, Serde, `image`, `webp`, `sha2`, `hex`, `url`, `base64`, `rust_decimal`), **SQLite (WAL mode, `JSON` + partial/expression unique indexes)**, S3-compatible object storage, **Docker / Docker Compose**, Bun 1.4+, React 19, TypeScript, Inertia v3 (SSR-ready), Tailwind CSS v4, `vite-plus`, shadcn/ui Base UI (`@base-ui/react`, `base-lyra`), `motion` (`motion/react`).

**Spec:** [2026-12-21-picapare-mvp-design.md](file:///home/salju/project/picabooth-compare/docs/superpowers/specs/2026-12-21-picapare-mvp-design.md)

## Global Constraints

- Strict zero border-radius (`--radius: 0px`, `rounded-none`) on every UI component, modal, badge, input, tooltip, progress bar, and chart bar.
- UI primitives use `shadcn/ui` with Base UI (`@base-ui/react`, `components.json` style `base-lyra`) and JS tooling uses **Bun** (`bun.lock`, remove `package-lock.json`).
- 4 UI languages (`id`, `en`, `ja`, `ar` with zero-flicker server-side RTL `dir="rtl"` and Tailwind CSS logical properties `ms-*`/`me-*`/`ps-*`/`pe-*`/`start-*`/`end-*`/`text-start`/`border-s`/`border-e`) and 6 currencies (`IDR`, `EUR`, `USD`, `JPY`, `SAR`, `AED`) auto-detected from Geo-IP headers + `Accept-Language` with cookie override.
- Every `published` product requires `>= 1` image; all uploaded/mirrored images are decoded, downscaled proportionally if `width > 1600px`, compressed to WebP (quality ~82, optimized JPEG fallback), hashed after compression, and stored in S3 (`PICAPARE_MEDIA_DISK=s3`, fallback `public` in dev/tests); UI always renders `<ProductImage />` flat `0px` SVG fallback on missing URL or `onError`.
- Compare supports `2..=10` items strictly within 1 leaf-category; radar charts never render `> 4` unspotlighted polygons; mobile `< 768px` uses `2-Up Focus` + `Ranking Card` (never 10 horizontal columns).
- Scoring treats `null != 0` (renormalize weights over available metrics and display `data_completeness %`); `Value` preset is computed client-side from active currency price and balanced score.
- All mutations (Web Admin, Admin MCP HTTP/stdio, Scheduler) reuse `src/actions/*`; `EprelConnector` is strictly **enrich-only** (`smart-tvs`, `refrigerators`); `locked_fields` are never overwritten by automated sync.
- Follow `laravel-rust` conventions: consult bundled docs via `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`, declare all new modules in `src/lib.rs`, keep model + enum + policy + factory in one `src/models/<domain>.rs` file, forward-only migrations, `laravel::now()`, `#[laravel::test]` with `refresh_database()`.

## Review Focus

- SSRF (`http://`, `127.0.0.1`, `169.254.169.254`), invalid MIME/corrupt bytes, or oversized (`> 5 MB`) image URL passed to `actions::media::mirror_from_url` → rejected before any storage write (tested in Task 5).
- Missing or broken image URL (`404`/S3 error) in UI → `<ProductImage />` swaps to flat `0px` architectural SVG fallback via `onError` with zero layout shift or broken-img icon (tested in Task 1 & 11).
- Tampered compare URL (`?items=` mixing leaf categories, `< 2` or `> 10` items, duplicate slugs) → mixed categories rejected cleanly, duplicates collapsed, count capped at `10` (tested in Task 8).
- Arabic RTL (`ar`, `dir="rtl"`) + regional currency override (`AED`/`IDR`) + live `Value` preset & `Delta Mode` → root HTML renders `dir="rtl"`, decimal formatting exact (`0` for `IDR`/`JPY`, `2` for `USD`/`EUR`/`SAR`/`AED`), logical borders/margins preserved (tested in Task 4 & 13).
- Repeated scheduled sync after admin edits via Web Admin or MCP → unchanged `source_hash` skips (`0` created), every `locked_fields` key stays intact, and `EprelConnector` creates `0` new rows for unknown GTINs (tested in Task 6 & 7).

## File Structure Map

| Layer | Path | Responsibility |
| --- | --- | --- |
| Agent docs | `AGENTS.md`, `.agents/rules/{design-system,domain-and-data,admin-mcp-and-sync}.md` | Concise repo rules, stack commands, hard invariants, context pointers |
| Config | `src/config/picapare.rs`, `src/config/mod.rs`, `.env.example` | FX endpoint, EPREL endpoint, feed source, media disk, GeoIP headers, MCP CORS/limits |
| Migrations | `database/migrations/2026_12_21_*` | Forward-only SQLite schema for all tables + B-Tree & partial/expression unique indexes |
| Deployment | `Dockerfile`, `.dockerignore`, `docker/entrypoint.sh`, `docker-compose.yml` | Multi-stage Docker production build + persistent SQLite WAL storage volume |
| Models | `src/models/{user,admin_api_token,exchange_rate,category,brand,spec_schema,product,product_media,comparison,blog,sync_run,mod}.rs` | Models, `LocalizedText`, enums, policies, factories |
| Actions | `src/actions/{localization,exchange_rates,media,reviews,variants,products,scoring,ingestion,admin_tokens,comparisons,blog,mod}.rs` | Single source of truth for business logic across HTTP, Admin, Scheduler, MCP |
| Ingestion | `src/services/ingestion/{mod,eprel,structured_feed}.rs` | `SourceConnector` trait, enrich-only EU EPREL client, JSON feed reader |
| Jobs | `src/jobs/{sync_exchange_rates,mirror_product_image,run_source_connector,recalculate_category_scores,mod}.rs` | Async retryable queue jobs |
| MCP | `src/mcp/{mod,protocol,tools}.rs`, `src/http/handlers/mcp.rs` | MCP `2025-03-26` JSON-RPC 2.0 dispatcher & 11 strict tools |
| Console | `src/console/{mod,sync_run,admin_create,token_create,mcp_serve}.rs` | Scheduler + CLI commands (`picapare:sync`, `picapare:admin`, `mcp:token`, `mcp:serve`) |
| Middleware | `src/http/middleware/{resolve_locale_and_currency,handle_inertia_requests,ensure_admin,mod}.rs` | Geo-IP/locale/currency resolution, SSR RTL root props, admin guard |
| Public HTTP | `src/http/handlers/{home,categories,products,comparisons,shared_comparisons,preferences,search,blog_posts,mod}.rs` | Public Inertia & search handlers |
| Admin HTTP | `src/http/handlers/admin/{sessions,dashboard,products,variants,images,reviews,benchmarks,blog_posts,blog_taxonomies,comparisons,sync_runs,mcp_tokens,mod}.rs` | Session-protected `/admin/*` CRUD handlers |
| Seeders | `database/seeders/{mod,admin_and_fx,categories_and_specs,catalog,blog_and_featured}.rs` | Idempotent MVP catalog (6 leaf categories, ≥36 real products, reviews, blog) |
| UI Shell | `resources/js/{lib,types,layouts,components/ui,components/motion,components/layout}/` | Bun + shadcn Base UI `base-lyra` `0px`, `<ProductImage />`, `<MotionSection />`, `<AsciiFooter />`, Compare Dock |
| UI Pages | `resources/js/pages/{Home,Categories/Show,Products/Show,Compare/Show,Blog/*,Admin/*}.tsx` | Public, standalone, compare 2–10 + charts, blog, and Web Admin pages |

---

### Task 1: Agent Docs, Bun Migration, Rust Crates, shadcn Base UI (`base-lyra`, `0px`) & `<ProductImage />`

**Files:**
- Modify: `AGENTS.md`, `Cargo.toml`, `package.json`, `.github/workflows/ci.yml`, `resources/css/app.css`, `resources/views/app.html`
- Delete: `package-lock.json`
- Create: `.agents/rules/design-system.md`, `.agents/rules/domain-and-data.md`, `.agents/rules/admin-mcp-and-sync.md`, `components.json`, `resources/js/lib/utils.ts`, `resources/js/components/ui/*`, `resources/js/components/ui/product-image.tsx`

**Interfaces:**
- Produces:
  - `resources/js/lib/utils.ts`: `cn(...inputs: ClassValue[]): string`
  - `resources/js/components/ui/product-image.tsx`: `<ProductImage src={string | null | undefined} alt={string} categorySlug={string} className?={string} priority?={boolean} />` (renders flat `0px` architectural SVG fallback when `!src` or `onError`)
  - Base UI shadcn primitives (`button`, `input`, `textarea`, `label`, `badge`, `card`, `dialog`, `sheet`, `select`, `tabs`, `switch`, `separator`, `tooltip`, `scroll-area`, `dropdown-menu`, `table`, `skeleton`) — all `rounded-none`

- [ ] **Step 1: Update `AGENTS.md` and create `.agents/rules/{design-system,domain-and-data,admin-mcp-and-sync}.md`**
  Follow `writing-for-agents`: keep `AGENTS.md` lean with updated `bun`/`cargo`/`laravel` commands, directory map (`src/actions/`, `src/mcp/`, `src/services/ingestion/`, `resources/js/components/`), hard invariants, and sharp context pointers into `.agents/rules/*.md` and `.agents/skills/*/SKILL.md`.

- [ ] **Step 2: Update `Cargo.toml` dependencies**
  Add `"s3"` to `laravel-rust` features (keep `"database-sqlite"` already switched in baseline: `["database-sqlite", "redis", "sqs", "s3"]`), and add `image = { version = "0.25", default-features = false, features = ["jpeg", "png", "webp"] }`, `webp = "0.3"` (or `image` WebP encoding if supported — verify exact encoder API before Step 5), `sha2 = "0.10"`, `hex = "0.4"`, `url = "2"`, `base64 = "0.22"`, `rust_decimal = { version = "1", features = ["serde-with-str"] }`, `ipnet = "2"`. Keep `[lib] name = "app"`.

- [ ] **Step 3: Migrate JS toolchain to Bun and install frontend dependencies**
  Remove `package-lock.json`, update `.github/workflows/ci.yml` from `npm` to `bun install --frozen-lockfile` / `bun run`, and run:
  ```bash
  rm -f package-lock.json && bun install && bun add @base-ui/react class-variance-authority clsx tailwind-merge lucide-react motion react-markdown remark-gfm
  ```
  Verify `bun.lock` exists and `package-lock.json` does not.

- [ ] **Step 4: Initialize shadcn/ui Base UI (`base-lyra`), enforce `0px` radius & RTL fonts**
  - Create `components.json` with `"style": "base-lyra"`, `"rsc": false`, `"tsx": true`, `"tailwind": { "config": "", "css": "resources/css/app.css", "cssVariables": true }`, `"aliases": { "components": "@/components", "utils": "@/lib/utils", "ui": "@/components/ui", "lib": "@/lib", "hooks": "@/hooks" }`.
  - Add `resources/js/lib/utils.ts` (`cn`).
  - Update `resources/views/app.html` to load `Instrument Sans`, `Instrument Serif`, `JetBrains Mono`, `IBM Plex Sans Arabic`, and `Noto Sans JP`, and render `<html lang="{{ locale | default(value='en') }}" dir="{{ dir | default(value='ltr') }}">`.
  - Update `resources/css/app.css` with Tailwind v4 `@theme` design tokens from Spec Section 10: `--radius: 0px`, `--radius-sm: 0px`, `--radius-md: 0px`, `--radius-lg: 0px`, `--radius-xl: 0px`, `--radius-2xl: 0px`, `--radius-full: 0px`, light (`#F7F7F5` / `#FFFFFF` / `#D8D8D2` / `#141413`), dark (`#0C0C0B` / `#141413` / `#2B2B28` / `#EEEEEC`), accent (`#D94E2A`).
  - Install shadcn components via `bunx --bun shadcn@latest add button input textarea label badge card dialog sheet select tabs switch separator tooltip scroll-area dropdown-menu table skeleton` and replace every remaining `rounded-(sm|md|lg|xl|2xl|full)` with `rounded-none`.

- [ ] **Step 5: Create `<ProductImage />` with always-on flat `0px` SVG fallback**
  Create `resources/js/components/ui/product-image.tsx`: keeps internal `failed` state keyed on `src` (reset when `src` changes), renders `<img loading={priority ? 'eager' : 'lazy'} decoding="async" onError={() => setFailed(true)} />` inside a `relative overflow-hidden bg-muted rounded-none` box; when `!src || failed`, renders a category-specific architectural wireframe SVG (`smartphones`, `laptops`, `cpus`, `gpus`, `smart-tvs`, `refrigerators`, default blueprint grid) plus monogram `alt.slice(0, 2).toUpperCase()`.

- [ ] **Step 6: Verify toolchain, zero-radius invariant & builds**
  Run:
  ```bash
  cargo check --all-targets && bun run types:check && bun run check && bun run build && (! grep -rnE "rounded-(sm|md|lg|xl|2xl|full)" resources/js/components/ui/) && echo "ZERO_RADIUS_OK"
  ```
  Expected: exits 0 and prints `ZERO_RADIUS_OK`.

- [ ] **Step 7: Commit**
  ```bash
  git add AGENTS.md .agents/rules/ Cargo.toml Cargo.lock package.json bun.lock .github/workflows/ci.yml components.json resources/css/app.css resources/views/app.html resources/js/lib/utils.ts resources/js/components/ui/ && git rm --cached package-lock.json 2>/dev/null || true && git commit -m "chore: setup Bun, shadcn Base UI base-lyra (0px), agent rules, and ProductImage fallback"
  ```

---

### Task 2: `PicapareConfig` & SQLite Forward-Only Migrations (All Schema Tables)

**Files:**
- Create: `src/config/picapare.rs`, `database/migrations/2026_12_21_000001_...` through `2026_12_21_000009_...`, `tests/schema_constraints.rs`
- Modify: `src/config/mod.rs`, `.env.example`, `src/testing.rs`

**Interfaces:**
- Produces:
  - `src/config/picapare.rs`: `#[config::section] pub struct Picapare` with fields `media_disk: String` (`PICAPARE_MEDIA_DISK`, default `"public"` in local, `"s3"` in prod), `fx_api_url: String` (default `"https://open.er-api.com/v6/latest/USD"`), `fx_api_key: Option<String>`, `eprel_api_base: String` (default `"https://eprel.ec.europa.eu/api"`), `feed_source: Option<String>`, `feed_bearer_token: Option<String>`, `geo_ip_headers: Vec<String>`, `eu_country_codes: Vec<String>`, `mcp_allowed_origins: Vec<String>`, `mcp_rate_limit_per_min: u32`
  - All SQLite tables matching Spec Section 6 (`users.role`, `admin_api_tokens`, `exchange_rates`, `categories`, `brands`, `spec_groups`, `spec_definitions`, `products`, `product_variants`, `variant_regional_prices`, `product_images`, `product_reviews`, `product_benchmarks`, `product_external_refs`, `sync_runs`, `comparisons`, `blog_categories`, `blog_tags`, `blog_posts`, `blog_post_tag`)

- [ ] **Step 1: Write failing schema constraint test (`tests/schema_constraints.rs`)**
  Test via raw `db::query` inside `#[laravel::test]`:
  - `partial_unique_and_expression_indexes_exist`: checks `sqlite_master` (`type = 'index'`) for B-Tree indexes on `products (category_id, status)`, partial unique index on `product_variants (product_id) WHERE is_default = 1`, partial unique index on `product_images (product_id) WHERE is_primary = 1 AND variant_id IS NULL`, unique `(product_id, content_hash)` on `product_images`, unique `(product_id, canonical_url)` on `product_reviews`, unique `(source_name, external_id)` on `product_external_refs`, and expression unique index on `product_benchmarks` (`COALESCE(variant_id, 0)`). Also inserts duplicate default variants / duplicate primary images / duplicate review URLs to verify SQLite rejects them.

- [ ] **Step 2: Run test to verify it fails**
  Run: `cargo test --test schema_constraints`
  Expected: FAIL (missing tables / indexes).

- [ ] **Step 3: Create `src/config/picapare.rs`, register in `src/config/mod.rs`, update `.env.example` & `src/testing.rs`**
  Add `PICAPARE_*` variables to `.env.example` and keep `("DB_CONNECTION", "sqlite")`, `("DATABASE_URL", "sqlite::memory:")`, and override `("PICAPARE_MEDIA_DISK", "public")` in `src/testing.rs` so tests stay deterministic without S3 credentials.

- [ ] **Step 4: Generate and implement forward-only SQLite migrations under `database/migrations/`**
  Check `<docs>/migrations.md` & `<docs>/schema.md` for exact `laravel-rust` 0.4 builders (`table.json(...)`, `tx.execute(...)` for SQLite partial/expression unique indexes). Group cleanly:
  1. `add_role_to_users_and_create_admin_api_tokens`
  2. `create_exchange_rates_table`
  3. `create_categories_and_brands_tables`
  4. `create_spec_schema_tables` (`spec_groups`, `spec_definitions`)
  5. `create_products_and_variants_tables` (`products` + B-Tree index `(category_id, status)`, `product_variants` + partial unique `is_default = 1`, `variant_regional_prices`)
  6. `create_product_media_reviews_and_benchmarks_tables` (`product_images` with `source_url` & `content_hash` + partial unique `is_primary = 1 AND variant_id IS NULL`, `product_reviews`, `product_benchmarks`)
  7. `create_ingestion_tables` (`product_external_refs`, `sync_runs`)
  8. `create_comparisons_table`
  9. `create_blog_tables` (`blog_categories`, `blog_tags`, `blog_posts`, `blog_post_tag`)

- [ ] **Step 5: Run schema constraint tests**
  Run: `cargo test --test schema_constraints`
  Expected: PASS.

- [ ] **Step 6: Commit**
  ```bash
  git add src/config/picapare.rs src/config/mod.rs .env.example src/testing.rs database/migrations/ tests/schema_constraints.rs && git commit -m "feat: add Picapare config and SQLite schema migrations"
  ```

---

### Task 3: Core Models, `LocalizedText`, Enums, Policies & Factories

**Files:**
- Create: `src/models/{admin_api_token,exchange_rate,category,brand,spec_schema,product,product_media,comparison,blog,sync_run}.rs`, `tests/models_localization.rs`
- Modify: `src/models/user.rs`, `src/models/mod.rs`, `src/lib.rs`

**Interfaces:**
- Produces:
  - `Locale` enum (`Id`, `En`, `Ja`, `Ar`) with `as_str(&self) -> &'static str`, `dir(&self) -> &'static str`, `from_str_opt(&str) -> Option<Self>`
  - `Currency` enum (`Idr`, `Eur`, `Usd`, `Jpy`, `Sar`, `Aed`) with `as_str(&self) -> &'static str`, `minor_decimals(&self) -> u8` (`0` for `Idr`/`Jpy`, `2` otherwise), `from_str_opt(&str) -> Option<Self>`
  - `LocalizedText` (`#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, db::Json)]`) with `resolve(&self, locale: Locale) -> &str` (fallback `requested -> en -> id -> first_non_empty`)
  - All `#[model]` structs, domain enums (`UserRole`, `ProductStatus`, `SpecDataType`, `SpecPolarity`, `ReviewPlatform`, `SyncStatus`, `BlogStatus`), `#[policy]` structs (`AdminPolicy`), and `#[factory]` builders for tests
  - `src/lib.rs` declares `pub mod actions; pub mod jobs; pub mod mcp; pub mod services;` (create minimal empty `mod.rs` stubs so Rust compiles every module immediately)

- [ ] **Step 1: Write failing tests in `tests/models_localization.rs`**
  - `localized_text_resolves_with_deterministic_fallback` (`ar` missing → `en`, `en` missing → `id`, both missing → `ja`).
  - `currency_minor_decimals_and_locale_direction_match_spec` (`ar` → `rtl`, others → `ltr`; `IDR`/`JPY` → `0`, `USD`/`EUR`/`SAR`/`AED` → `2`).
  - `factories_create_connected_product_graph_in_db` (category, brand, spec group/def, product, default variant, image, review).

- [ ] **Step 2: Run test to verify it fails**
  Run: `cargo test --test models_localization`
  Expected: FAIL (models/types missing).

- [ ] **Step 3: Implement models, policies, factories, and `src/lib.rs` module declarations**
  Keep each model, its enums, policy, and factory together in its owning `src/models/<domain>.rs` file and re-export from `src/models/mod.rs`. Update `User` in `src/models/user.rs` with `role: UserRole` (`#[default]`) and `is_admin(&self) -> bool`.

- [ ] **Step 4: Run test to verify it passes**
  Run: `cargo test --test models_localization`
  Expected: PASS.

- [ ] **Step 5: Commit**
  ```bash
  git add src/models/ src/lib.rs src/actions/mod.rs src/jobs/mod.rs src/mcp/mod.rs src/services/mod.rs tests/models_localization.rs && git commit -m "feat: add core models, LocalizedText, enums, policies, and factories"
  ```

---

### Task 4: Localization, Geo-IP Middleware, Zero-Flicker RTL & 6-Currency FX Pricing

**Files:**
- Create: `src/actions/localization.rs`, `src/actions/exchange_rates.rs`, `src/jobs/sync_exchange_rates.rs`, `src/http/middleware/resolve_locale_and_currency.rs`, `src/http/handlers/preferences.rs`, `src/http/handlers/home.rs`, `tests/localization_and_currency.rs`
- Modify: `src/actions/mod.rs`, `src/jobs/mod.rs`, `src/http/middleware/mod.rs`, `src/http/middleware/handle_inertia_requests.rs`, `src/http/handlers/mod.rs`, `src/routes/web.rs`, `src/app.rs`

**Interfaces:**
- Consumes: `Locale`, `Currency`, `ExchangeRate`, `Picapare` config
- Produces:
  - `actions::localization::ResolvedPreferences { pub locale: Locale, pub currency: Currency, pub dir: &'static str }`
  - `actions::localization::resolve_from_headers(url_locale: Option<&str>, query_currency: Option<&str>, cookie_locale: Option<&str>, cookie_currency: Option<&str>, country_code: Option<&str>, accept_lang: Option<&str>, config: &Picapare) -> ResolvedPreferences`
  - `actions::exchange_rates::sync_from_provider(client: &HttpClient, config: &Picapare) -> laravel::Result<usize>`
  - `actions::exchange_rates::resolve_variant_price(base_price_usd_cents: i64, regional_overrides: &[(Currency, i64)], rates: &HashMap<Currency, Decimal>, target: Currency) -> ResolvedPrice` (`{ amount_minor: i64, currency: Currency, is_regional_override: bool }`)
  - `SyncExchangeRatesJob` (`#[job]`)
  - `POST /preferences` handler setting `picapare_locale` and `picapare_currency` cookies (Lax, 1 year)

- [ ] **Step 1: Write failing tests in `tests/localization_and_currency.rs`**
  - `root_redirects_by_geo_ip_headers_for_all_target_markets` (`ID→id`, `JP→ja`, `SA→ar`, `AE→ar`, `DE→en`, `US→en`) with `Vary` header check.
  - `arabic_page_renders_server_side_rtl_dir_in_root_html` (asserts `<html lang="ar" dir="rtl">`).
  - `manual_cookies_override_geo_ip_and_accept_language` (`CF-IPCountry: ID` + cookie `en`/`AED` → `en`/`AED`).
  - `regional_price_override_beats_fx_conversion_and_formats_minor_units` (`IDR`/`JPY` 0 decimals, `AED`/`SAR`/`EUR`/`USD` 2 decimals).
  - `sync_exchange_rates_job_upserts_five_currencies_and_survives_provider_failure` (using `client::fake()`).

- [ ] **Step 2: Run test to verify it fails**
  Run: `cargo test --test localization_and_currency`
  Expected: FAIL.

- [ ] **Step 3: Implement localization, FX sync, middleware, Inertia root view data & preferences handler**
  Check `<docs>/http-client.md` for `client::fake()` usage and `<docs>/inertia.md` for `with_view_data` / root view shared data (`locale`, `dir`, `currency`, `exchangeRates`). Register `ResolveLocaleAndCurrency` before `HandleInertiaRequests` in `src/app.rs`.

- [ ] **Step 4: Run test to verify it passes**
  Run: `cargo test --test localization_and_currency`
  Expected: PASS.

- [ ] **Step 5: Commit**
  ```bash
  git add src/actions/localization.rs src/actions/exchange_rates.rs src/actions/mod.rs src/jobs/sync_exchange_rates.rs src/jobs/mod.rs src/http/middleware/ src/http/handlers/preferences.rs src/http/handlers/mod.rs src/routes/web.rs src/app.rs tests/localization_and_currency.rs && git commit -m "feat: add Geo-IP localization, zero-flicker RTL, and 6-currency FX pricing"
  ```

---

### Task 5: Media Compression + S3 Mirroring (SSRF Guard), Reviews, Variants, Products & Scoring Actions

**Files:**
- Create: `src/actions/{media,reviews,variants,products,scoring}.rs`, `src/jobs/mirror_product_image.rs`, `tests/product_media_and_scoring.rs`
- Modify: `src/actions/mod.rs`, `src/jobs/mod.rs`

**Interfaces:**
- Consumes: `Product`, `ProductVariant`, `ProductImage`, `ProductReview`, `ProductBenchmark`, `SpecDefinition`, `SpecGroup`, `Brand`, `Picapare`
- Produces:
  - `actions::media::CompressedImage { pub bytes: Vec<u8>, pub ext: &'static str, pub mime_type: &'static str, pub content_hash: String }`
  - `actions::media::compress_image(raw: &[u8]) -> laravel::Result<CompressedImage>` (decodes via `image`, downscales proportionally if `width > 1600`, encodes WebP quality ~82 or optimized JPEG fallback, SHA-256 hash on compressed bytes)
  - `actions::media::assert_safe_public_url(raw_url: &str) -> laravel::Result<Url>` (`https` only; DNS resolve & reject loopback, private, link-local, multicast, unspecified, `169.254.169.254`)
  - `actions::media::store_product_image_bytes(product: &Product, variant_id: Option<u64>, raw: &[u8], source_url: Option<&str>, alt_text: LocalizedText, is_primary: bool, sort_order: i32, disk: &str) -> laravel::Result<ProductImage>`
  - `actions::media::mirror_from_url(product: &Product, variant_id: Option<u64>, source_url: &str, alt_text: LocalizedText, is_primary: bool, sort_order: i32, client: &HttpClient, disk: &str) -> laravel::Result<ProductImage>`
  - `actions::media::delete_image(image_id: u64) -> laravel::Result<()>` (blocks deleting last image on `published` product)
  - `actions::reviews::parse_review_url(raw_url: &str) -> laravel::Result<ParsedReviewUrl>` (`platform`, `canonical_url` stripped of `utm_*`/`si`/`fbclid`, `embed_id`, auto YouTube thumbnail)
  - `actions::reviews::upsert_review(product_id: u64, input: ReviewInput) -> laravel::Result<ProductReview>`
  - `actions::variants::effective_specs(base_specs: &serde_json::Value, overrides: &serde_json::Value) -> serde_json::Value`
  - `actions::variants::upsert_variant(product: &Product, input: VariantInput) -> laravel::Result<ProductVariant>`
  - `actions::products::upsert_product(input: UpsertProductInput) -> laravel::Result<Product>` (auto-upserts `brands`, validates specs against `spec_definitions`, enforces `>= 1` image before `published`, updates `locked_fields` when `lock_edited_fields == true`, upserts optional `benchmarks[]`)
  - `actions::scoring::recompute_category_scores(category_id: u64) -> laravel::Result<usize>` (`null != 0` weight renormalization, `percentile` pool over default variants of `published` products, writes `computed_scores` + `data_completeness`)

- [ ] **Step 1: Write failing tests in `tests/product_media_and_scoring.rs`**
  - `compress_image_downscales_oversized_png_to_webp_under_1600px`
  - `mirror_from_url_rejects_ssrf_non_https_bad_mime_and_oversized_payload_without_writing_storage` (asserts `storage::fake("public")` stays empty on `http://`, `https://127.0.0.1/x.png`, `https://169.254.169.254/x.png`, `text/html`, and `>5MB` responses)
  - `mirror_from_url_compresses_deduplicates_by_content_hash_and_stores_canonical_key`
  - `product_cannot_publish_without_images_and_cannot_delete_last_published_image`
  - `review_parser_normalizes_youtube_tiktok_instagram_urls_and_deduplicates`
  - `variant_merge_overrides_base_specs_without_mutating_product_base`
  - `scoring_treats_missing_specs_as_null_not_zero_and_uses_default_variant_percentile_pool`

- [ ] **Step 2: Run test to verify it fails**
  Run: `cargo test --test product_media_and_scoring`
  Expected: FAIL.

- [ ] **Step 3: Implement `media.rs`, `reviews.rs`, `variants.rs`, `products.rs`, `scoring.rs`, and `MirrorProductImageJob`**
  Note: also provide `actions::media::store_blog_cover_bytes` / `mirror_blog_cover` reusing `compress_image` and writing to `blog/{post_slug}/{content_hash}.webp`.

- [ ] **Step 4: Run test to verify it passes**
  Run: `cargo test --test product_media_and_scoring`
  Expected: PASS.

- [ ] **Step 5: Commit**
  ```bash
  git add src/actions/media.rs src/actions/reviews.rs src/actions/variants.rs src/actions/products.rs src/actions/scoring.rs src/actions/mod.rs src/jobs/mirror_product_image.rs src/jobs/mod.rs tests/product_media_and_scoring.rs && git commit -m "feat: add compressed S3 media mirroring, SSRF guard, reviews, variants, and anti-bias scoring"
  ```

---

### Task 6: Scheduled Ingestion (`EprelConnector` Enrich-Only + `StructuredFeedConnector`) & 3-Tier Dedup

**Files:**
- Create: `src/services/ingestion/{mod,eprel,structured_feed}.rs`, `src/actions/ingestion.rs`, `src/jobs/{run_source_connector,recalculate_category_scores}.rs`, `src/console/sync_run.rs`, `tests/ingestion_and_dedup.rs`
- Modify: `src/services/mod.rs`, `src/actions/mod.rs`, `src/jobs/mod.rs`, `src/console/mod.rs`

**Interfaces:**
- Consumes: `actions::products`, `actions::variants`, `actions::media::mirror_from_url`, `actions::reviews`, `actions::scoring::recompute_category_scores`, `ProductExternalRef`, `SyncRun`
- Produces:
  - `CanonicalProductPayload` struct (`source_name`, `external_id`, `gtin`, `brand_slug`, `brand_name`, `model_code`, `category_slug`, `name`, `summary`, `specs`, `provenance`, `variants`, `images`, `reviews`, `benchmarks`)
  - `SourceConnector` trait (`fn name(&self) -> &'static str`, `fn is_enrich_only(&self) -> bool`, `async fn fetch(&self, ctx: &IngestionContext) -> laravel::Result<Vec<CanonicalProductPayload>>`)
  - `actions::ingestion::run_connector(connector: &dyn SourceConnector, client: &HttpClient, disk: &str) -> laravel::Result<SyncRun>`
  - `RunSourceConnectorJob { pub connector: String }` & `RecalculateCategoryScoresJob { pub category_id: u64 }`
  - `src/console/mod.rs` schedules: `SyncExchangeRatesJob` (daily), `RunSourceConnectorJob("structured_feed")` (daily), `RunSourceConnectorJob("eprel")` (weekly)
  - CLI command `laravel picapare:sync <connector>` (`exchange_rates` | `eprel` | `structured_feed`)

- [ ] **Step 1: Write failing tests in `tests/ingestion_and_dedup.rs`**
  - `structured_feed_deduplicates_via_external_ref_gtin_and_canonical_key` (running twice yields `items_created = 0`, `items_skipped = N`, zero duplicate rows).
  - `sync_respects_locked_fields_edited_by_admin` (admin edits `name` & `specs.battery_mah`, sync runs with changed values → locked fields preserved, unlocked fields updated).
  - `eprel_connector_is_enrich_only_and_never_creates_new_products` (unknown GTIN creates `0` rows; matching TV/refrigerator updates only `eprel_registration_number`, `energy_class`, `energy_kwh_year`, `noise_dba`, fridge capacities with `provenance = "official"`).
  - `sync_keeps_products_without_images_in_draft_and_mirrors_valid_images_compressed`

- [ ] **Step 2: Run test to verify it fails**
  Run: `cargo test --test ingestion_and_dedup`
  Expected: FAIL.

- [ ] **Step 3: Implement `SourceConnector`, `EprelConnector`, `StructuredFeedConnector`, `actions::ingestion::run_connector`, jobs, scheduler & CLI**
  Implement exact 3-tier lookup (`product_external_refs` → `gtin` → `canonical_key`), canonical SHA-256 `source_hash` skip, `locked_fields` filter, and transaction boundary per record so one bad row records into `error_summary` and sets status `partial` without aborting valid rows.

- [ ] **Step 4: Run test to verify it passes**
  Run: `cargo test --test ingestion_and_dedup`
  Expected: PASS.

- [ ] **Step 5: Commit**
  ```bash
  git add src/services/ src/actions/ingestion.rs src/actions/mod.rs src/jobs/run_source_connector.rs src/jobs/recalculate_category_scores.rs src/jobs/mod.rs src/console/mod.rs src/console/sync_run.rs tests/ingestion_and_dedup.rs && git commit -m "feat: add scheduled ingestion, enrich-only EPREL connector, and 3-tier deduplication"
  ```

---

### Task 7: Admin MCP Server (`2025-03-26` Streamable HTTP + `laravel mcp:serve` Stdio)

**Files:**
- Create: `src/actions/admin_tokens.rs`, `src/actions/comparisons.rs`, `src/actions/blog.rs`, `src/console/{admin_create,token_create,mcp_serve}.rs`, `src/mcp/{protocol,tools}.rs`, `src/http/handlers/mcp.rs`, `tests/mcp_server.rs`
- Modify: `src/actions/mod.rs`, `src/mcp/mod.rs`, `src/console/mod.rs`, `src/http/handlers/mod.rs`, `src/routes/api.rs`, `src/app.rs`

**Interfaces:**
- Consumes: `actions::{products,variants,media,reviews,ingestion,blog,comparisons}`, `AdminApiToken`, `User`
- Produces:
  - `actions::admin_tokens::create_token(user_id: u64, name: &str, expires_at: Option<Timestamp>) -> laravel::Result<(AdminApiToken, String)>` (returns plaintext once; stores SHA-256 hash)
  - `actions::admin_tokens::verify_bearer(token: &str) -> laravel::Result<Option<(User, AdminApiToken)>>` (checks expiry + `user.is_admin()`)
  - `actions::admin_tokens::harness_snippets(endpoint_url: &str, token_placeholder: &str) -> serde_json::Value` (copy-ready configs for Muse, Grok bot, OpenClaw, Hermes, Claude Desktop/Code, Cursor — HTTP Bearer & stdio `laravel mcp:serve`)
  - `actions::comparisons::upsert_featured(...) -> laravel::Result<Comparison>` & `actions::blog::{upsert_post,upsert_category,upsert_tag}`
  - `mcp::dispatch_json_rpc(req: JsonRpcRequest, actor: &User, token_name: &str) -> Option<JsonRpcResponse>` implementing MCP `2025-03-26` (`initialize`, `notifications/initialized`, `tools/list`, `tools/call`) with all 11 tools from Spec Section 9
  - Routes: `POST /mcp`, `GET /mcp`, `DELETE /mcp` (Bearer auth + rate limit + configurable CORS for `PICAPARE_MCP_ALLOWED_ORIGINS`)
  - CLI: `laravel picapare:admin --email= --password= --name=`, `laravel mcp:token --email= --name=`, `laravel mcp:serve --email=`

- [ ] **Step 1: Write failing tests in `tests/mcp_server.rs`**
  - `mcp_rejects_missing_invalid_expired_and_non_admin_tokens` (`401` / `403`).
  - `mcp_initialize_and_tools_list_expose_all_11_tools_with_json_schemas`
  - `mcp_tools_call_upserts_product_variant_compressed_image_review_blog_and_featured_comparison` (covers both `source_url` via `client::fake()` and `data_base64` on `manage_product_images`, dedup on repeat `upsert_product`, and blocks deleting last image of `published` product).
  - `mcp_trigger_sync_and_list_sync_runs_work_end_to_end`

- [ ] **Step 2: Run test to verify it fails**
  Run: `cargo test --test mcp_server`
  Expected: FAIL.

- [ ] **Step 3: Implement `admin_tokens.rs`, `comparisons.rs`, `blog.rs`, `src/mcp/`, `src/http/handlers/mcp.rs`, CLI commands & routes**
  Every tool logs structured tracing fields (`tool_name`, `actor_user_id`, `token_name`, `status`). Return clear MCP `isError: true` payloads on domain validation failures (e.g., publishing without image, unknown spec key).

- [ ] **Step 4: Run test to verify it passes**
  Run: `cargo test --test mcp_server`
  Expected: PASS.

- [ ] **Step 5: Commit**
  ```bash
  git add src/actions/admin_tokens.rs src/actions/comparisons.rs src/actions/blog.rs src/actions/mod.rs src/mcp/ src/console/ src/http/handlers/mcp.rs src/http/handlers/mod.rs src/routes/api.rs src/app.rs tests/mcp_server.rs && git commit -m "feat: add AI-harness-ready Admin MCP server (HTTP 2025-03-26 + stdio) with 11 tools"
  ```

---

### Task 8: Public Routes & Handlers (Landing, Category, Product Detail, Compare 2–10, Share, Search, Blog)

**Files:**
- Create: `src/http/handlers/{categories,products,comparisons,shared_comparisons,search,blog_posts}.rs`, `tests/public_pages.rs`
- Modify: `src/http/handlers/home.rs` (add `show` for `GET /{locale}` alongside Task 4's root redirect; remove `welcome.rs`), `src/http/handlers/mod.rs`, `src/routes/web.rs`, `src/routes/api.rs`

**Interfaces:**
- Consumes: `actions::{localization,exchange_rates,variants,comparisons,blog}`, all public models
- Produces:
  - `GET /` → `302` redirect to `/{resolved_locale}`
  - `GET /{locale}` → Inertia `"Home"` (categories tree, featured comparisons, latest products, latest blog posts)
  - `GET /{locale}/c/{category}` → Inertia `"Categories/Show"` (hub sub-categories if `!is_comparable`, else hero config, filterable `spec_definitions`, filtered products with effective prices/scores/primary image, featured comparisons, related blog posts)
  - `GET /{locale}/p/{product}?variant=` → Inertia `"Products/Show"` (full gallery with variant images prioritized, all variants, active effective specs + provenance badges, reviews, benchmarks, nearest rivals, scoring presets)
  - `GET /{locale}/compare/{category}?items=slug1[:var1],...` → Inertia `"Compare/Show"` (`2..=10` items strictly in 1 leaf category; `1` item shows prompt for slot #2; duplicates collapsed; `> 10` capped to 10; mixed leaf category returns clean redirect/422 error message)
  - `GET /{locale}/compare/s/{short_slug}` → renders `"Compare/Show"` from stored `Comparison` and increments `views_count`
  - `POST /compare/share` → JSON `{ short_slug, url }` (reuses existing `items_hash`)
  - `GET /api/search?q=&category=&limit=` → JSON `{ products, categories }` (rate limited)
  - `GET /{locale}/blog`, `/{locale}/blog/category/{slug}`, `/{locale}/blog/tag/{slug}`, `/{locale}/blog/{post}` → Inertia `"Blog/Index"` & `"Blog/Show"`

- [ ] **Step 1: Write failing tests in `tests/public_pages.rs`**
  - `home_and_standalone_category_pages_render_expected_inertia_props_and_filters`
  - `product_detail_switches_variant_specs_price_and_prioritizes_variant_image`
  - `compare_validates_mixed_categories_collapses_duplicates_and_caps_at_ten_items`
  - `share_endpoint_reuses_short_slug_for_identical_items_hash`
  - `search_api_and_blog_category_tag_pages_work`

- [ ] **Step 2: Run test to verify it fails**
  Run: `cargo test --test public_pages`
  Expected: FAIL.

- [ ] **Step 3: Implement public handlers and register routes in `src/routes/web.rs` & `src/routes/api.rs`**
  Eager-load relations (`.with(...)`) on all list queries; use deterministic `order_by` with unique `id` tie-breaker on pagination. Only serve `status == published` products and blog posts on public routes.

- [ ] **Step 4: Run test to verify it passes**
  Run: `cargo test --test public_pages`
  Expected: PASS.

- [ ] **Step 5: Commit**
  ```bash
  git add src/http/handlers/ src/routes/ tests/public_pages.rs && git commit -m "feat: add public landing, category, product detail, compare 2-10, search, and blog routes"
  ```

---

### Task 9: Web Admin Auth (`ensure_admin`) & Full Admin CRUD Handlers (`/admin/...`)

**Files:**
- Create: `src/http/middleware/ensure_admin.rs`, `src/http/handlers/admin/{mod,sessions,dashboard,products,variants,images,reviews,benchmarks,blog_posts,blog_taxonomies,comparisons,sync_runs,mcp_tokens}.rs`, `tests/admin_web.rs`
- Modify: `src/http/middleware/mod.rs`, `src/http/handlers/mod.rs`, `src/routes/web.rs`

**Interfaces:**
- Consumes: `auth.attempt(...).throttle(Limit::per_minute(5))`, `User::is_admin()`, `actions::*`
- Produces:
  - `EnsureAdmin` middleware (guests redirect to `/admin/login`; authenticated non-admin returns `403`)
  - Full route group under `/admin` matching Spec Section 4 (`sessions`, `dashboard`, `products`, `variants`, `images` [multipart `UploadedFile` + URL mirror to S3], `reviews`, `benchmarks`, `blog_posts`, `blog_taxonomies`, `comparisons`, `sync_runs`, `mcp_tokens` [with `harness_snippets`])

- [ ] **Step 1: Write failing tests in `tests/admin_web.rs`**
  - `guest_is_redirected_to_admin_login_and_non_admin_gets_403`
  - `admin_login_throttles_after_five_failed_attempts`
  - `admin_can_crud_product_variant_compressed_upload_url_mirror_review_and_benchmark`
  - `admin_cannot_publish_product_without_image_or_delete_last_published_image`
  - `admin_can_manage_blog_featured_comparisons_sync_and_mcp_tokens`

- [ ] **Step 2: Run test to verify it fails**
  Run: `cargo test --test admin_web`
  Expected: FAIL.

- [ ] **Step 3: Implement `ensure_admin.rs`, `src/http/handlers/admin/*`, and register `/admin` routes**
  Annotate login handler with `#[laravel::auth::page(login)]`. Keep handlers lean — delegate all domain writes/checks to `src/actions/*` and return `inertia::flash` + `redirect!(...)`.

- [ ] **Step 4: Run test to verify it passes**
  Run: `cargo test --test admin_web`
  Expected: PASS.

- [ ] **Step 5: Commit**
  ```bash
  git add src/http/middleware/ensure_admin.rs src/http/middleware/mod.rs src/http/handlers/admin/ src/http/handlers/mod.rs src/routes/web.rs tests/admin_web.rs && git commit -m "feat: add Web Admin auth and full CRUD handlers under /admin"
  ```

---

### Task 10: Seeders — 6 MVP Leaf Categories, Spec Schemas, ≥36 Real Products & Blog

**Files:**
- Create: `database/seeders/{admin_and_fx,categories_and_specs,catalog,blog_and_featured}.rs`, `tests/seeders.rs`
- Modify: `database/seeders/mod.rs`

**Interfaces:**
- Consumes: `actions::{products,variants,media::mirror_from_url,reviews,scoring,blog,comparisons}`
- Produces:
  - Idempotent seeders for:
    - Baseline admin (from `PICAPARE_ADMIN_EMAIL`/`PICAPARE_ADMIN_PASSWORD` env or dev default when `APP_ENV=local`) + baseline FX rates for all 6 currencies (`IDR`, `EUR`, `USD`, `JPY`, `SAR`, `AED`)
    - Parent categories (`hardware`, `home-appliances`) + 6 comparable leaf categories (`smartphones`, `laptops`, `cpus`, `gpus`, `smart-tvs`, `refrigerators`) with complete `spec_groups`, `spec_definitions`, `enum_rank_map`, `norm_config`, `landing_config`, and `scoring_presets`
    - **≥ 6 real products per leaf category (≥ 36 total)**, each with `>= 2` variants, regional prices, real specs/benchmarks, `>= 2` real verified official photos downloaded/compressed/stored via `actions::media::mirror_from_url` (with graceful local sample fallback only inside `tests/`), and `>= 1` real YT/TikTok/IG review link
    - 6+ featured comparisons + 3 blog categories, 8 tags, and 6 localized blog posts linked to seeded products/comparisons

- [ ] **Step 1: Write failing test in `tests/seeders.rs`**
  - `seeders_are_idempotent_and_populate_all_six_mvp_categories`: runs seeders twice inside a test with faked HTTP image fixture, asserts exact zero duplication, `>= 6` published products per leaf category, every published product has `>= 2` variants, `>= 1` compressed `product_images` row, `>= 1` `product_reviews` row, and non-null `computed_scores`.

- [ ] **Step 2: Run test to verify it fails**
  Run: `cargo test --test seeders`
  Expected: FAIL.

- [ ] **Step 3: Implement seeders under `database/seeders/`**
  Curate real, accurate product specs, official manufacturer image URLs (mirrored & compressed to S3/public disk during seeding), and verified YT/TikTok/IG review URLs. Run `recompute_category_scores` at the end of `catalog::seed()`.

- [ ] **Step 4: Run test to verify it passes**
  Run: `cargo test --test seeders`
  Expected: PASS.

- [ ] **Step 5: Commit**
  ```bash
  git add database/seeders/ tests/seeders.rs && git commit -m "feat: add idempotent seeders for 6 MVP categories, 36+ real products, and blog"
  ```

---

### Task 11: Frontend Core Shell, Motion In/Out, `<AsciiFooter />`, Compare Dock & Landing Pages

**Files:**
- Create: `resources/js/types/picapare.ts`, `resources/js/lib/{i18n,currency,compare-tray}.ts`, `resources/js/components/motion/{motion-section,page-transition}.tsx`, `resources/js/components/layout/{Header,SearchModal,CompareDock,AsciiFooter}.tsx`, `resources/js/layouts/PublicLayout.tsx`, `resources/js/pages/Home.tsx`, `resources/js/pages/Categories/Show.tsx`
- Modify: `resources/js/app.tsx`

**Interfaces:**
- Consumes: Inertia shared props (`locale`, `dir`, `currency`, `exchangeRates`, `categories`, `flash`)
- Produces:
  - `lib/currency.ts`: `formatPrice(variant, currency, rates, locale)` (`0` decimals for `IDR`/`JPY`, `2` for others)
  - `lib/compare-tray.ts`: `useCompareTray()` (multi-tray per leaf category in `localStorage`, max 10 items, add/remove/reorder/clear)
  - `<MotionSection>` (`motion/react` with `EASE_MECHANICAL = [0.22, 1, 0.36, 1]`, `viewport={{ once: false, amount: 0.15 }}` animating both **in** and **out**)
  - `<AsciiFooter />` (`PICAPARE` ASCII shimmer `<pre aria-hidden="true">`, throttled `12–15 fps`, `IntersectionObserver` pause offscreen, respects `prefers-reduced-motion`, readout bar with locale/dir/currency/last FX sync)
  - `PublicLayout`, `Home.tsx`, `Categories/Show.tsx` (using `<ProductImage />`, CSS logical properties, `0px` radius)

- [ ] **Step 1: Implement types, i18n dictionary (`id`, `en`, `ja`, `ar`), currency formatter, and compare-tray store**
- [ ] **Step 2: Implement `<MotionSection>`, `<PageTransition>`, `<Header>`, `<SearchModal>`, `<CompareDock>`, `<AsciiFooter />`, and `PublicLayout`**
- [ ] **Step 3: Implement `Home.tsx` (Main Landing) and `Categories/Show.tsx` (Standalone Category Landing + dynamic `is_filterable` sidebar/drawer)**
- [ ] **Step 4: Wrap `app.tsx` root in `<MotionConfig reducedMotion="user">`**
- [ ] **Step 5: Verify types, lint, zero-radius & build**
  Run:
  ```bash
  bun run types:check && bun run check && bun run build && (! grep -rnE "rounded-(sm|md|lg|xl|2xl|full)" resources/js/) && echo "ZERO_RADIUS_OK"
  ```
  Expected: PASS with `ZERO_RADIUS_OK`.
- [ ] **Step 6: Commit**
  ```bash
  git add resources/js/ && git commit -m "feat: add flat 0px public shell, motion in/out, ASCII footer, and landing pages"
  ```

---

### Task 12: Frontend Product Detail (1-per-1 + Live Variant Switcher + Reviews) & Blog Pages

**Files:**
- Create: `resources/js/components/product/{ImageGallery,VariantSwitcher,ScoreBreakdown,SpecTable,ReviewCards,BenchmarksPanel}.tsx`, `resources/js/pages/Products/Show.tsx`, `resources/js/components/blog/{MarkdownBody,RelatedCards}.tsx`, `resources/js/pages/Blog/{Index,Show}.tsx`

**Interfaces:**
- Consumes: `Products/Show` & `Blog/*` Inertia props, `<ProductImage />`, `<MotionSection />`, `formatPrice`, `useCompareTray`
- Produces:
  - Standalone Product Detail page with multi-image `<ImageGallery />`, `<VariantSwitcher />` (live Inertia visit `?variant=` preserving scroll), `<ScoreBreakdown />` (client-side use-case preset switcher + `Value`), `<SpecTable />` (provenance badges `OFFICIAL`/`LAB`/`BENCH`/`EST`), `<ReviewCards />` (click-to-embed facade for YouTube, clean link cards for TikTok/IG/articles, all `0px`), `<BenchmarksPanel />`, and nearest rivals
  - Blog Index (category/tag filters + pagination) and Show (`react-markdown` + `remark-gfm` safe body + `<RelatedCards />` outside Markdown)

- [ ] **Step 1: Implement product detail components and `resources/js/pages/Products/Show.tsx`**
- [ ] **Step 2: Implement blog components and `resources/js/pages/Blog/{Index,Show}.tsx`**
- [ ] **Step 3: Verify types, lint, zero-radius & build**
  Run:
  ```bash
  bun run types:check && bun run check && bun run build && (! grep -rnE "rounded-(sm|md|lg|xl|2xl|full)" resources/js/) && echo "ZERO_RADIUS_OK"
  ```
  Expected: PASS with `ZERO_RADIUS_OK`.
- [ ] **Step 4: Commit**
  ```bash
  git add resources/js/components/product/ resources/js/components/blog/ resources/js/pages/Products/ resources/js/pages/Blog/ && git commit -m "feat: add standalone product detail with variant switcher, review facades, and blog pages"
  ```

---

### Task 13: Frontend Compare Engine (2–10 Items) & Adaptive Chart Suite (`0px` Flat Boxy)

**Files:**
- Create: `resources/js/components/charts/{palette,SortedScoreBarChart,AdaptiveRadarOrHeatmap,TradeOffScatterPlot,SpecSparkbar}.tsx`, `resources/js/components/compare/{CompareToolbar,SlotHeader,DesktopCompareMatrix,MobileCompareView}.tsx`, `resources/js/pages/Compare/Show.tsx`

**Interfaces:**
- Consumes: `Compare/Show` Inertia props (`2..=10` items with variants, `specGroups`, `specDefinitions`, `scoringPresets`), `formatPrice`, `<ProductImage />`, `<MotionSection />`
- Produces:
  - 10-color colorblind-safe palette + `#1..#10` badges (`palette.ts`)
  - `<SortedScoreBarChart />` (2–10 items, all screens, `0px` bars)
  - `<AdaptiveRadarOrHeatmap />` (Radar overlay for `<= 4` items; auto-switches to **Score Heatmap Matrix** for `5–10` items + **Spotlight Radar** toggle keeping baseline + hovered/selected at 100% and others at 10% opacity)
  - `<TradeOffScatterPlot />` (selectable X/Y axes, default active Price vs Overall Score)
  - `<SpecSparkbar />` (`0px` inline micro-bar + winner badge + Delta Mode vs Baseline)
  - `<DesktopCompareMatrix />` (sticky header + inline variant switcher + frozen pinned baseline + `4–5` visible cols scrolling smoothly to 10 + quick-jump pills + tablet snap-scroll)
  - `<MobileCompareView />` (segmented toggle: **2-Up Focus** with Slot A lock/Slot B switcher ↔ **Ranking Card** vertical leaderboard with zero horizontal scroll)
  - Client-side live Use-Case Preset weighting + live `Value` score computation (`0` roundtrips)

- [ ] **Step 1: Implement `charts/*` suite (custom SSR-safe SVG + `motion`, strict `0px` radius, RTL-aware)**
- [ ] **Step 2: Implement `compare/*` toolbar, slot headers, desktop/tablet matrix, mobile `2-Up Focus` / `Ranking Card`, and `pages/Compare/Show.tsx`**
- [ ] **Step 3: Wire `POST /compare/share` button, inline variant switcher URL update, `Diff Only`, `Auto-Winner`, `Delta Mode`, `Search Spec`, and `AnimatePresence` transitions**
- [ ] **Step 4: Verify types, lint, RTL/currency/Value/Delta checks, zero-radius & build**
  Run:
  ```bash
  bun run types:check && bun run check && bun run build && (! grep -rnE "rounded-(sm|md|lg|xl|2xl|full)" resources/js/) && (! grep -rnE "\b(ml-|mr-|pl-|pr-|text-left|text-right|border-l|border-r)" resources/js/components/compare/ resources/js/components/charts/ resources/js/pages/Compare/) && echo "ZERO_RADIUS_AND_RTL_OK"
  ```
  Expected: PASS with `ZERO_RADIUS_AND_RTL_OK`. Manually sanity-check `dir="rtl"`, `AED`/`IDR` decimal precision, `Value` preset recompute, and `Delta Mode` on `?items=` with `2`, `4`, and `10` products.
- [ ] **Step 5: Commit**
  ```bash
  git add resources/js/components/charts/ resources/js/components/compare/ resources/js/pages/Compare/ && git commit -m "feat: add responsive 2-10 compare engine and adaptive 0px chart suite"
  ```

---

### Task 14: Frontend Web Admin Panel (`/admin/...`) & Full Verification Gate

**Files:**
- Create: `resources/js/layouts/AdminLayout.tsx`, `resources/js/pages/Admin/{Login,Dashboard}.tsx`, `resources/js/pages/Admin/Products/{Index,Form}.tsx`, `resources/js/pages/Admin/Blog/{Index,Form,Taxonomies}.tsx`, `resources/js/pages/Admin/{Comparisons/Index,Sync/Index,McpTokens/Index}.tsx`

**Interfaces:**
- Consumes: `/admin/*` Inertia props and routes from Task 9, shadcn Base UI `0px` primitives, `<ProductImage />`
- Produces:
  - Complete flat `0px` boxy Web Admin UI: Login, Dashboard, Products (dynamic spec form driven by `spec_definitions`, variant manager, image uploader + S3 URL mirror import + fallback preview, reviews manager, benchmarks manager), Blog & Taxonomies, Featured Comparisons, Sync History & Manual Trigger, and **MCP Tokens** page with copy-ready configuration snippets for **Muse, Grok bot, OpenClaw, Hermes, Claude, and Cursor**.

- [ ] **Step 1: Implement `AdminLayout`, `Login`, and `Dashboard`**
- [ ] **Step 2: Implement `Products/Index`, `Products/Form` (variants, images upload/mirror, reviews, benchmarks)**
- [ ] **Step 3: Implement `Blog/*`, `Comparisons/Index`, `Sync/Index`, and `McpTokens/Index` (with AI harness config snippet switcher)**
- [ ] **Step 4: Run full project verification gate**
  ```bash
  cargo fmt --check && cargo clippy --all-targets && cargo test && bun run types:check && bun run check && bun run build && bun run build:ssr && (! grep -rnE "rounded-(sm|md|lg|xl|2xl|full)" resources/js/) && echo "ALL_CHECKS_GREEN"
  ```
  Expected: exits 0 and prints `ALL_CHECKS_GREEN`.
- [ ] **Step 5: Commit**
  ```bash
  git add resources/js/layouts/AdminLayout.tsx resources/js/pages/Admin/ && git commit -m "feat: add Web Admin panel UI with S3 media uploader and MCP harness snippet generator"
  ```

---

### Task 15: Docker Production Deployment (`Dockerfile`, `.dockerignore`, `docker/entrypoint.sh`, `docker-compose.yml`)

**Files:**
- Create: `Dockerfile`, `.dockerignore`, `docker/entrypoint.sh`, `docker-compose.yml`

**Interfaces:**
- Consumes: Release binary (`target/release/picabooth-compare`), Vite + SSR assets (`public/build/`, `bootstrap/ssr/`), `resources/views/`, SQLite WAL path `storage/app/database.sqlite`
- Produces: Multi-stage Docker build + Compose stack (`app` with `/up` healthcheck, `queue`, `scheduler`, shared `picapare_storage:/app/storage` volume, optional `s3` MinIO profile)

- [ ] **Step 1: Write `.dockerignore`**
  Exclude `target/`, `node_modules/`, `.git/`, `.worktrees/`, `.superpowers/`, `.env`, `storage/app/*.sqlite*`, `storage/logs/*.log`.

- [ ] **Step 2: Write multi-stage `Dockerfile` and `docker/entrypoint.sh`**
  - Stage 1 (`oven/bun:1-slim` or `oven/bun:latest`): copy `package.json`, `bun.lock`, frontend sources, run `bun install --frozen-lockfile && bun run build:ssr`.
  - Stage 2 (`rust:bookworm` / matching rust-version): build release binary `cargo build --release --locked`.
  - Stage 3 (`debian:bookworm-slim`): install `ca-certificates`, `curl`; copy binary, `public/`, `resources/views/`, `bootstrap/ssr/`, `docker/entrypoint.sh`; create `/app/storage/{app,logs}`; expose `8000`; set `SERVER_HOST=0.0.0.0`, `SERVER_PORT=8000`, `DB_CONNECTION=sqlite`, `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000`; set `ENTRYPOINT ["/app/docker/entrypoint.sh"]`, `CMD ["/app/picabooth-compare"]`, `HEALTHCHECK` against `http://127.0.0.1:8000/up`.
  - `docker/entrypoint.sh` (`chmod +x`): ensure storage dirs exist; run `/app/picabooth-compare migrate --force` when starting the web server (`$1` equals `/app/picabooth-compare` with no subcommand), then `exec "$@"`.

- [ ] **Step 3: Write `docker-compose.yml`**
  Define `app`, `queue` (`command: ["/app/picabooth-compare", "queue:work"]`), `scheduler` (`command: ["/app/picabooth-compare", "schedule:work"]`) sharing named volume `picapare_storage:/app/storage`, plus optional `minio` service under `profiles: ["s3"]`.

- [ ] **Step 4: Verify syntax & Compose config**
  Run:
  ```bash
  bash -n docker/entrypoint.sh && (command -v docker >/dev/null && docker compose config -q && echo "COMPOSE_OK" || echo "DOCKER_NOT_INSTALLED_SYNTAX_CHECKED")
  ```
  Expected: exits 0 cleanly (and run `docker build` if Docker daemon is running).

- [ ] **Step 5: Commit**
  ```bash
  git add Dockerfile .dockerignore docker/entrypoint.sh docker-compose.yml && git commit -m "chore: add multi-stage Docker and Compose deployment setup for SQLite WAL"
  ```
