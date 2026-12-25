pub mod benchmarks;
pub mod blog_posts;
pub mod blog_taxonomies;
pub mod comparisons;
pub mod dashboard;
pub mod images;
pub mod mcp_tokens;
pub mod products;
pub mod reviews;
pub mod sessions;
pub mod settings;
pub mod sync_runs;
pub mod variants;

use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use crate::models::LocalizedText;

#[laravel::input]
#[derive(Default)]
pub struct LocalizedTextInput {
    pub id: Option<String>,
    pub en: Option<String>,
    pub ja: Option<String>,
    pub ar: Option<String>,
}

impl LocalizedTextInput {
    pub fn into_localized(self) -> LocalizedText {
        LocalizedText {
            id: clean_opt(self.id),
            en: clean_opt(self.en),
            ja: clean_opt(self.ja),
            ar: clean_opt(self.ar),
        }
    }
}

impl From<LocalizedTextInput> for LocalizedText {
    fn from(value: LocalizedTextInput) -> Self {
        value.into_localized()
    }
}

pub(crate) fn clean_opt(value: Option<String>) -> Option<String> {
    value.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
}

pub(crate) fn parse_json_object(value: Value, field: &str) -> laravel::Result<Value> {
    match value {
        Value::Null => Ok(Value::Object(Map::new())),
        Value::Object(map) => Ok(Value::Object(map)),
        Value::String(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Ok(Value::Object(Map::new()));
            }
            let parsed: Value = serde_json::from_str(trimmed)
                .map_err(|err| invalid_field(field, format!("Invalid JSON object: {err}")))?;
            if parsed.is_object() {
                Ok(parsed)
            } else {
                Err(invalid_field(field, "Must be a JSON object."))
            }
        }
        _ => Err(invalid_field(field, "Must be a JSON object.")),
    }
}

pub(crate) fn invalid_field(field: impl Into<String>, message: impl Into<String>) -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add(field.into(), message.into());
    errors.into()
}

pub(crate) fn error_on_field(field: &str, err: laravel::Error) -> laravel::Error {
    invalid_field(field, err.to_string())
}

pub(crate) fn product_error_field(err: &laravel::Error) -> &'static str {
    let msg = err.to_string().to_ascii_lowercase();
    if msg.contains("image") || msg.contains("publish") {
        "status"
    } else if msg.contains("spec") {
        "base_specs"
    } else if msg.contains("category") {
        "category_slug"
    } else if msg.contains("gtin") {
        "gtin"
    } else if msg.contains("canonical_key") {
        "canonical_key"
    } else {
        "name"
    }
}
