# Analytics and Search Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give admins working analytics and discovery settings with visitor consent.

**Architecture:** One saved settings record feeds an authenticated editor and the public rendering path. Public pages manage consent and measurement, with server-visible discovery metadata.

**Tech Stack:** Laravel for Rust 0.4, SQLite, Inertia 3, React 19, TypeScript.

**Spec:** [Analytics and search](../specs/2026-12-25-analytics-search-design.md)

## Global Constraints

Keep the admin guard, action mutation path, square controls and logical layout. Locales: en, id, ja, ar. No third-party tracking before consent or on admin pages. Test without live provider traffic.

## Review Focus

1. Invalid IDs and pasted scripts must leave saved values intact.
2. Disabled providers must stay absent from public configuration.
3. Metadata must handle punctuation and script delimiters.
4. Sitemaps must exclude drafts and avoid query variations.
5. Repeat renders, consent withdrawal and single-item comparisons must not send extra events.

### Task 1: Admin settings

- [ ] In `tests/analytics_search.rs`, test admin-only GET and PUT `/admin/settings`, defaults, persistence, disabled IDs and invalid input. Run `cargo test --test analytics_search` to see failure.
- [ ] Add `database/migrations/2026_12_25_000001_create_site_settings_table.rs`, `src/actions/site_settings.rs` and `src/http/handlers/admin/settings.rs`. Register modules and routes. Expose a typed `SiteSettings` record with provider switches, IDs, verification, localized description and structured data switch.
- [ ] Add `resources/js/pages/Admin/Settings.tsx` and link from `resources/js/layouts/AdminLayout.tsx`. Check errors, saved values and mobile access.
- [ ] Run the feature tests and `bun run types:check`, then checkpoint the settings change.

### Task 2: Search and GEO

- [ ] Extend `tests/analytics_search.rs` with initial HTML, locale, escaping, structured product/article and sitemap assertions. Verify failures.
- [ ] Wire public settings through `src/http/middleware/handle_inertia_requests.rs`; serve metadata on first response and subsequent visits via `resources/js/layouts/PublicLayout.tsx`. Use trusted origin and published data.
- [ ] Add `src/http/handlers/sitemap.rs` and register `/sitemap.xml` before locale routes. Verify with `cargo test --test analytics_search` and checkpoint.

### Task 3: Consent and events

- [ ] Test inactive defaults, opt-in, deduplication, comparison threshold and withdrawal with fake providers in `tests/analytics.test.ts`. Run `bun test tests/analytics.test.ts` for the failure.
- [ ] Add `resources/js/lib/analytics.ts` and `resources/js/components/layout/TrackingConsent.tsx` to the public layout. Only load enabled providers after consent. Use a revisitable localized choice and unload trackers on withdrawal.
- [ ] Run event tests, Rust feature tests, typecheck and build. Check desktop/mobile admin and public pages in a browser, verify disabled/declined behavior and inspect the diff before the final checkpoint.
