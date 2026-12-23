# Domain & Data Rules

## Database & Spec Schema

- Default engine is SQLite in WAL mode (`database-sqlite` feature, `busy_timeout=5000`, `synchronous=normal`), with JSON columns, B-Tree indexes, partial unique indexes (`WHERE is_default = 1`, `WHERE is_primary = 1 AND variant_id IS NULL`), and expression unique indexes (`COALESCE(variant_id, 0)`).
- Dynamic filtering on `base_specs` uses `json_extract(base_specs, '$.<key>')` strictly allow-listed against `spec_definitions.is_filterable = 1`.
- Category tree: top-level comparable leaves (`smartphones`, `laptops`), plus non-comparable parents `hardware` (`cpus`, `gpus`) and `home-appliances` (`smart-tvs`, `refrigerators`). Compare sessions strictly contain 2–10 items from one leaf category (1 item renders compare with an empty Slot #2 prompt).
- Keep schema-driven design: new categories and specs live in `categories`, `spec_groups`, and `spec_definitions` rows without table migrations.

## Variants, Pricing & Currency

- Effective variant specs: `deep_merge(product.base_specs, variant.spec_overrides)` computed server-side via `actions::variants::effective_specs`.
- Variant gallery ordering: images matching `variant_id == active_variant.id` first, then shared product images (`variant_id IS NULL`).
- Supported currencies: `IDR`, `EUR`, `USD`, `JPY`, `SAR`, `AED`.
- Store canonical price as `product_variants.base_price_usd_cents`. Optional per-currency overrides live in `variant_regional_prices.amount_minor` (`IDR` and `JPY` whole units; `USD`, `EUR`, `SAR`, `AED` cents/halala/fils).
- Display precedence: `variant_regional_prices` override (`is_regional_override: true`) → latest `exchange_rates` conversion from USD (`is_regional_override: false`, show subtle *est.*).
- Format via `Intl.NumberFormat`: `0` decimals for `IDR`/`JPY`, `2` decimals for `USD`/`EUR`/`SAR`/`AED`.

## Localization (`LocalizedText`)

- `LocalizedText` stores `{ "id"?: string, "en"?: string, "ja"?: string, "ar"?: string }` in JSON.
- Fallback order: `requested_locale` → `en` → `id` → first non-empty value.
- Locale resolution order: URL prefix `/{locale}` → cookie `picapare_locale` → Geo-IP header (`CF-IPCountry`, `X-Vercel-IP-Country`, `X-Country-Code`) → `Accept-Language` → `en`.
- Currency resolution order: `?currency=` query → cookie `picapare_currency` → Geo-IP header → locale default (`id→IDR`, `ja→JPY`, `ar→SAR`, `en→USD`) → `USD`.

## Scoring Engine (`src/actions/scoring.rs`)

- Normalize per `spec_definitions.norm_config` (`linear`, `log`, or `percentile` over the pool of default variants of `published` products in the same leaf category).
- `null != 0`: exclude missing values from the denominator and renormalize weights across available metrics in the group. Always expose `data_completeness` (`0..100`).
- Server computes `0..100` per-group scores; clients recompute preset totals immediately from `scoring_presets`.
- `Value` preset is computed dynamically client-side from Balanced score divided by log of active price relative to category median, so variant or currency changes update rankings immediately.
- Surface provenance badges (`OFFICIAL`, `LAB`, `BENCH`, `EST`) from `products.spec_provenance`.

## Media Pipeline, Invariants & SSRF Guard (`src/actions/media.rs`)

- Published invariant: transitioning to or saving `status = "published"` fails if `product_images` count is `0`; deleting the last image of a `published` product fails validation.
- Compression (`compress_image`): decode upload or mirrored image with `image`, proportionally downscale if width `> 1600px` (never upscale), encode to WebP (`~82` quality; optimized JPEG fallback only if WebP encoding fails), and compute SHA-256 `content_hash` from compressed bytes.
- Storage disk (`PICAPARE_MEDIA_DISK`): `s3` in production (`products/{category_slug}/{product_slug}/{content_hash}.webp`, `blog/{post_slug}/{content_hash}.webp`); `public` fallback for local dev/tests without S3 credentials.
- Upload guard: validate `image` MIME (`jpeg|png|webp|avif`) and max `5120 KB`.
- Remote mirror SSRF guard (`mirror_from_url`): accept only `https://`, resolve DNS and reject private/loopback/link-local/metadata IPs, bound redirects, check `Content-Type`, cap download at 5 MB, deduplicate by `(product_id, content_hash)`. Never serve raw external hotlinks on `published` products.

## External Reviews & Benchmarks

- Normalize `product_reviews.canonical_url` by stripping tracking params (`utm_*`, `si`, `fbclid`); deduplicate by `(product_id, canonical_url)`.
- Parse `platform` (`youtube|tiktok|instagram|article|other`) and `embed_id`. Render click-to-embed facades (`0px` radius) with no third-party iframe/script before user click; YouTube defaults thumbnail to `https://i.ytimg.com/vi/{embed_id}/hqdefault.jpg`.
- Store benchmarks in `product_benchmarks` deduplicated on `(product_id, COALESCE(variant_id, 0), suite, metric, source)`.
