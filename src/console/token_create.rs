use laravel::console::{Console, command};
use laravel::time::{Dates, ToSpan};

use crate::actions::admin_tokens;
use crate::models::User;

/// Generate a Bearer token for the Admin MCP HTTP endpoint (prints plaintext once).
#[command("mcp:token")]
pub async fn token_create(
    /// Email address of an existing admin user.
    #[arg(long)]
    email: String,
    /// Descriptive token label (for example `claude-code` or `muse-bot`).
    #[arg(long)]
    name: String,
    /// Optional expiration window in days.
    #[arg(long)]
    expires_in_days: Option<i64>,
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

    let expires_at = match expires_in_days {
        Some(days) if days <= 0 => {
            console.error("--expires-in-days must be a positive integer.");
            return Ok(1);
        }
        Some(days) => Some(laravel::now().plus(days.days()).timestamp()),
        None => None,
    };

    let (token, plaintext) = admin_tokens::create_token(user.id, &name, expires_at).await?;
    console.line(plaintext);
    console.info(format!(
        "Created MCP token id={} name=`{}` for `{normalized_email}`. Save this token now; it will not be shown again.",
        token.id, token.name
    ));

    Ok(0)
}
