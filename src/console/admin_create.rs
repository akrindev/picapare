use laravel::console::{Console, command};
use laravel::model::{create, update};

use crate::models::{User, UserRole};

/// Create or promote an admin user account.
#[command("picapare:admin")]
pub async fn admin_create(
    /// Admin email address.
    #[arg(long)]
    email: String,
    /// Admin password (8 to 72 bytes).
    #[arg(long)]
    password: String,
    /// Display name for the admin user.
    #[arg(long, default_value = "Admin")]
    name: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let normalized_email = email.trim().to_ascii_lowercase();
    if normalized_email.is_empty() || !normalized_email.contains('@') {
        console.error("Enter a valid email address.");
        return Ok(1);
    }
    if password.len() < 8 || password.len() > 72 {
        console.error("Password must be between 8 and 72 bytes.");
        return Ok(1);
    }
    let display_name = name.trim();
    if display_name.is_empty() {
        console.error("Display name cannot be empty.");
        return Ok(1);
    }

    let now = laravel::now();
    if let Some(mut user) = User::query().filter(User::email.eq(&normalized_email)).first().await? {
        let verified_at = user.email_verified_at.or_else(|| Some(now.timestamp()));
        update!(user {
            name: display_name,
            password: &password,
            role: UserRole::Admin,
            email_verified_at: verified_at,
        })
        .await?;
        console.success(format!("Updated admin account `{normalized_email}`."));
    } else {
        create!(User {
            name: display_name,
            email: &normalized_email,
            email_verified_at: now,
            password: &password,
            role: UserRole::Admin,
        })
        .await?;
        console.success(format!("Created admin account `{normalized_email}`."));
    }

    Ok(0)
}
