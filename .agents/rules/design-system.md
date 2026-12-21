# Design System Rules

## Visual Identity & Zero-Radius Invariant

Swiss technical blueprint meets `laravel.com/rust`.

- **Tokens (`resources/css/app.css`):**
  - Light: canvas `#F7F7F5`, surface `#FFFFFF`, border hairline `#D8D8D2`, ink `#141413`.
  - Dark: canvas `#0C0C0B`, surface `#141413`, border hairline `#2B2B28`, ink `#EEEEEC`.
  - Primary accent: rust/vermilion `#D94E2A`.
  - Radius tokens: set `--radius` and `--radius-{sm,md,lg,xl,2xl,full}` to `0px`.
- **Zero-radius audit:** Every primitive under `resources/js/components/ui/` and every custom card, badge, input, modal, tooltip, progress bar, and SVG chart bar uses `rounded-none`. After adding any shadcn component, replace every `rounded-(sm|md|lg|xl|2xl|full)` class with `rounded-none`.
- **Typography (`resources/views/app.html`):**
  - `Instrument Sans` (UI), `Instrument Serif` (display accent), `JetBrains Mono` (spec numbers, scores, prices, metadata, ASCII).
  - Script fallbacks: `IBM Plex Sans Arabic` (`ar`), `Noto Sans JP` (`ja`).

## Component Primitives

- Install UI primitives via `bunx --bun shadcn@latest add <name>` using `components.json` (`"style": "base-lyra"`, `@base-ui/react`, `"rsc": false`, `"tsx": true`).
- Use Base UI props (`render` composition, `data-[starting-style]` / `data-[ending-style]` transition states) rather than Radix `asChild`.
- Render every product photo, variant thumbnail, blog cover, and review thumbnail through `<ProductImage />` (`resources/js/components/ui/product-image.tsx`). Keep its `failed` state keyed on `src` so switching variants resets errors and renders the flat `0px` architectural SVG fallback without layout shift.

## Localization & RTL

- Supported locales: `id` (`ltr`), `en` (`ltr`), `ja` (`ltr`), `ar` (`rtl`).
- Keep `<html lang="{{ locale | default(value='en') }}" dir="{{ dir | default(value='ltr') }}">` server-rendered in `resources/views/app.html` for zero-flicker RTL.
- Use Tailwind CSS logical utilities exclusively: `ms-*`, `me-*`, `ps-*`, `pe-*`, `start-*`, `end-*`, `inset-s-*`, `inset-e-*`, `border-s`, `border-e`, `text-start`, `text-end`.
- Mirror directional icons (arrows, navigation chevrons) under `[dir="rtl"]`.

## Motion & Animated ASCII Footer

- Use `motion` (`motion/react`) with mechanical easing `EASE_MECHANICAL = [0.22, 1, 0.36, 1]` (`0.25–0.45s`, crisp non-bouncy transitions).
- Wrap the React root in `<MotionConfig reducedMotion="user">`.
- `<MotionSection>`: animate sections both entering and leaving the viewport (`viewport={{ once: false, amount: 0.15 }}`).
- Use `<AnimatePresence mode="wait">` for tab/mode switches (`2-Up Focus` ↔ `Ranking Card`), live variant switching, chart view toggles, compare slot changes, and Inertia content transitions.
- `<AsciiFooter />`: `<pre aria-hidden="true">` featuring the `PICAPARE` wordmark and subtle shimmer/lattice (`·`, `:`, `+`, `#`, `=`, `/`, `\`), throttled to `12–15 fps` via `requestAnimationFrame`, paused via `IntersectionObserver` when offscreen, static under `prefers-reduced-motion: reduce`.

## Compare & Adaptive Charts (2–10 Items)

- **Mobile (`< 768px`):** default to `2-Up Focus` (Slot A + Slot B switcher) with toggle to vertical `Ranking Card` view; never force 10 horizontal columns onto mobile.
- **Tablet (`768px–1279px`):** 2–3 simultaneous columns plus optional frozen baseline.
- **Desktop (`>= 1280px`):** 4–5 visible columns with sticky left label column, optional frozen baseline, smooth horizontal scroll to 10 items, and quick-jump pills.
- **Charts (all `0px` radius):**
  1. Sorted Horizontal Bar (default ranking, 2–10 items).
  2. Adaptive Radar (`2–4` items) automatically switching to Score Heatmap Matrix (`5–10` items), with Spotlight Radar overlay (1 baseline + 1–2 focused items, others at 10% opacity).
  3. Interactive Value/Trade-Off Scatter Plot (default: Price vs Total Score).
  4. Inline numeric micro-sparkbar.
- Maintain a colorblind-safe 10-slot palette paired with `#1..#10` slot indices consistent across headers, charts, and heatmaps.
