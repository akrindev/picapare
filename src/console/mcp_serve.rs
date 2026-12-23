use std::io::Write;

use laravel::config::logging::Destination;
use laravel::console::{Console, command};

use crate::mcp::serve_stdio_lines;
use crate::models::User;

/// Serve the Admin MCP server over stdio (JSON-RPC 2.0, protocol 2025-03-26).
#[command("mcp:serve", long_running)]
pub async fn mcp_serve(
    /// Email address of the admin user acting as the stdio MCP actor.
    #[arg(long)]
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    if laravel::config()
        .logging
        .channels
        .iter()
        .any(|channel| channel.destination == Destination::Stdout)
    {
        console.error("mcp:serve cannot run with LOG_CHANNEL=stdout because stdout is reserved for JSON-RPC frames.");
        return Ok(1);
    }

    let normalized_email = email.trim().to_ascii_lowercase();
    let Some(user) = User::query().filter(User::email.eq(&normalized_email)).first().await? else {
        console.error(format!("No user found with email `{normalized_email}`."));
        return Ok(1);
    };

    if !user.is_admin() {
        console.error(format!("User `{normalized_email}` is not an admin."));
        return Ok(1);
    }

    let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<std::io::Result<String>>();
    std::thread::spawn(move || {
        use std::io::BufRead;

        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            if tx.send(line).is_err() {
                return;
            }
        }
    });

    let mut writer = StdoutLineWriter;
    serve_stdio_lines(rx, &mut writer, &user, "stdio").await?;

    Ok(0)
}

struct StdoutLineWriter;

impl Write for StdoutLineWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        std::io::stdout().lock().write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        std::io::stdout().lock().flush()
    }
}
