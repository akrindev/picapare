use laravel::prelude::*;

use crate::services::ingestion::{BoxFuture, CanonicalProductPayload, IngestionContext, SourceConnector};

pub const STRUCTURED_FEED_SOURCE_NAME: &str = "structured_feed";

/// Reads `CanonicalProductPayload[]` JSON from a local file path or HTTP(S) URL (`PICAPARE_FEED_SOURCE`).
#[derive(Clone, Debug, Default)]
pub struct StructuredFeedConnector {
    source_override: Option<String>,
    bearer_token_override: Option<String>,
}

impl StructuredFeedConnector {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_source(source: impl Into<String>, bearer_token: Option<String>) -> Self {
        Self {
            source_override: Some(source.into()),
            bearer_token_override: bearer_token,
        }
    }
}

impl SourceConnector for StructuredFeedConnector {
    fn name(&self) -> &'static str {
        STRUCTURED_FEED_SOURCE_NAME
    }

    fn is_enrich_only(&self) -> bool {
        false
    }

    fn fetch<'a>(&'a self, ctx: &'a IngestionContext) -> BoxFuture<'a, laravel::Result<Vec<CanonicalProductPayload>>> {
        Box::pin(async move {
            let source = self
                .source_override
                .as_deref()
                .or(ctx.config.feed_source.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| laravel::Error::msg("PICAPARE_FEED_SOURCE is not configured"))?;

            let mut payloads: Vec<CanonicalProductPayload> = if source.starts_with("https://")
                || source.starts_with("http://")
            {
                let mut request = ctx
                    .client
                    .get(source)
                    .accept_json()
                    .timeout(30.seconds())
                    .ensure_successful();

                let token = self
                    .bearer_token_override
                    .as_deref()
                    .or(ctx.config.feed_bearer_token.as_deref())
                    .map(str::trim)
                    .filter(|s| !s.is_empty());
                if let Some(bearer) = token {
                    request = request.token(bearer);
                }

                request.await?.json()?
            } else {
                let raw = tokio::fs::read_to_string(source)
                    .await
                    .map_err(|err| laravel::Error::msg(format!("failed to read structured feed `{source}`: {err}")))?;
                serde_json::from_str(&raw)
                    .map_err(|err| laravel::Error::msg(format!("invalid JSON in structured feed `{source}`: {err}")))?
            };

            for payload in &mut payloads {
                if payload.source_name.trim().is_empty() {
                    payload.source_name = STRUCTURED_FEED_SOURCE_NAME.to_owned();
                }
            }

            Ok(payloads)
        })
    }
}
