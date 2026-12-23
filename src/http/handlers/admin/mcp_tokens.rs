use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

use crate::actions::admin_tokens::{create_token, harness_snippets};
use crate::http::handlers::admin::error_on_field;
use crate::models::{AdminApiToken, AdminPolicy, User};

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct StoreTokenInput {
    #[validate(required, max_length(120))]
    pub name: String,
    pub expires_at: Option<Timestamp>,
}

pub async fn index() -> laravel::Result<Page> {
    let now = laravel::now().timestamp();
    let tokens: Vec<_> = AdminApiToken::query()
        .order_by(AdminApiToken::created_at.desc())
        .order_by(AdminApiToken::id.desc())
        .get()
        .await?
        .into_iter()
        .filter(|token| token.expires_at.is_none_or(|exp| exp > now))
        .map(|token| {
            json!({
                "id": token.id,
                "userId": token.user_id,
                "name": token.name,
                "abilities": token.abilities,
                "lastUsedAt": token.last_used_at.map(|ts| ts.to_string()),
                "expiresAt": token.expires_at.map(|ts| ts.to_string()),
                "createdAt": token.created_at.to_string(),
            })
        })
        .collect();

    let endpoint_url = format!("{}/mcp", laravel::config().app.url.trim_end_matches('/'));
    let snippets = harness_snippets(&endpoint_url, "<YOUR_TOKEN>");

    Ok(inertia::render(
        "Admin/McpTokens/Index",
        props! {
            tokens => tokens,
            endpointUrl => endpoint_url,
            harnessSnippets => snippets,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreTokenInput>,
) -> laravel::Result<Redirect> {
    let (record, plaintext) = create_token(user.id, &form.name, form.expires_at)
        .await
        .map_err(|err| error_on_field("name", err))?;

    inertia::flash(
        "createdToken",
        json!({
            "id": record.id,
            "name": record.name,
            "token": plaintext,
        }),
    )?;
    inertia::flash("toast", "MCP token created. Copy it now—it will not be shown again.")?;

    Ok(redirect!(index))
}

pub async fn destroy(token: AdminApiToken) -> laravel::Result<Redirect> {
    token.delete().await?;
    inertia::flash("toast", "MCP token revoked.")?;

    Ok(redirect!(index))
}
