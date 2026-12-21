use laravel::model::{create, update};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::models::{LocalizedText, Product, ProductReview, ReviewPlatform};

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ParsedReviewUrl {
    pub platform: ReviewPlatform,
    pub canonical_url: String,
    pub embed_id: Option<String>,
    pub thumbnail_url: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ReviewInput {
    pub url: String,
    pub title: String,
    #[serde(default)]
    pub creator_name: Option<String>,
    #[serde(default)]
    pub thumbnail_url: Option<String>,
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub verdict_summary: LocalizedText,
    #[serde(default)]
    pub sort_order: i32,
}

pub fn parse_review_url(raw_url: &str) -> laravel::Result<ParsedReviewUrl> {
    let mut parsed = Url::parse(raw_url.trim())
        .map_err(|err| laravel::Error::msg(format!("invalid review URL `{raw_url}`: {err}")))?;

    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(laravel::Error::msg("review URL must use http:// or https://"));
    }

    parsed.set_fragment(None);

    let host = parsed
        .host_str()
        .map(|h| h.trim_end_matches('.').to_ascii_lowercase())
        .ok_or_else(|| laravel::Error::msg("review URL is missing a host"))?;

    if let Some(video_id) = parse_youtube_id(&host, &parsed) {
        return Ok(ParsedReviewUrl {
            platform: ReviewPlatform::Youtube,
            canonical_url: format!("https://www.youtube.com/watch?v={video_id}"),
            thumbnail_url: Some(format!("https://img.youtube.com/vi/{video_id}/hqdefault.jpg")),
            embed_id: Some(video_id),
        });
    }

    if is_tiktok_host(&host) {
        let (canonical_url, embed_id) = canonicalize_tiktok(&parsed);
        return Ok(ParsedReviewUrl {
            platform: ReviewPlatform::Tiktok,
            canonical_url,
            embed_id,
            thumbnail_url: None,
        });
    }

    if is_instagram_host(&host) {
        let (canonical_url, embed_id) = canonicalize_instagram(&parsed);
        return Ok(ParsedReviewUrl {
            platform: ReviewPlatform::Instagram,
            canonical_url,
            embed_id,
            thumbnail_url: None,
        });
    }

    strip_tracking_params(&mut parsed);

    Ok(ParsedReviewUrl {
        platform: ReviewPlatform::Article,
        canonical_url: parsed.into(),
        embed_id: None,
        thumbnail_url: None,
    })
}

pub async fn upsert_review(product_id: u64, input: ReviewInput) -> laravel::Result<ProductReview> {
    Product::find_or_fail(product_id).await?;

    let title = input.title.trim();
    if title.is_empty() {
        return Err(laravel::Error::msg("review title cannot be empty"));
    }

    let parsed = parse_review_url(&input.url)?;
    let thumbnail_url = input
        .thumbnail_url
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .or(parsed.thumbnail_url);

    let existing = ProductReview::query()
        .filter(ProductReview::product_id.eq(product_id) & ProductReview::canonical_url.eq(&parsed.canonical_url))
        .first()
        .await?;

    if let Some(mut review) = existing {
        update!(review {
            platform: parsed.platform,
            url: input.url.trim(),
            embed_id: parsed.embed_id,
            title,
            creator_name: input.creator_name,
            thumbnail_url,
            locale: input.locale,
            verdict_summary: input.verdict_summary,
            sort_order: input.sort_order,
        })
        .await?;
        return Ok(review);
    }

    create!(ProductReview {
        product_id,
        platform: parsed.platform,
        url: input.url.trim(),
        canonical_url: parsed.canonical_url,
        embed_id: parsed.embed_id,
        title,
        creator_name: input.creator_name,
        thumbnail_url,
        locale: input.locale,
        verdict_summary: input.verdict_summary,
        sort_order: input.sort_order,
    })
    .await
}

pub async fn delete_review(review_id: u64) -> laravel::Result<()> {
    let review = ProductReview::find(review_id)
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("unknown review id `{review_id}`")))?;
    review.delete().await
}

fn parse_youtube_id(host: &str, url: &Url) -> Option<String> {
    let segments: Vec<&str> = url
        .path_segments()
        .map(|iter| iter.filter(|seg| !seg.is_empty()).collect())
        .unwrap_or_default();

    let candidate = if host == "youtu.be" {
        segments.first().map(|s| (*s).to_owned())
    } else if matches!(host, "youtube.com" | "www.youtube.com" | "m.youtube.com") {
        if segments.first() == Some(&"watch") {
            url.query_pairs()
                .find(|(key, _)| key == "v")
                .map(|(_, value)| value.into_owned())
        } else if matches!(segments.first(), Some(&"shorts" | &"embed" | &"live")) {
            segments.get(1).map(|s| (*s).to_owned())
        } else {
            None
        }
    } else {
        None
    }?;

    if !candidate.is_empty()
        && candidate
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        Some(candidate)
    } else {
        None
    }
}

fn is_tiktok_host(host: &str) -> bool {
    matches!(
        host,
        "tiktok.com" | "www.tiktok.com" | "m.tiktok.com" | "vm.tiktok.com" | "vt.tiktok.com"
    )
}

fn canonicalize_tiktok(url: &Url) -> (String, Option<String>) {
    let segments: Vec<&str> = url
        .path_segments()
        .map(|iter| iter.filter(|seg| !seg.is_empty()).collect())
        .unwrap_or_default();

    if segments.len() >= 3 && segments[0].starts_with('@') && segments[0].len() > 1 && segments[1] == "video" {
        let user = segments[0];
        let id = segments[2];
        if !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return (format!("https://www.tiktok.com/{user}/video/{id}"), Some(id.to_owned()));
        }
    }

    let mut clean = url.clone();
    strip_tracking_params(&mut clean);
    (clean.into(), None)
}

fn is_instagram_host(host: &str) -> bool {
    matches!(host, "instagram.com" | "www.instagram.com")
}

fn canonicalize_instagram(url: &Url) -> (String, Option<String>) {
    let segments: Vec<&str> = url
        .path_segments()
        .map(|iter| iter.filter(|seg| !seg.is_empty()).collect())
        .unwrap_or_default();

    if segments.len() >= 2 && matches!(segments[0], "reel" | "reels" | "p" | "tv") {
        let kind = if segments[0] == "reels" { "reel" } else { segments[0] };
        let code = segments[1];
        if !code.is_empty()
            && code
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return (
                format!("https://www.instagram.com/{kind}/{code}/"),
                Some(code.to_owned()),
            );
        }
    }

    let mut clean = url.clone();
    strip_tracking_params(&mut clean);
    (clean.into(), None)
}

fn strip_tracking_params(url: &mut Url) {
    let mut kept: Vec<(String, String)> = url
        .query_pairs()
        .filter(|(key, _)| !is_tracking_param(key))
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();

    kept.sort();

    if kept.is_empty() {
        url.set_query(None);
    } else {
        let mut serializer = url.query_pairs_mut();
        serializer.clear();
        for (key, value) in kept {
            serializer.append_pair(&key, &value);
        }
    }
}

fn is_tracking_param(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    lower.starts_with("utm_") || matches!(lower.as_str(), "si" | "fbclid" | "gclid" | "igsh" | "igshid")
}
