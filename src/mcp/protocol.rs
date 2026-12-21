use std::io::Write;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::mpsc;

use crate::mcp::tools::{self, ToolDispatchResult};
use crate::models::User;

pub const MCP_PROTOCOL_VERSION: &str = "2025-03-26";
pub const SERVER_NAME: &str = "picapare-admin-mcp";

pub const JSONRPC_PARSE_ERROR: i32 = -32700;
pub const JSONRPC_INVALID_REQUEST: i32 = -32600;
pub const JSONRPC_METHOD_NOT_FOUND: i32 = -32601;
pub const JSONRPC_INVALID_PARAMS: i32 = -32602;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    #[serde(default)]
    pub id: Option<Value>,
    pub method: String,
    #[serde(default)]
    pub params: Option<Value>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl JsonRpcResponse {
    pub fn ok(id: Value, result: Value) -> Self {
        Self {
            jsonrpc: "2.0".to_owned(),
            id,
            result: Some(result),
            error: None,
        }
    }

    pub fn err(id: Value, code: i32, message: impl Into<String>) -> Self {
        Self {
            jsonrpc: "2.0".to_owned(),
            id,
            result: None,
            error: Some(JsonRpcError {
                code,
                message: message.into(),
                data: None,
            }),
        }
    }

    pub fn parse_error(message: impl Into<String>) -> Self {
        Self::err(Value::Null, JSONRPC_PARSE_ERROR, message)
    }
}

pub async fn dispatch_json_rpc(req: JsonRpcRequest, actor: &User, token_name: &str) -> Option<JsonRpcResponse> {
    if req.jsonrpc != "2.0" {
        return req
            .id
            .map(|id| JsonRpcResponse::err(id, JSONRPC_INVALID_REQUEST, "jsonrpc must be \"2.0\""));
    }

    match req.method.as_str() {
        "notifications/initialized" => None,
        "initialize" => req.id.map(|id| {
            JsonRpcResponse::ok(
                id,
                json!({
                    "protocolVersion": MCP_PROTOCOL_VERSION,
                    "capabilities": {
                        "tools": {
                            "listChanged": false
                        }
                    },
                    "serverInfo": {
                        "name": SERVER_NAME,
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }),
            )
        }),
        "ping" => req.id.map(|id| JsonRpcResponse::ok(id, json!({}))),
        "tools/list" => req.id.map(|id| {
            JsonRpcResponse::ok(
                id,
                json!({
                    "tools": tools::tool_definitions()
                }),
            )
        }),
        "tools/call" => {
            let id = req.id?;
            let Some(params) = req.params.and_then(|value| value.as_object().cloned()) else {
                return Some(JsonRpcResponse::err(
                    id,
                    JSONRPC_INVALID_PARAMS,
                    "tools/call requires an object params payload",
                ));
            };

            let Some(tool_name) = params.get("name").and_then(Value::as_str).map(str::trim) else {
                return Some(JsonRpcResponse::err(
                    id,
                    JSONRPC_INVALID_PARAMS,
                    "tools/call requires a string `name`",
                ));
            };
            if tool_name.is_empty() {
                return Some(JsonRpcResponse::err(
                    id,
                    JSONRPC_INVALID_PARAMS,
                    "tools/call `name` cannot be empty",
                ));
            }

            let arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            if !arguments.is_object() {
                return Some(JsonRpcResponse::err(
                    id,
                    JSONRPC_INVALID_PARAMS,
                    "tools/call `arguments` must be a JSON object",
                ));
            }

            let response = match tools::call_tool(tool_name, arguments, actor, token_name).await {
                ToolDispatchResult::Ok(payload) => {
                    let text = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_owned());
                    JsonRpcResponse::ok(
                        id,
                        json!({
                            "content": [{ "type": "text", "text": text }],
                            "isError": false
                        }),
                    )
                }
                ToolDispatchResult::ToolError(message) => JsonRpcResponse::ok(
                    id,
                    json!({
                        "content": [{ "type": "text", "text": message }],
                        "isError": true
                    }),
                ),
                ToolDispatchResult::UnknownTool => {
                    JsonRpcResponse::err(id, JSONRPC_INVALID_PARAMS, format!("unknown tool `{tool_name}`"))
                }
            };
            Some(response)
        }
        other if other.starts_with("notifications/") && req.id.is_none() => None,
        other => req
            .id
            .map(|id| JsonRpcResponse::err(id, JSONRPC_METHOD_NOT_FOUND, format!("method not found: `{other}`"))),
    }
}

pub async fn serve_stdio_lines<W: Write>(
    mut rx: mpsc::UnboundedReceiver<std::io::Result<String>>,
    writer: &mut W,
    actor: &User,
    token_name: &str,
) -> laravel::Result<()> {
    while let Some(line_result) = rx.recv().await {
        let line = line_result.map_err(|err| laravel::Error::msg(format!("failed to read stdin: {err}")))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let response = match serde_json::from_str::<JsonRpcRequest>(trimmed) {
            Ok(req) => dispatch_json_rpc(req, actor, token_name).await,
            Err(err) => Some(JsonRpcResponse::parse_error(format!("invalid JSON-RPC payload: {err}"))),
        };

        if let Some(resp) = response {
            let encoded = serde_json::to_string(&resp)
                .map_err(|err| laravel::Error::msg(format!("failed to serialize MCP response: {err}")))?;
            writer.write_all(encoded.as_bytes())?;
            writer.write_all(b"\n")?;
            writer.flush()?;
        }
    }

    Ok(())
}
