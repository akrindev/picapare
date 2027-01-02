use app::models::{BlogPost, Comparison, Currency, Product, ProductImage, ProductVariant, User, VariantRegionalPrice};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn settings() -> Value {
    json!({
        "ga_enabled": true, "ga_id": "G-A123456789",
        "pixel_enabled": false, "pixel_id": "123456789012345",
        "verification": "abc_DEF-123",
        "description": {"en": "Compare & choose", "id": "Bandingkan produk"},
        "structured_data": true
    })
}

#[laravel::test]
async fn localized_head_is_visible_without_javascript(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    app.put("/admin/settings")
        .acting_as(&admin)
        .json(settings())
        .await
        .assert_redirect();
    let origin = laravel::config().app.url.trim_end_matches('/').to_owned();
    let response = app.get("/id?currency=USD").await;
    response
        .assert_ok()
        .assert_head()
        .meta("google-site-verification", "abc_DEF-123")
        .meta("description", "Bandingkan produk")
        .link("canonical", &format!("{origin}/id"));
    response.assert_see_html("hreflang=\"ar\"");
    response.assert_see_html("hreflang=\"x-default\"");
    response
        .assert_head()
        .meta("og:type", "website")
        .meta("og:site_name", "PICAPARE")
        .meta("twitter:card", "summary_large_image");
    app.get("/ja")
        .await
        .assert_head()
        .meta("description", "Compare & choose");
    app.get("/admin/login")
        .await
        .assert_head()
        .missing("google-site-verification")
        .missing("canonical")
        .meta("robots", "noindex, nofollow");
    Ok(())
}

#[laravel::test]
async fn structured_data_tracks_the_switch_and_escapes_text(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let product = create!(Product::factory().published() { name: "A </script><script>bad()</script>" }).await?;
    create!(ProductImage::factory().primary() { product: &product }).await?;
    ProductVariant::factory()
        .for_(ProductVariant::product, &product)
        .default_variant()
        .create()
        .await?;
    let post = BlogPost::factory().published().create().await?;
    let product_path = format!("/en/p/{}", product.slug);
    let blog_path = format!("/ja/blog/{}", post.slug);
    app.put("/admin/settings")
        .acting_as(&admin)
        .json(settings())
        .await
        .assert_redirect();
    let response = app.get(&product_path).await;
    response.assert_ok().assert_head().schema("Product");
    response.assert_see_html("\"offers\"");
    response.assert_see_html("\"price\":\"499.00\"");
    response.assert_see_html("\"priceCurrency\":\"USD\"");
    response.assert_dont_see_html("</script><script>bad()");
    app.get(&blog_path)
        .await
        .assert_ok()
        .assert_head()
        .schema("BlogPosting");
    let mut disabled = settings();
    disabled["structured_data"] = json!(false);
    app.put("/admin/settings")
        .acting_as(&admin)
        .json(disabled)
        .await
        .assert_redirect();
    for path in [&product_path, &blog_path] {
        app.get(path).await.assert_ok().assert_dont_see("application/ld+json");
    }
    Ok(())
}

#[laravel::test]
async fn product_structured_data_requires_a_positive_price(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    app.put("/admin/settings")
        .acting_as(&admin)
        .json(settings())
        .await
        .assert_redirect();

    let unpriced = Product::factory().published().create().await?;
    create!(ProductImage::factory().primary() { product: &unpriced }).await?;
    ProductVariant::factory()
        .for_(ProductVariant::product, &unpriced)
        .default_variant()
        .state(|variant, _| variant.base_price_usd_cents(0))
        .create()
        .await?;
    app.get(format!("/en/p/{}", unpriced.slug))
        .await
        .assert_ok()
        .assert_dont_see("application/ld+json");

    let variantless = Product::factory().published().create().await?;
    create!(ProductImage::factory().primary() { product: &variantless }).await?;
    app.get(format!("/en/p/{}", variantless.slug))
        .await
        .assert_ok()
        .assert_dont_see("application/ld+json");
    Ok(())
}

#[laravel::test]
async fn product_structured_data_uses_the_resolved_regional_price(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    app.put("/admin/settings")
        .acting_as(&admin)
        .json(settings())
        .await
        .assert_redirect();

    let product = Product::factory().published().create().await?;
    create!(ProductImage::factory().primary() { product: &product }).await?;
    let variant = ProductVariant::factory()
        .for_(ProductVariant::product, &product)
        .default_variant()
        .state(|variant, _| variant.base_price_usd_cents(0))
        .create()
        .await?;
    VariantRegionalPrice::factory()
        .for_(VariantRegionalPrice::variant, &variant)
        .state(|price, _| price.currency(Currency::Idr).amount_minor(15_999_000))
        .create()
        .await?;

    let response = app.get(format!("/id/p/{}?currency=IDR", product.slug)).await;
    response.assert_ok().assert_head().schema("Product");
    response.assert_see_html("\"price\":\"15999000\"");
    response.assert_see_html("\"priceCurrency\":\"IDR\"");
    Ok(())
}

