pub mod eprel;
pub mod structured_feed;

use std::future::Future;
use std::pin::Pin;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::actions::media::HttpClient;
use crate::actions::products::BenchmarkInput;
use crate::actions::reviews::ReviewInput;
use crate::actions::variants::VariantInput;
use crate::config::picapare::Picapare;
use crate::models::LocalizedText;

pub use eprel::{
    EPREL_ALLOWED_CATEGORIES, EPREL_COMMON_SPEC_KEYS, EPREL_REFRIGERATOR_EXTRA_KEYS, EPREL_SOURCE_NAME, EprelConnector,
    filter_eprel_specs,
};
pub use structured_feed::{STRUCTURED_FEED_SOURCE_NAME, StructuredFeedConnector};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct IngestionImageInput {
    pub source_url: String,
    #[serde(default)]
    pub variant_slug: Option<String>,
    #[serde(default)]
    pub alt_text: LocalizedText,
    #[serde(default)]
    pub is_primary: bool,
    #[serde(default)]
    pub sort_order: i32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CanonicalProductPayload {
    #[serde(default)]
    pub source_name: String,
    pub external_id: String,
    #[serde(default)]
    pub gtin: Option<String>,
    pub brand_slug: String,
    #[serde(default)]
    pub brand_name: Option<String>,
    pub model_code: String,
    pub category_slug: String,
    pub name: String,
    #[serde(default)]
    pub summary: LocalizedText,
    #[serde(default)]
    pub release_date: Option<String>,
    #[serde(default)]
    pub specs: Value,
    #[serde(default)]
    pub provenance: Value,
    #[serde(default)]
    pub variants: Vec<VariantInput>,
    #[serde(default)]
    pub images: Vec<IngestionImageInput>,
    #[serde(default)]
    pub reviews: Vec<ReviewInput>,
    #[serde(default)]
    pub benchmarks: Vec<BenchmarkInput>,
}

#[derive(Clone, Debug)]
pub struct IngestionContext {
    pub client: HttpClient,
    pub config: Picapare,
}

pub trait SourceConnector: Send + Sync {
    fn name(&self) -> &'static str;
    fn is_enrich_only(&self) -> bool;
    fn fetch<'a>(&'a self, ctx: &'a IngestionContext) -> BoxFuture<'a, laravel::Result<Vec<CanonicalProductPayload>>>;
}

pub fn build_connector(name: &str) -> laravel::Result<Box<dyn SourceConnector>> {
    match name.trim() {
        EPREL_SOURCE_NAME => Ok(Box::new(EprelConnector::new())),
        STRUCTURED_FEED_SOURCE_NAME => Ok(Box::new(StructuredFeedConnector::new())),
        other => Err(laravel::Error::msg(format!("unknown sync connector `{other}`"))),
    }
}

pub(crate) fn slugify_part(value: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in value.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    out.trim_end_matches('-').to_owned()
}
