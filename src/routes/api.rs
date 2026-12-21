use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{mcp, search};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route
        .get("/search", search::index)
        .middleware(Throttle::per_minute(60).bucket("search"));
}

pub fn mcp_routes(route: &mut Router) {
    route.middleware(mcp::mcp_cors).group(|route| {
        route.options("/mcp", mcp::handle_options);
        route
            .middleware((mcp::throttle_mcp, Authenticate::via::<mcp::AdminTokenGuard>()))
            .group(|route| {
                route.post("/mcp", mcp::handle_post);
                route.get("/mcp", mcp::handle_get);
                route.delete("/mcp", mcp::handle_delete);
            });
    });
}
