use std::collections::HashSet;
use std::time::Duration;

use laravel::cache;
pub use laravel::http::client::Client as HttpClient;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::actions::reviews::parse_review_url;
use crate::config::picapare::Picapare;
use crate::models::ReviewPlatform;

pub const DEFAULT_SERPER_API_URL: &str = "https://google.serper.dev/videos";
pub const DEFAULT_YOUTUBE_API_URL: &str = "https://www.googleapis.com/youtube/v3/search";
pub const DEFAULT_TAVILY_API_URL: &str = "https://api.tavily.com/search";

const DEFAULT_LIMIT: usize = 10;
const MAX_LIMIT: usize = 25;
const REQUEST_TIMEOUT_SECS: i64 = 10;

#[derive(Debug, Error)]
pub enum ReviewSearchConfigError {
    #[error("Review search API key is not configured. Set PICAPARE_REVIEW_SEARCH_API_KEY.")]
    MissingApiKey,
    #[error("Unsupported review search provider `{0}`. Expected one of: serper, youtube, tavily.")]
    UnsupportedProvider(String),
    #[error("Review search query cannot be empty.")]
    EmptyQuery,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReviewSearchQuery {
    pub query: String,
    pub platform: Option<ReviewPlatform>,
    pub locale: Option<String>,
    pub limit: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewSearchResult {
    pub platform: ReviewPlatform,
    pub url: String,
    pub canonical_url: String,
    pub embed_id: Option<String>,
    pub title: String,
    pub creator_name: Option<String>,
    pub thumbnail_url: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewSearchResponse {
    pub provider: String,
    pub query: String,
    pub cached: bool,
    pub ttl_hours: u64,
    pub results: Vec<ReviewSearchResult>,
}

struct RawHit {
    url: String,
    title: String,
    creator_name: Option<String>,
    thumbnail_url: Option<String>,
}

pub async fn search_reviews(
    query: ReviewSearchQuery,
    client: &HttpClient,
    config: &Picapare,
) -> laravel::Result<ReviewSearchResponse> {
    let provider = config.review_search_provider.trim().to_ascii_lowercase();
    let default_url =
        default_api_url(&provider).ok_or_else(|| ReviewSearchConfigError::UnsupportedProvider(provider.clone()))?;

    let api_key = config
        .review_search_api_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .ok_or(ReviewSearchConfigError::MissingApiKey)?;

    let trimmed_query = query.query.trim().to_owned();
    if trimmed_query.is_empty() {
        return Err(ReviewSearchConfigError::EmptyQuery.into());
    }

    let api_url = config
        .review_search_api_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .unwrap_or(default_url);

    let locale = query
        .locale
        .as_deref()
        .map(|loc| loc.trim().to_ascii_lowercase())
        .filter(|loc| !loc.is_empty());

    let limit = if query.limit == 0 {
        DEFAULT_LIMIT
    } else {
        query.limit.min(MAX_LIMIT)
    };

    let ttl_hours = config.review_search_cache_hours.max(1);
    let ttl = Duration::from_secs(ttl_hours * 3600);
    let cache_key = build_cache_key(&provider, query.platform, locale.as_deref(), &trimmed_query, limit);

    let mut cache_hit = true;
    let mut response: ReviewSearchResponse = cache::remember(&cache_key, ttl, async || {
        cache_hit = false;
        let raw_hits = fetch_provider_hits(
            &provider,
            api_url,
            api_key,
            &trimmed_query,
            query.platform,
            locale.as_deref(),
            limit,
            client,
        )
        .await?;

        let results = normalize_and_dedup(raw_hits, query.platform, limit);

        Ok(ReviewSearchResponse {
            provider: provider.clone(),
            query: trimmed_query.clone(),
            cached: false,
            ttl_hours,
            results,
        })
    })
    .await?;

    response.cached = cache_hit;
    Ok(response)
}

fn default_api_url(provider: &str) -> Option<&'static str> {
    match provider {
        "serper" => Some(DEFAULT_SERPER_API_URL),
        "youtube" => Some(DEFAULT_YOUTUBE_API_URL),
        "tavily" => Some(DEFAULT_TAVILY_API_URL),
        _ => None,
    }
}

fn build_cache_key(
    provider: &str,
    platform: Option<ReviewPlatform>,
    locale: Option<&str>,
    query: &str,
    limit: usize,
) -> String {
    let normalized_query = query.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let query_hash = hex::encode(Sha256::digest(normalized_query.as_bytes()));
    let platform_key = platform.map(platform_slug).unwrap_or("all");
    let locale_key = locale.unwrap_or("all");

    format!("review_search:{provider}:{platform_key}:{locale_key}:{query_hash}:{limit}")
}

fn platform_slug(platform: ReviewPlatform) -> &'static str {
    match platform {
        ReviewPlatform::Youtube => "youtube",
        ReviewPlatform::Tiktok => "tiktok",
        ReviewPlatform::Instagram => "instagram",
        ReviewPlatform::Article => "article",
        ReviewPlatform::Other => "other",
    }
}

fn scoped_query(query: &str, platform: Option<ReviewPlatform>) -> String {
    if query.to_ascii_lowercase().contains("site:") {
        return query.to_owned();
    }

    match platform {
        Some(ReviewPlatform::Youtube) => format!("site:youtube.com {query}"),
        Some(ReviewPlatform::Tiktok) => format!("site:tiktok.com {query}"),
        Some(ReviewPlatform::Instagram) => format!("site:instagram.com {query}"),
        Some(ReviewPlatform::Article | ReviewPlatform::Other) | None => query.to_owned(),
    }
}

#[allow(clippy::too_many_arguments)]
async fn fetch_provider_hits(
    provider: &str,
    api_url: &str,
    api_key: &str,
    query: &str,
    platform: Option<ReviewPlatform>,
    locale: Option<&str>,
    limit: usize,
    client: &HttpClient,
) -> laravel::Result<Vec<RawHit>> {
    match provider {
        "serper" => fetch_serper(api_url, api_key, query, platform, locale, limit, client).await,
        "youtube" => {
            if matches!(platform, Some(p) if p != ReviewPlatform::Youtube) {
                return Ok(Vec::new());
            }
            fetch_youtube(api_url, api_key, query, locale, limit, client).await
        }
        "tavily" => fetch_tavily(api_url, api_key, query, platform, limit, client).await,
        _ => Err(ReviewSearchConfigError::UnsupportedProvider(provider.to_owned()).into()),
    }
}

async fn fetch_serper(
    api_url: &str,
    api_key: &str,
    query: &str,
    platform: Option<ReviewPlatform>,
    locale: Option<&str>,
    limit: usize,
    client: &HttpClient,
) -> laravel::Result<Vec<RawHit>> {
    let mut body = json!({
        "q": scoped_query(query, platform),
        "num": limit,
    });
    if let Some(loc) = locale {
        body["hl"] = Value::String(loc.to_owned());
    }

    let payload: Value = client
        .post(api_url)
        .header("X-API-KEY", api_key)
        .accept_json()
        .json(body)
        .timeout(REQUEST_TIMEOUT_SECS.seconds())
        .ensure_successful()
        .await?
        .json()?;

    let items = payload
        .get("videos")
        .and_then(Value::as_array)
        .or_else(|| payload.get("organic").and_then(Value::as_array))
        .ok_or_else(|| unexpected_payload_error("serper", &payload))?;

    Ok(items
        .iter()
        .filter_map(|item| {
            let url = clean_str(item.get("link"))?;
            let title = clean_str(item.get("title"))?;
            let creator_name = clean_str(item.get("channel")).or_else(|| clean_str(item.get("source")));
            let thumbnail_url = clean_str(item.get("imageUrl")).or_else(|| clean_str(item.get("thumbnailUrl")));
            Some(RawHit {
                url,
                title,
                creator_name,
                thumbnail_url,
            })
        })
        .collect())
}

async fn fetch_youtube(
    api_url: &str,
    api_key: &str,
    query: &str,
    locale: Option<&str>,
    limit: usize,
    client: &HttpClient,
) -> laravel::Result<Vec<RawHit>> {
    let max_results = limit.to_string();
    let mut params = vec![
        ("part", "snippet"),
        ("type", "video"),
        ("q", query),
        ("maxResults", max_results.as_str()),
        ("key", api_key),
    ];
    if let Some(loc) = locale {
        params.push(("relevanceLanguage", loc));
    }

    let payload: Value = client
        .get(api_url)
        .query(params)
        .accept_json()
        .timeout(REQUEST_TIMEOUT_SECS.seconds())
        .ensure_successful()
        .await?
        .json()?;

    let items = payload
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| unexpected_payload_error("youtube", &payload))?;

