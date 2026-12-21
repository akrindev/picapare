use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{blog_posts, categories, comparisons, home, preferences, products, shared_comparisons};

pub fn routes(route: &mut Router) {
    route.get("/", home::redirect_locale);
    route.post("/preferences", preferences::store);
    route
        .post("/compare/share", shared_comparisons::store)
        .middleware(Throttle::per_minute(60).bucket("compare_share"));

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
