#[path = "ensure_admin.rs"]
mod ensure_admin_middleware;
mod handle_inertia_requests;
mod resolve_locale_and_currency;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use ensure_admin_middleware::ensure_admin;
pub use handle_inertia_requests::HandleInertiaRequests;
pub use resolve_locale_and_currency::ResolveLocaleAndCurrency;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