#[laravel::test]
async fn sitemap_index_splits_published_translations_only(app: Application) -> laravel::Result<()> {
    let product = Product::factory().published().create().await?;
    create!(ProductImage::factory().primary() { product: &product }).await?;
    let draft = Product::factory().create().await?;
    let post = BlogPost::factory().published().create().await?;
    let unpublished = BlogPost::factory().create().await?;
    let featured = create!(Comparison::factory() { is_featured: true }).await?;
    let origin = laravel::config().app.url.trim_end_matches('/').to_owned();

    let index = app.get("/sitemap.xml").await;
    index
        .assert_ok()
        .assert_see_html("<sitemapindex")
        .assert_see_html(&format!("{origin}/sitemaps/pages.xml</loc>"))
        .assert_see_html(&format!("{origin}/sitemaps/products-en-1.xml</loc>"))
        .assert_see_html(&format!("{origin}/sitemaps/products-ar-1.xml</loc>"))
        .assert_dont_see(&format!("/p/{}</loc>", product.slug));

    let products = app.get("/sitemaps/products-en-1.xml").await;
    products
        .assert_ok()
        .assert_see_html("<urlset")
        .assert_see_html("xmlns:xhtml=")
        .assert_see_html(&format!("/en/p/{}</loc>", product.slug))
        .assert_see_html(&format!("hreflang=\"id\" href=\"{origin}/id/p/{}\"", product.slug))
        .assert_see_html("hreflang=\"x-default\"")
        .assert_see_html("<lastmod>")
        .assert_dont_see(&format!("/p/{}</loc>", draft.slug));

    for path in [
        "/sitemaps/nope.xml",
        "/sitemaps/products-xx-1.xml",
        "/sitemaps/products-en-0.xml",
        "/sitemaps/products-en-99.xml",
    ] {
        app.get(path).await.assert_not_found();
    }

    let pages = app.get("/sitemaps/pages.xml").await;
    pages
        .assert_ok()
        .assert_see_html(&format!("/en/blog/{}</loc>", post.slug))
        .assert_see_html(&format!("/en/compare/s/{}</loc>", featured.short_slug))
        .assert_dont_see("/admin")
        .assert_dont_see(&format!("/blog/{}</loc>", unpublished.slug));
    Ok(())
}

#[laravel::test]
async fn robots_txt_is_served_with_sitemap_line(app: Application) -> laravel::Result<()> {
    let origin = laravel::config().app.url.trim_end_matches('/').to_owned();
    let response = app.get("/robots.txt").await;
    response
        .assert_ok()
        .assert_see_html("Disallow: /admin/")
        .assert_see_html("User-agent: GPTBot")
        .assert_see_html(&format!("Sitemap: {origin}/sitemap.xml"));
    Ok(())
}

#[laravel::test]
async fn llms_txt_describes_the_catalog_for_ai_search(app: Application) -> laravel::Result<()> {
    let response = app.get("/llms.txt").await;
    response
        .assert_ok()
        .assert_see_html("# PICAPARE")
        .assert_see_html("/sitemap.xml")
        .assert_see_html("Methodology");
    Ok(())
}

#[laravel::test]
async fn settings_require_admin(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    app.get("/admin/settings").await.assert_redirect_to("/admin/login");
    app.put("/admin/settings").json(settings()).await.assert_unauthorized();
    app.get("/admin/settings").acting_as(&member).await.assert_forbidden();
    app.put("/admin/settings")
        .acting_as(&member)
        .json(settings())
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn saves_settings_without_publishing_disabled_ids(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let page = app
        .get("/admin/settings")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    page.component("Admin/Settings");
    let defaults = page.prop("settings").unwrap();
    assert_eq!(defaults["ga_enabled"], false);
    assert_eq!(defaults["pixel_enabled"], false);
    app.put("/admin/settings")
        .acting_as(&admin)
        .json(settings())
        .await
        .assert_redirect_to("/admin/settings");
    let page = app
        .get("/admin/settings")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    assert_eq!(page.prop("settings"), Some(&settings()));
    let home = app.get("/en").await.assert_ok().assert_inertia();
    assert_eq!(
        home.prop("tracking"),
        Some(&json!({"ga": "G-A123456789", "pixel": null}))
    );
    assert!(page.prop("tracking").is_none_or(Value::is_null));
    Ok(())
}

#[laravel::test]
async fn rejects_invalid_settings_without_overwriting(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    app.put("/admin/settings")
        .acting_as(&admin)
        .json(settings())
        .await
        .assert_redirect();
    for (field, value) in [
        ("ga_id", Value::Null),
        ("ga_id", json!("G-<script>")),
        ("pixel_id", json!("not-an-id")),
        ("verification", json!("<meta name='google-site-verification'>")),
        ("description", json!({"ja": "a".repeat(321)})),
    ] {
        let mut payload = settings();
        payload[field] = value;
        app.put("/admin/settings")
            .acting_as(&admin)
            .json(payload)
            .await
            .assert_invalid(&[field]);
    }
    let page = app.get("/admin/settings").acting_as(&admin).await.assert_inertia();
    assert_eq!(page.prop("settings"), Some(&settings()));
    Ok(())
}
