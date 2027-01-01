use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    admin, blog_posts, categories, comparisons, home, preferences, products, shared_comparisons, sitemap,
};
use crate::http::middleware::ensure_admin;

pub fn routes(route: &mut Router) {
    route.get("/", home::redirect_locale);
    route.post("/preferences", preferences::store);
    route
        .post("/compare/share", shared_comparisons::store)
        .middleware(Throttle::per_minute(60).bucket("compare_share"));

    route.get("/admin/login", admin::sessions::create);
    route.post("/admin/login", admin::sessions::store);

    route
        .prefix("/admin")
        .middleware((Authenticate, ensure_admin))
        .group(|route| {
            route.post("/logout", admin::sessions::destroy);
            route.get("/", admin::dashboard::show);
            route.get("/settings", admin::settings::edit);
            route.put("/settings", admin::settings::update);

            route.get("/products", admin::products::index);
            route.get("/products/create", admin::products::create);
            route.post("/products", admin::products::store);
            route.get("/products/{product}/edit", admin::products::edit);
            route.put("/products/{product}", admin::products::update);
            route.patch("/products/{product}", admin::products::update);
            route.delete("/products/{product}", admin::products::destroy);

            route.post("/products/{product}/variants", admin::variants::store);
            route.put(
                "/products/{product}/variants/{product_variant}",
                admin::variants::update,
            );
            route.patch(
                "/products/{product}/variants/{product_variant}",
                admin::variants::update,
            );
            route.delete(
                "/products/{product}/variants/{product_variant}",
                admin::variants::destroy,
            );

            route.post("/products/{product}/images", admin::images::store);
            route.put("/products/{product}/images", admin::images::update);
            route.patch("/products/{product}/images", admin::images::update);
            route.put("/products/{product}/images/{product_image}", admin::images::update_item);
            route.patch("/products/{product}/images/{product_image}", admin::images::update_item);
            route.delete("/products/{product}/images/{product_image}", admin::images::destroy);

            route
                .get("/products/{product}/reviews/search", admin::reviews::search)
                .middleware(Throttle::per_minute(30).bucket("admin_review_search"));
            route.post("/products/{product}/reviews", admin::reviews::store);
            route.put("/products/{product}/reviews/{product_review}", admin::reviews::update);
            route.patch("/products/{product}/reviews/{product_review}", admin::reviews::update);
            route.delete("/products/{product}/reviews/{product_review}", admin::reviews::destroy);

            route.post("/products/{product}/benchmarks", admin::benchmarks::store);
            route.put(
                "/products/{product}/benchmarks/{product_benchmark}",
                admin::benchmarks::update,
            );
            route.patch(
                "/products/{product}/benchmarks/{product_benchmark}",
                admin::benchmarks::update,
            );
            route.delete(
                "/products/{product}/benchmarks/{product_benchmark}",
                admin::benchmarks::destroy,
            );

            route.get("/blog/taxonomies", admin::blog_taxonomies::index);
            route.post("/blog/taxonomies", admin::blog_taxonomies::store);
            route.put("/blog/taxonomies/{taxonomy}/{id}", admin::blog_taxonomies::update);
            route.patch("/blog/taxonomies/{taxonomy}/{id}", admin::blog_taxonomies::update);
            route.delete("/blog/taxonomies/{taxonomy}/{id}", admin::blog_taxonomies::destroy);

            route.get("/blog", admin::blog_posts::index);
            route.get("/blog/create", admin::blog_posts::create);
            route.post("/blog", admin::blog_posts::store);
            route.get("/blog/{blog_post}/edit", admin::blog_posts::edit);
            route.put("/blog/{blog_post}", admin::blog_posts::update);
            route.patch("/blog/{blog_post}", admin::blog_posts::update);
            route.delete("/blog/{blog_post}", admin::blog_posts::destroy);

            route.get("/comparisons", admin::comparisons::index);
            route.post("/comparisons", admin::comparisons::store);
            route.put("/comparisons/{comparison}", admin::comparisons::update);
            route.patch("/comparisons/{comparison}", admin::comparisons::update);
            route.delete("/comparisons/{comparison}", admin::comparisons::destroy);

            route.get("/sync", admin::sync_runs::index);
            route.post("/sync", admin::sync_runs::store);

            route.get("/mcp-tokens", admin::mcp_tokens::index);
            route.post("/mcp-tokens", admin::mcp_tokens::store);
            route.delete("/mcp-tokens/{admin_api_token}", admin::mcp_tokens::destroy);
        });

    route.get("/sitemap.xml", sitemap::show);
    route.get("/sitemaps/{file}", sitemap::show_child);
    route.get("/llms.txt", sitemap::llms);
    route.get("/robots.txt", sitemap::robots);
    route.get("/{locale}", home::show);
    route.get("/{locale}/c/{category}", categories::show);
    route.get("/{locale}/p/{product}", products::show);
    route.get("/{locale}/compare/s/{short_slug}", shared_comparisons::show);
    route.get("/{locale}/compare/{category}", comparisons::show);
    route.get("/{locale}/blog", blog_posts::index);
    route.get("/{locale}/blog/category/{slug}", blog_posts::by_category);
    route.get("/{locale}/blog/tag/{slug}", blog_posts::by_tag);
    route.get("/{locale}/blog/{post}", blog_posts::show);

    route.fallback(async || laravel::abort(404));
}
