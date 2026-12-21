use laravel::auth::{Authenticated, RequestGuard};
use laravel::container::singleton;
use laravel::http::middleware::Throttle;
use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;

use crate::actions::admin_tokens;
use crate::config::picapare::Picapare;
use crate::mcp::{self, JsonRpcRequest, JsonRpcResponse};
use crate::models::User;

const MCP_SESSION_HEADER: &str = "mcp-session-id";
const CORS_ALLOW_METHODS: &str = "GET, POST, DELETE, OPTIONS";
const CORS_ALLOW_HEADERS: &str = "Authorization, Content-Type, Accept, Mcp-Session-Id, Last-Event-ID";
const CORS_EXPOSE_HEADERS: &str = "Mcp-Session-Id";

#[derive(Clone, Debug)]
pub struct McpTokenContext {
    pub token_id: u64,
    pub token_name: String,
}

#[singleton]
pub struct AdminTokenGuard;

impl RequestGuard for AdminTokenGuard {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Err(laravel::abort(401).with_header("WWW-Authenticate", "Bearer"));
        };

        let Some((user, mut api_token)) = admin_tokens::lookup_active_token(token).await? else {
            return Err(laravel::abort(401).with_header("WWW-Authenticate", "Bearer"));
        };

        if !user.is_admin() {
            return Err(laravel::abort(403));
        }

        admin_tokens::mark_token_used(&mut api_token).await?;
        request.extensions_mut().insert(McpTokenContext {
            token_id: api_token.id,
            token_name: api_token.name,
        });

        Ok(Some(user))
    }
}

#[middleware]
pub async fn throttle_mcp(request: Request, next: Next) -> laravel::Result<Response> {
    let per_minute = laravel::config().section::<Picapare>().mcp_rate_limit_per_min.max(1);

    Throttle::per_minute(per_minute)
        .bucket("mcp")
        .handle(request, next)
        .await
}

#[middleware]
pub async fn mcp_cors(request: Request, next: Next) -> Response {
    let allowed_origin = resolve_allowed_origin(&request);

    if request.method() == Method::OPTIONS {
        let mut response = StatusCode::NO_CONTENT
            .into_response()
            .with_header("vary", "Origin")
            .with_header("access-control-allow-methods", CORS_ALLOW_METHODS)
            .with_header("access-control-allow-headers", CORS_ALLOW_HEADERS)
            .with_header("access-control-expose-headers", CORS_EXPOSE_HEADERS);
        if let Some(origin) = allowed_origin {
            response = response.with_header("access-control-allow-origin", origin);
        }
        return response;
    }

    let mut response = next.run(request).await.with_header("vary", "Origin");
    if let Some(origin) = allowed_origin {
        response = response
            .with_header("access-control-allow-origin", origin)
            .with_header("access-control-expose-headers", CORS_EXPOSE_HEADERS);
    }
    response
}

fn resolve_allowed_origin(request: &Request) -> Option<String> {
    let origin = request.header("origin")?;
    let app_config = laravel::config();
    let allowed = &app_config.section::<Picapare>().mcp_allowed_origins;
    if allowed.iter().any(|entry| entry.trim() == "*") {
        Some("*".to_owned())
    } else if allowed.iter().any(|entry| entry.trim() == origin) {
        Some(origin.to_owned())
    } else {
        None
    }
}

pub async fn handle_options() -> StatusCode {
    StatusCode::NO_CONTENT
}

pub async fn handle_post(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let token_name = request
        .extension::<McpTokenContext>()
        .map(|ctx| ctx.token_name.clone())
        .unwrap_or_else(|| "unknown".to_owned());

    let incoming_session = request
        .header(MCP_SESSION_HEADER)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let raw_body = request.content().map(AsRef::as_ref).unwrap_or(&[][..]);
    let rpc_req: JsonRpcRequest = match serde_json::from_slice(raw_body) {
        Ok(parsed) => parsed,
        Err(err) => {
            let err_resp = JsonRpcResponse::parse_error(format!("invalid JSON-RPC payload: {err}"));
            return Ok(Json(err_resp).with_status(StatusCode::BAD_REQUEST));
        }
    };

    let session_id = incoming_session.or_else(|| {
        if rpc_req.method == "initialize" {
            Some(laravel::str::uuid().to_string())
        } else {
            None
        }
    });

    let response = match mcp::dispatch_json_rpc(rpc_req, &user, &token_name).await {
        Some(rpc_resp) => Json(rpc_resp).with_status(StatusCode::OK),
        None => StatusCode::ACCEPTED.into_response(),
    };

    if let Some(sid) = session_id {
        Ok(response.with_header(MCP_SESSION_HEADER, sid))
    } else {
        Ok(response)
    }
}

pub async fn handle_get(_user: Authenticated<User>, request: Request) -> Response {
    let response = StatusCode::METHOD_NOT_ALLOWED
        .into_response()
        .with_header("allow", "POST, DELETE, OPTIONS");
    if let Some(sid) = request.header(MCP_SESSION_HEADER).filter(|s| !s.trim().is_empty()) {
        response.with_header(MCP_SESSION_HEADER, sid)
    } else {
        response
    }
}

pub async fn handle_delete(_user: Authenticated<User>, request: Request) -> Response {
    let response = StatusCode::NO_CONTENT.into_response();
    if let Some(sid) = request.header(MCP_SESSION_HEADER).filter(|s| !s.trim().is_empty()) {
        response.with_header(MCP_SESSION_HEADER, sid)
    } else {
        response
    }
}
