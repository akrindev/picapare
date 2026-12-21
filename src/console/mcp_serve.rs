use std::io::{BufRead, Write};

use laravel::console::{Console, command};

use crate::mcp::{JsonRpcRequest, JsonRpcResponse, dispatch_json_rpc};
use crate::models::User;

/// Serve the Admin MCP server over stdio (JSON-RPC 2.0, protocol 2025-03-26).
#[command("mcp:serve", long_running)]
pub async fn mcp_serve(
    /// Email address of the admin user acting as the stdio MCP actor.
    #[arg(long)]
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let normalized_email = email.trim().to_ascii_lowercase();
    let Some(user) = User::query().filter(User::email.eq(&normalized_email)).first().await? else {
        console.error(format!("No user found with email `{normalized_email}`."));
        return Ok(1);
    };

    if !user.is_admin() {
        console.error(format!("User `{normalized_email}` is not an admin."));
        return Ok(1);
    }

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<std::io::Result<String>>();
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            if tx.send(line).is_err() {
                return;
            }
        }
    });

    while let Some(line_result) = rx.recv().await {
        let line = line_result.map_err(|err| laravel::Error::msg(format!("failed to read stdin: {err}")))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let response = match serde_json::from_str::<JsonRpcRequest>(trimmed) {
            Ok(req) => dispatch_json_rpc(req, &user, "stdio").await,
            Err(err) => Some(JsonRpcResponse::parse_error(format!("invalid JSON-RPC payload: {err}"))),
        };

        if let Some(resp) = response {
            let encoded = serde_json::to_string(&resp)
                .map_err(|err| laravel::Error::msg(format!("failed to serialize MCP response: {err}")))?;
            let mut stdout = std::io::stdout().lock();
            stdout.write_all(encoded.as_bytes())?;
            stdout.write_all(b"\n")?;
            stdout.flush()?;
        }
    }

    Ok(0)
}
