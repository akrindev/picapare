use laravel::{db, validation::InvalidInput};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::LocalizedText;

#[derive(Clone, Default, Serialize, Deserialize, db::Json)]
#[serde(default)]
pub struct SiteSettings {
    pub ga_enabled: bool,
    pub ga_id: Option<String>,
    pub pixel_enabled: bool,
    pub pixel_id: Option<String>,
    pub verification: Option<String>,
    pub description: LocalizedText,
    pub structured_data: bool,
}

pub async fn load() -> laravel::Result<SiteSettings> {
    Ok(db::query!("SELECT settings FROM site_settings WHERE id = 1")
        .scalar::<SiteSettings>()
        .await?
        .unwrap_or_default())
}

impl SiteSettings {
    pub fn tracking(&self) -> Value {
        json!({
            "ga": self.ga_id.as_ref().filter(|_| self.ga_enabled),
            "pixel": self.pixel_id.as_ref().filter(|_| self.pixel_enabled),
        })
    }
}

pub async fn save(settings: SiteSettings) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();
    let valid_ga = match settings.ga_id.as_deref() {
        Some(id) => id.strip_prefix("G-").is_some_and(|code| {
            (4..=20).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        }),
        None => !settings.ga_enabled,
    };
    if !valid_ga {
        errors.add("ga_id", "Enter a measurement ID such as G-A123456789.");
    }
    let valid_pixel = match settings.pixel_id.as_deref() {
        Some(id) => (5..=20).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()),
        None => !settings.pixel_enabled,
    };
    if !valid_pixel {
        errors.add("pixel_id", "Enter the numeric Meta Pixel ID.");
    }
    if settings.verification.as_ref().is_some_and(|token| {
        token.len() > 256
            || !token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    }) {
        errors.add(
            "verification",
            "Paste only the content value from the Google verification tag.",
        );
    }
    let text = &settings.description;
    if [&text.en, &text.id, &text.ja, &text.ar]
        .into_iter()
        .flatten()
        .any(|s| s.chars().count() > 320)
    {
        errors.add("description", "Limit each language to 320 characters.");
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    db::query!(
        "INSERT INTO site_settings (id, settings) VALUES (1, {settings})
                ON CONFLICT (id) DO UPDATE SET settings = excluded.settings"
    )
    .insert()
    .await?;
    Ok(())
}
