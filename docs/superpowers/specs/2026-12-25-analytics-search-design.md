# Analytics and search settings

Give Picapare administrators one place to change how people discover the site and how visits are measured, without a deployment.

## Approaches

The user chose settings with live, opt-in tracking and provider-hosted reports. Embedding reports would require additional account access. Saving identifiers alone would leave visits unmeasured.

## Admin workflow

Extend the existing admin navigation with Settings → Analytics & Search. Keep the existing form styling, field errors, and save feedback. Only admins may read and change the full settings. Accept identifiers and plain text, never arbitrary scripts. Persist through a single action.

- Google Analytics 4 measurement ID and Meta Pixel ID each have an independent switch, off by default.
- Search Console accepts a verification token. The admin completes verification with Google.
- SEO includes localized default descriptions, canonical URLs, language alternatives, and a sitemap of published public content. GEO means generative engine optimization: allow admins to switch structured product and article data on or off. Only describe facts present on the page. Rankings and AI inclusion are outside our control.

## Visitor workflow

Only show consent controls when tracking is configured. Offer accept, decline, and a way to change the decision in all four languages. Load providers after opt-in only on public pages. Count page views and comparisons of at least two products. No admin tracking. Keep search metadata available independently of consent.

## Implementation choices

Use the existing Rust, SQLite, and Inertia application. Use the configured site origin, escape metadata and structured data, and verify initial HTML without depending on a running rendering service. Test locally without sending real visitor events.
