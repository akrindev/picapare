# Admin, MCP & Ingestion Sync Rules

## Web Admin Auth

- Protect all `/admin/*` routes except `/admin/login` with session auth plus `ensure_admin` (`user.role == 'admin'`).
- Provide zero public registration; provision admin users via seeder or `laravel picapare:admin --email=... --password=...`.
- Web Admin, Scheduler, and Admin MCP all delegate mutations to `src/actions/*` to share validation, dedup, compression, and publish invariants.

## Admin MCP Server (`src/mcp/`)

- Dual transport sharing one JSON-RPC 2.0 dispatcher implementing MCP `2025-03-26`:
  - Streamable HTTP: `POST/GET/DELETE /mcp` guarded by `admin_token` (`Authorization: Bearer <token>`, optional `Mcp-Session-Id`, configured `PICAPARE_MCP_ALLOWED_ORIGINS` CORS, rate limiting).
  - Stdio CLI: `laravel mcp:serve`.
- Token security (`admin_api_tokens`): store only SHA-256 hex `token_hash`; display plaintext once on creation; verify `expires_at` and owning `user.role == 'admin'`; update `last_used_at`.
- Emit structured audit logs per tool call (`tool_name`, `actor_user_id`, `token_name`, `status`).
- Ship strict JSON Schema `inputSchema` definitions compatible with Muse, Grok bot, OpenClaw, Hermes, Claude, and Cursor. Expose copyable HTTP Bearer and stdio snippets on `/admin/mcp-tokens`.

### 11 MCP Tools

1. `list_categories` — tree with `parent_id`, `is_comparable`, `slug`, `name`.
2. `get_category_spec_schema` — `spec_groups`, `spec_definitions`, `scoring_presets` for a leaf category.
3. `upsert_product` — validate specs against `spec_definitions`, auto-upsert missing brands, dedup by `gtin`/`canonical_key`, accept optional `benchmarks[]`, lock manually edited fields in `locked_fields`, enforce `>= 1` image on `published`, recompute scores.
4. `upsert_product_variant` — upsert variant, `spec_overrides`, `is_default`, `base_price_usd_cents`, `regional_prices`, recompute scores.
5. `manage_product_images` — `add | reorder | set_primary | delete`; accept `https://` `source_url` (SSRF-guarded mirror + WebP compression to S3) or `data_base64` + `mime_type` (5 MB max, compressed to S3); block deleting the last image of a `published` product.
6. `manage_product_reviews` — `upsert | delete`; normalize `canonical_url`, parse `platform`/`embed_id`, dedup per `(product_id, canonical_url)`.
7. `upsert_blog_post` — localized Markdown post with category, tags, cover, related products, and comparison slug.
8. `manage_blog_taxonomy` — upsert `blog_categories` and `blog_tags`.
9. `upsert_featured_comparison` — upsert `is_featured` comparisons with localized titles.
10. `trigger_sync` — run or enqueue `exchange_rates`, `eprel`, or `structured_feed`; return `sync_run_id`.
11. `list_sync_runs` — inspect recent `sync_runs` history and counters.

## Scheduled Ingestion & Deduplication (`src/services/ingestion/`, `src/actions/ingestion.rs`)

- Schedules in `src/console/mod.rs` (`#[schedule::tasks]`):
  - `SyncExchangeRatesJob` — daily from `PICAPARE_FX_API_URL` (default `https://open.er-api.com/v6/latest/USD`, optional `PICAPARE_FX_API_KEY`). Keep last saved rates on failure.
  - `RunSourceConnectorJob("eprel")` — weekly, **enrich-only** for existing `smart-tvs` and `refrigerators` matched via `product_external_refs("eprel", id)`, `gtin`, or `canonical_key`. Enrich only regulatory fields (`eprel_registration_number`, `energy_class`, `energy_kwh_year`, `noise_dba`, plus refrigerator capacities `net_capacity_l`, `fridge_capacity_l`, `freezer_capacity_l`) with `provenance = "official"`. Never insert new product rows from EPREL.
  - `RunSourceConnectorJob("structured_feed")` — daily from `PICAPARE_FEED_SOURCE` (`CanonicalProductPayload[]`, optional Bearer auth); mirror `images[].source_url` to S3.
  - `RecalculateCategoryScoresJob` — dispatch after any `sync_run` with creates or updates.
- 3-layer canonical dedup per SQLite transaction:
  1. `product_external_refs(source_name, external_id)`.
  2. `products.gtin` (when present).
  3. `products.canonical_key` (`normalize(brand_slug):normalize(model_code)`).
- Skip unchanged payloads when `source_hash` matches `product_external_refs.source_hash`.
- On update, skip every key listed in `products.locked_fields`.
- Keep newly synced products without images as `status = "draft"`.
- Record counts (`items_processed`, `items_created`, `items_updated`, `items_skipped`, `error_summary`) in `sync_runs`.
