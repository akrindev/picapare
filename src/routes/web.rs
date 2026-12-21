use laravel::prelude::*;

use crate::http::handlers::{home, preferences};

pub fn routes(route: &mut Router) {
    route.get("/", home::redirect_locale);
    route.post("/preferences", preferences::store);
    route.get("/{locale}", home::show);

    route.fallback(async || laravel::abort(404));
}
