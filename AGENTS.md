# Picapare — Laravel for Rust Application

Full-stack multi-category product comparison platform built on `laravel-rust` 0.4, SQLite (WAL), S3-compatible object storage, Inertia v3 + React 19 + TypeScript + Tailwind CSS v4, Bun, and shadcn/ui Base UI (`base-lyra`).

## Project Layout

- `src/app.rs` — App configuration, migrations, auth guards (`session` + `admin_token`), routes, middleware, scheduler.
- `src/config/` — App configs including `picapare.rs` (FX API, EPREL endpoint, feed source, Geo-IP headers, default locale/currency, MCP CORS/rate limits).
- `src/routes/` — `web.rs`, `api.rs`, `channels.rs`.
- `src/http/middleware/` — `handle_inertia_requests.rs`, `resolve_locale_and_currency.rs`, `ensure_admin.rs`.
- `src/http/handlers/` — Lean resource-oriented public handlers and `admin/` handlers.
- `src/models/` — Domain models, enums, policies, and factories (one cohesive file per domain).
- `src/actions/` — Single reusable business-logic layer called by HTTP, Web Admin, Scheduler, and Admin MCP.
- `src/jobs/` — Queued jobs (`SyncExchangeRatesJob`, `RunSourceConnectorJob`, `RecalculateCategoryScoresJob`, `MirrorProductImageJob`).
- `src/services/ingestion/` — `SourceConnector` trait plus `eprel.rs` and `structured_feed.rs`.
- `src/mcp/` — Admin MCP server (`2025-03-26`, JSON-RPC 2.0, Streamable HTTP + stdio dispatcher).
- `src/console/` — Scheduled tasks and CLI commands (`mcp:serve`, `mcp:token`, `picapare:admin`, `picapare:sync`).
- `database/migrations/` — Forward-only SQLite migrations.
- `resources/js/pages/` — Inertia React pages (public + `Admin/`).
- `resources/js/components/` — `ui/` (Base UI `base-lyra` primitives + `<ProductImage />`), `compare/`, `charts/`, `product/`, `motion/`, `blog/`, `admin/`.
- `resources/js/lib/` — `cn` utility, i18n, currency formatting, scoring helpers.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Rust tests: `cargo test` (filter by name: `cargo test <pattern>`)
- App CLI: `laravel <command>` (or `cargo run -- <command>` if `laravel` CLI is absent)
- Rust lint/fmt: `cargo clippy --all-targets` / `cargo fmt`
- JS install: `bun install` (`bun.lock` is the sole lockfile)
- Frontend typecheck: `bun run types:check`
- Frontend lint/format: `bun run check` / `bun run check:fix`
- Frontend build: `bun run build` / `bun run build:ssr`

## Hard Invariants

- **Zero border-radius:** Every UI primitive, modal, badge, input, tooltip, progress bar, and chart bar stays `0px` (`rounded-none`).
- **Base UI (`base-lyra`):** Use `@base-ui/react` primitives via `shadcn/ui` (`components.json` style `base-lyra`), never Radix.
- **RTL logical styling:** Use Tailwind logical properties (`ms-*`, `me-*`, `ps-*`, `pe-*`, `start-*`, `end-*`, `text-start`, `text-end`, `border-s`, `border-e`).
- **Media invariant & S3 mirror:** A `published` product requires `>= 1` image; product/blog images are compressed to WebP (`<= 1600px`) and stored via `PICAPARE_MEDIA_DISK` (`s3` in prod, `public` fallback locally). Render every image via `<ProductImage />` with its flat `0px` SVG fallback.
- **SSRF guard:** Remote image mirroring permits only `https://`, blocks private/loopback/link-local/metadata IPs after DNS resolution, caps size at 5 MB, and checks MIME type.
- **Scoring honesty:** Missing spec values (`null`) renormalize group weights instead of scoring `0`.
- **Single mutation path:** Route HTTP, Web Admin, Scheduler, and MCP mutations through `src/actions/*`.
- **Ingestion safety:** Enforce 3-layer canonical dedup and preserve `products.locked_fields` on automated sync; `EprelConnector` is enrich-only for existing `smart-tvs` and `refrigerators`.

## Conventions

- Check installed `laravel-rust` Markdown docs first via `writing-laravel-rust-apps`; never guess APIs from PHP Laravel or other Rust frameworks.
- Check sibling files before adding code; keep a model's factory and policy in the same file as the model.
- Keep handlers resource-oriented (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`); extract focused sub-resource modules for non-CRUD operations.
- Write direct, idiomatic Rust with shallow modules and sparse comments reserved for non-obvious *why*.
- Write HTTP feature tests with subsystem fakes (`queue::fake`, `mail::fake`, fake HTTP, local storage) rather than network calls or framework-behavior tests.

## Rules (Read When Triggered)

- **UI components, styling, CSS tokens, RTL layout, motion, footer, or charts:** read `.agents/rules/design-system.md`.
- **Models, migrations, spec schemas, variants, pricing, FX, scoring, images, reviews, or `LocalizedText`:** read `.agents/rules/domain-and-data.md`.
- **Web Admin auth, MCP server/tokens/tools, `SourceConnector`, ingestion sync, or `locked_fields`:** read `.agents/rules/admin-mcp-and-sync.md`.

## Skills (Load When Triggered)

Load under `.agents/skills/<name>/SKILL.md`:

- `writing-laravel-rust-apps` — framework docs lookup, app layout, resource handlers, action functions, Rust style.
- `database-and-models` — models, typed queries, relations, migrations, schema builder, factories.
- `validation-and-input` — `Valid<T>`, `Query<T>`, authorization hooks, custom rules.
- `auth-and-authorization` — session/token auth, auth pages, `#[policy]`, permission checks.
- `queues-and-workflows` — queued jobs, workflows, events, listeners, scheduled tasks.
- `testing-laravel-rust-apps` — feature tests, factories, seeders, subsystem fakes.
- `inertia-frontend` — Inertia v3 + React + TypeScript pages, forms, shared props, Vite Plus.
- `upgrading-laravel-rust` — upgrading `laravel-rust` and migrating breaking changes.