    Ok(items
        .iter()
        .filter_map(|item| {
            let video_id = clean_str(item.pointer("/id/videoId"))?;
            let snippet = item.get("snippet")?;
            let title = clean_str(snippet.get("title"))?;
            let creator_name = clean_str(snippet.get("channelTitle"));
            let thumbnail_url = clean_str(snippet.pointer("/thumbnails/high/url"))
                .or_else(|| clean_str(snippet.pointer("/thumbnails/medium/url")))
                .or_else(|| clean_str(snippet.pointer("/thumbnails/default/url")));
            Some(RawHit {
                url: format!("https://www.youtube.com/watch?v={video_id}"),
                title,
                creator_name,
                thumbnail_url,
            })
        })
        .collect())
}

async fn fetch_tavily(
    api_url: &str,
    api_key: &str,
    query: &str,
    platform: Option<ReviewPlatform>,
    limit: usize,
    client: &HttpClient,
) -> laravel::Result<Vec<RawHit>> {
    let body = json!({
        "query": scoped_query(query, platform),
        "max_results": limit,
        "search_depth": "basic",
        "include_images": false,
    });

    let payload: Value = client
        .post(api_url)
        .token(api_key)
        .accept_json()
        .json(body)
        .timeout(REQUEST_TIMEOUT_SECS.seconds())
        .ensure_successful()
        .await?
        .json()?;

    let items = payload
        .get("results")
        .and_then(Value::as_array)
        .ok_or_else(|| unexpected_payload_error("tavily", &payload))?;

    Ok(items
        .iter()
        .filter_map(|item| {
            let url = clean_str(item.get("url"))?;
            let title = clean_str(item.get("title"))?;
            let creator_name = clean_str(item.get("author"));
            let thumbnail_url = clean_str(item.get("image")).or_else(|| clean_str(item.get("thumbnail")));
            Some(RawHit {
                url,
                title,
                creator_name,
                thumbnail_url,
            })
        })
        .collect())
}

