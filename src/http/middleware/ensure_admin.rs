use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::http::handlers::admin::sessions;
use crate::models::User;

#[middleware]
pub async fn ensure_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        if request.wants_json() {
            laravel::abort!(401);
        }
        return Ok(redirect!(sessions::create).into_response());
    };

    if !user.is_admin() {
        laravel::abort!(403, "Administrator access is required.");
    }

    Ok(next.run(request).await)
}