fn normalize_and_dedup(
    hits: Vec<RawHit>,
    platform_filter: Option<ReviewPlatform>,
    limit: usize,
) -> Vec<ReviewSearchResult> {
    let mut seen = HashSet::new();
    let mut results = Vec::new();

    for hit in hits {
        let Ok(parsed) = parse_review_url(&hit.url) else {
            continue;
        };

        if let Some(expected) = platform_filter
            && expected != ReviewPlatform::Other
            && parsed.platform != expected
        {
            continue;
        }

        if !seen.insert(parsed.canonical_url.clone()) {
            continue;
        }

        results.push(ReviewSearchResult {
            platform: parsed.platform,
            url: hit.url,
            canonical_url: parsed.canonical_url,
            embed_id: parsed.embed_id,
            title: hit.title,
            creator_name: hit.creator_name,
            thumbnail_url: hit.thumbnail_url.or(parsed.thumbnail_url),
        });

        if results.len() >= limit {
            break;
        }
    }

    results
}

fn clean_str(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn unexpected_payload_error(provider: &str, payload: &Value) -> laravel::Error {
    if let Some(error) = payload.get("error") {
        laravel::Error::msg(format!("{provider} review search returned error payload: {error}"))
    } else {
        laravel::Error::msg(format!("{provider} review search response is missing results array"))
    }
}
