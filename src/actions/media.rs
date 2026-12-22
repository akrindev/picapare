use std::collections::BTreeSet;
use std::future::Future;
use std::io::Cursor;
use std::net::{IpAddr, SocketAddr};

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ExtendedColorType, ImageEncoder, ImageReader, Limits};
use ipnet::{Ipv4Net, Ipv6Net};
use laravel::db::{self, col, values};
pub use laravel::http::client::{Client as HttpClient, reqwest};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::stream::TryStreamExt;
use sha2::{Digest, Sha256};
use url::{Host, Url};

use crate::models::{Category, LocalizedText, Product, ProductImage, ProductStatus, ProductVariant};

pub const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024;
pub const MAX_IMAGE_WIDTH: u32 = 1600;
pub const MAX_IMAGE_DIMENSION: u32 = 10_000;
pub const MAX_IMAGE_ALLOC_BYTES: u64 = 128 * 1024 * 1024;
pub const WEBP_QUALITY: f32 = 82.0;
const JPEG_FALLBACK_QUALITY: u8 = 82;
const MAX_REDIRECTS: usize = 5;
pub const ALLOWED_IMAGE_MIMES: &[&str] = &["image/jpeg", "image/png", "image/webp"];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompressedImage {
    pub bytes: Vec<u8>,
    pub ext: &'static str,
    pub mime_type: &'static str,
    pub content_hash: String,
}

pub fn compress_image(raw: &[u8]) -> laravel::Result<CompressedImage> {
    if raw.is_empty() {
        return Err(laravel::Error::msg("image payload is empty"));
    }
    if raw.len() > MAX_IMAGE_BYTES {
        return Err(laravel::Error::msg(format!(
            "image exceeds maximum allowed size of {MAX_IMAGE_BYTES} bytes"
        )));
    }

    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_DIMENSION);
    limits.max_image_height = Some(MAX_IMAGE_DIMENSION);
    limits.max_alloc = Some(MAX_IMAGE_ALLOC_BYTES);

    let mut reader = ImageReader::new(Cursor::new(raw))
        .with_guessed_format()
        .map_err(|err| laravel::Error::msg(format!("invalid image payload: {err}")))?;
    reader.limits(limits);

    let decoded = reader
        .decode()
        .map_err(|err| laravel::Error::msg(format!("invalid or oversized image payload: {err}")))?;

    let resized = downscale_if_oversized(decoded);

    let (bytes, ext, mime_type) = encode_webp_or_jpeg(&resized)?;
    let content_hash = hex::encode(Sha256::digest(&bytes));

    Ok(CompressedImage {
        bytes,
        ext,
        mime_type,
        content_hash,
    })
}

async fn compress_image_blocking(raw: Vec<u8>) -> laravel::Result<CompressedImage> {
    tokio::task::spawn_blocking(move || compress_image(&raw))
        .await
        .map_err(|err| laravel::Error::msg(format!("image compression task failed: {err}")))?
}

pub async fn assert_safe_public_url(raw_url: &str) -> laravel::Result<Url> {
    let (url, _) = resolve_safe_public_url(raw_url).await?;
    Ok(url)
}

async fn resolve_safe_public_url(raw_url: &str) -> laravel::Result<(Url, Vec<SocketAddr>)> {
    let (url, ips) = validate_url_and_ips_with_resolver(raw_url, |host, port| async move {
        let addrs: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), port))
            .await
            .map_err(|err| laravel::Error::msg(format!("failed to resolve host `{host}`: {err}")))?
            .collect();
        Ok(addrs.into_iter().map(|addr| addr.ip()).collect())
    })
    .await?;

    let port = url.port_or_known_default().unwrap_or(443);
    let pinned = ips.into_iter().map(|ip| SocketAddr::new(ip, port)).collect();
    Ok((url, pinned))
}

pub async fn validate_url_with_resolver<F, Fut>(raw_url: &str, resolver: F) -> laravel::Result<Url>
where
    F: FnOnce(String, u16) -> Fut,
    Fut: Future<Output = laravel::Result<Vec<IpAddr>>>,
{
    let (url, _) = validate_url_and_ips_with_resolver(raw_url, resolver).await?;
    Ok(url)
}

async fn validate_url_and_ips_with_resolver<F, Fut>(raw_url: &str, resolver: F) -> laravel::Result<(Url, Vec<IpAddr>)>
where
    F: FnOnce(String, u16) -> Fut,
    Fut: Future<Output = laravel::Result<Vec<IpAddr>>>,
{
    let parsed = Url::parse(raw_url.trim())
        .map_err(|err| laravel::Error::msg(format!("invalid image URL `{raw_url}`: {err}")))?;

    if parsed.scheme() != "https" {
        return Err(laravel::Error::msg("only https:// image URLs are allowed"));
    }

    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(laravel::Error::msg("image URL must not contain embedded credentials"));
    }

    let host = parsed
        .host()
        .ok_or_else(|| laravel::Error::msg("image URL is missing a host"))?;

    let resolved_ips = match host {
        Host::Ipv4(ip) => {
            reject_if_blocked_ip(IpAddr::V4(ip))?;
            vec![IpAddr::V4(ip)]
        }
        Host::Ipv6(ip) => {
            reject_if_blocked_ip(IpAddr::V6(ip))?;
            vec![IpAddr::V6(ip)]
        }
        Host::Domain(domain) => {
            let normalized = domain.trim_end_matches('.').to_ascii_lowercase();
            if is_blocked_hostname(&normalized) {
                return Err(laravel::Error::msg(format!("host `{normalized}` is not allowed")));
            }
            if let Ok(ip) = normalized.parse::<IpAddr>() {
                reject_if_blocked_ip(ip)?;
                vec![ip]
            } else {
                let port = parsed.port_or_known_default().unwrap_or(443);
                let ips = resolver(normalized.clone(), port).await?;
                if ips.is_empty() {
                    return Err(laravel::Error::msg(format!(
                        "host `{normalized}` did not resolve to any IP address"
                    )));
                }
                for &ip in &ips {
                    reject_if_blocked_ip(ip)?;
                }
                ips
            }
        }
    };

    Ok((parsed, resolved_ips))
}

pub async fn fetch_and_compress_image(source_url: &str, client: &HttpClient) -> laravel::Result<CompressedImage> {
    let raw = fetch_safe_image_bytes(source_url, client).await?;
    compress_image_blocking(raw).await
}

async fn validate_image_target(product: &Product, variant_id: Option<u64>) -> laravel::Result<(String, String)> {
    let category = Category::find_or_fail(product.category_id).await?;
    let category_slug = validate_path_segment(&category.slug, "category slug")?.to_owned();
    let product_slug = validate_path_segment(&product.slug, "product slug")?.to_owned();

    if let Some(vid) = variant_id {
        let belongs = ProductVariant::query()
            .filter(ProductVariant::id.eq(vid) & ProductVariant::product_id.eq(product.id))
            .exists()
            .await?;
        if !belongs {
            return Err(laravel::Error::msg(format!(
                "variant `{vid}` does not belong to product `{}`",
                product.id
            )));
        }
    }

    Ok((category_slug, product_slug))
}

#[allow(clippy::too_many_arguments)]
pub async fn store_compressed_product_image(
    product: &Product,
    variant_id: Option<u64>,
    compressed: &CompressedImage,
    source_url: Option<&str>,
    alt_text: LocalizedText,
    is_primary: bool,
    sort_order: i32,
    disk: &str,
) -> laravel::Result<ProductImage> {
    let (category_slug, product_slug) = validate_image_target(product, variant_id).await?;

    if let Some(existing) = find_product_image_by_hash(product.id, &compressed.content_hash).await? {
        return Ok(existing);
    }

    let path = format!(
        "products/{category_slug}/{product_slug}/{}.{}",
        compressed.content_hash, compressed.ext
    );
    storage::disk(disk)?.put(&path, compressed.bytes.as_slice()).await?;

    let insert_result = db::transaction(async |_| {
        if let Some(existing) = find_product_image_by_hash(product.id, &compressed.content_hash).await? {
            return Ok(existing);
        }

        if is_primary && variant_id.is_none() {
            db::table("product_images")
                .filter(col("product_id").eq(product.id) & col("variant_id").is_null() & col("is_primary").eq(true))
                .update(values! { is_primary: false })
                .await?;
        }

        let image = create!(ProductImage {
            product_id: product.id,
            variant_id,
            storage_disk: disk,
            path_or_url: &path,
            source_url: source_url.map(str::to_owned),
            content_hash: &compressed.content_hash,
            alt_text: alt_text.clone(),
            is_primary,
            sort_order,
        })
        .await?;

        Ok(image)
    })
    .await;

    match insert_result {
        Ok(image) => Ok(image),
        Err(err) => {
            // Re-check for concurrent content-hash insert before removing the content-addressed blob.
            if let Ok(Some(existing)) = find_product_image_by_hash(product.id, &compressed.content_hash).await {
                return Ok(existing);
            }
            let _ = storage::disk(disk)?.delete(&path).await;
            Err(err)
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn store_product_image_bytes(
    product: &Product,
    variant_id: Option<u64>,
    raw: &[u8],
    source_url: Option<&str>,
    alt_text: LocalizedText,
    is_primary: bool,
    sort_order: i32,
    disk: &str,
) -> laravel::Result<ProductImage> {
    let _ = validate_image_target(product, variant_id).await?;
    let compressed = compress_image_blocking(raw.to_vec()).await?;
    store_compressed_product_image(
        product,
        variant_id,
        &compressed,
        source_url,
        alt_text,
        is_primary,
        sort_order,
        disk,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn mirror_from_url(
    product: &Product,
    variant_id: Option<u64>,
    source_url: &str,
    alt_text: LocalizedText,
    is_primary: bool,
    sort_order: i32,
    client: &HttpClient,
    disk: &str,
) -> laravel::Result<ProductImage> {
    let raw = fetch_safe_image_bytes(source_url, client).await?;
    store_product_image_bytes(
        product,
        variant_id,
        &raw,
        Some(source_url),
        alt_text,
        is_primary,
        sort_order,
        disk,
    )
    .await
}

pub async fn store_blog_cover_bytes(post_slug: &str, raw: &[u8], disk: &str) -> laravel::Result<String> {
    let post_slug = validate_path_segment(post_slug, "blog post slug")?;
    let compressed = compress_image_blocking(raw.to_vec()).await?;
    let path = format!("blog/{post_slug}/{}.{}", compressed.content_hash, compressed.ext);

    let disk_handle = storage::disk(disk)?;
    if !disk_handle.exists(&path).await? {
        disk_handle.put(&path, compressed.bytes.as_slice()).await?;
    }

    Ok(path)
}

pub async fn mirror_blog_cover(
    post_slug: &str,
    source_url: &str,
    client: &HttpClient,
    disk: &str,
) -> laravel::Result<String> {
    let raw = fetch_safe_image_bytes(source_url, client).await?;
    store_blog_cover_bytes(post_slug, &raw, disk).await
}

pub async fn reorder_images(product: &Product, image_ids: &[u64]) -> laravel::Result<Vec<ProductImage>> {
    if image_ids.is_empty() {
        return Err(laravel::Error::msg("reorder action requires non-empty image_ids"));
    }

    let mut seen = BTreeSet::new();
    for &id in image_ids {
        if !seen.insert(id) {
            return Err(laravel::Error::msg(format!("duplicate image_id `{id}` in reorder")));
        }
    }

    let existing = ProductImage::query()
        .filter(ProductImage::product_id.eq(product.id))
        .get()
        .await?;
    let valid_ids: BTreeSet<u64> = existing.iter().map(|img| img.id).collect();
    for &id in image_ids {
        if !valid_ids.contains(&id) {
            return Err(laravel::Error::msg(format!(
                "image `{id}` does not belong to product `{}`",
                product.slug
            )));
        }
    }

    db::transaction(async |_| {
        for (index, &image_id) in image_ids.iter().enumerate() {
            db::table("product_images")
                .filter(col("id").eq(image_id) & col("product_id").eq(product.id))
                .update(values! { sort_order: index as i32 })
                .await?;
        }
        Ok(())
    })
    .await?;

    ProductImage::query()
        .filter(ProductImage::product_id.eq(product.id))
        .order_by(ProductImage::sort_order)
        .order_by(ProductImage::id)
        .get()
        .await
}

pub async fn set_primary_image(image_id: u64) -> laravel::Result<ProductImage> {
    db::transaction(async |_| {
        let mut image = ProductImage::find(image_id)
            .await?
            .ok_or_else(|| laravel::Error::msg(format!("unknown image id `{image_id}`")))?;

        let mut scope = db::table("product_images").filter(col("product_id").eq(image.product_id));
        scope = match image.variant_id {
            Some(vid) => scope.filter(col("variant_id").eq(vid)),
            None => scope.filter(col("variant_id").is_null()),
        };
        scope
            .filter(col("is_primary").eq(true))
            .update(values! { is_primary: false })
            .await?;

        update!(image { is_primary: true }).await?;
        Ok(image)
    })
    .await
}

pub async fn image_url(storage_disk: &str, path_or_url: &str) -> Option<String> {
    let trimmed = path_or_url.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
        return Some(trimmed.to_owned());
    }

    storage::disk(storage_disk)
        .ok()?
        .url(trimmed)
        .await
        .ok()
        .map(|url| url.trim().to_owned())
        .filter(|url| !url.is_empty())
}

pub async fn delete_unreferenced_blob(disk_name: &str, path: &str) -> laravel::Result<()> {
    let still_referenced = ProductImage::query()
        .filter(ProductImage::storage_disk.eq(disk_name) & ProductImage::path_or_url.eq(path))
        .exists()
        .await?;
    if !still_referenced {
        storage::disk(disk_name)?.delete(path).await?;
    }

    Ok(())
}

pub async fn delete_image(image_id: u64) -> laravel::Result<()> {
    let (disk_name, path) = db::transaction(async |_| {
        let image = ProductImage::find_or_fail(image_id).await?;
        let product = Product::find_or_fail(image.product_id).await?;

        if product.status == ProductStatus::Published {
            let count = ProductImage::query()
                .filter(ProductImage::product_id.eq(product.id))
                .count()
                .await?;
            if count <= 1 {
                return Err(laravel::Error::msg(
                    "cannot delete the last image of a published product",
                ));
            }
        }

        let disk_name = image.storage_disk.clone();
        let path = image.path_or_url.clone();
        image.delete().await?;

        Ok((disk_name, path))
    })
    .await?;

    delete_unreferenced_blob(&disk_name, &path).await
}

async fn fetch_safe_image_bytes(source_url: &str, client: &HttpClient) -> laravel::Result<Vec<u8>> {
    let (mut current_url, mut pinned_addrs) = resolve_safe_public_url(source_url).await?;

    for attempt in 0..=MAX_REDIRECTS {
        let pin_host = match current_url.host() {
            Some(Host::Domain(domain)) => Some(domain.to_owned()),
            _ => None,
        };
        let addrs_for_req = pinned_addrs.clone();

        let response = client
            .get(current_url.as_str())
            .timeout(10.seconds())
            .configure_transport(move |transport| {
                let transport = transport.redirect(reqwest::redirect::Policy::none());
                if let Some(host) = &pin_host {
                    transport.resolve_to_addrs(host, &addrs_for_req)
                } else {
                    transport
                }
            })
            .stream()
            .await?;

        if response.redirect() {
            if attempt == MAX_REDIRECTS {
                return Err(laravel::Error::msg("too many redirects while fetching image"));
            }
            let location = response
                .header("location")
                .ok_or_else(|| laravel::Error::msg("redirect response is missing a Location header"))?;
            let next_url = current_url
                .join(location)
                .map_err(|err| laravel::Error::msg(format!("invalid redirect URL `{location}`: {err}")))?;
            (current_url, pinned_addrs) = resolve_safe_public_url(next_url.as_str()).await?;
            continue;
        }

        if !response.successful() {
            return Err(laravel::Error::msg(format!(
                "image fetch failed with HTTP status {}",
                response.status()
            )));
        }

        let content_type = response
            .header("content-type")
            .ok_or_else(|| laravel::Error::msg("image response is missing Content-Type header"))?;
        let mime = content_type.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
        if !ALLOWED_IMAGE_MIMES.contains(&mime.as_str()) {
            return Err(laravel::Error::msg(format!("disallowed image Content-Type `{mime}`")));
        }

        if let Some(raw_len) = response.header("content-length")
            && let Ok(len) = raw_len.trim().parse::<usize>()
            && len > MAX_IMAGE_BYTES
        {
            return Err(laravel::Error::msg(format!(
                "image exceeds maximum allowed size of {MAX_IMAGE_BYTES} bytes"
            )));
        }

        let mut chunks = response.chunks();
        let mut bytes = Vec::new();
        while let Some(chunk) = chunks.try_next().await? {
            if bytes.len().saturating_add(chunk.len()) > MAX_IMAGE_BYTES {
                return Err(laravel::Error::msg(format!(
                    "image exceeds maximum allowed size of {MAX_IMAGE_BYTES} bytes"
                )));
            }
            bytes.extend_from_slice(&chunk);
        }

        if bytes.is_empty() {
            return Err(laravel::Error::msg("image response body is empty"));
        }

        return Ok(bytes);
    }

    Err(laravel::Error::msg("too many redirects while fetching image"))
}

async fn find_product_image_by_hash(product_id: u64, content_hash: &str) -> laravel::Result<Option<ProductImage>> {
    ProductImage::query()
        .filter(ProductImage::product_id.eq(product_id) & ProductImage::content_hash.eq(content_hash))
        .first()
        .await
}

fn downscale_if_oversized(image: DynamicImage) -> DynamicImage {
    let width = image.width();
    if width <= MAX_IMAGE_WIDTH {
        return image;
    }

    let height = image.height();
    let target_height =
        ((u64::from(height) * u64::from(MAX_IMAGE_WIDTH) + u64::from(width) / 2) / u64::from(width)).max(1) as u32;

    image.resize_exact(MAX_IMAGE_WIDTH, target_height, FilterType::Lanczos3)
}

fn encode_webp_or_jpeg(image: &DynamicImage) -> laravel::Result<(Vec<u8>, &'static str, &'static str)> {
    let webp_result = if image.color().has_alpha() {
        let rgba = image.to_rgba8();
        webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height()).encode_simple(false, WEBP_QUALITY)
    } else {
        let rgb = image.to_rgb8();
        webp::Encoder::from_rgb(rgb.as_raw(), rgb.width(), rgb.height()).encode_simple(false, WEBP_QUALITY)
    };

    if let Ok(encoded) = webp_result {
        return Ok((encoded.to_vec(), "webp", "image/webp"));
    }

    let rgb = image.to_rgb8();
    let mut jpeg_bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg_bytes, JPEG_FALLBACK_QUALITY)
        .write_image(rgb.as_raw(), rgb.width(), rgb.height(), ExtendedColorType::Rgb8)
        .map_err(|err| laravel::Error::msg(format!("failed to encode fallback JPEG: {err}")))?;

    Ok((jpeg_bytes, "jpg", "image/jpeg"))
}

fn validate_path_segment<'a>(segment: &'a str, label: &str) -> laravel::Result<&'a str> {
    let trimmed = segment.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
    {
        return Err(laravel::Error::msg(format!("invalid {label} `{segment}`")));
    }

    Ok(trimmed)
}

fn is_blocked_hostname(host: &str) -> bool {
    host.is_empty()
        || host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
}

fn reject_if_blocked_ip(ip: IpAddr) -> laravel::Result<()> {
    if is_blocked_ip(ip) {
        return Err(laravel::Error::msg(format!("IP address `{ip}` is not allowed")));
    }

    Ok(())
}

fn is_blocked_ip(ip: IpAddr) -> bool {
    // Unmap IPv4-mapped IPv6 literals (e.g. ::ffff:127.0.0.1) so IPv4 rules always apply.
    let ip = match ip {
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => IpAddr::V4(v4),
            None => IpAddr::V6(v6),
        },
        v4 => v4,
    };

    let this_network: Ipv4Net = "0.0.0.0/8".parse().expect("valid this-network CIDR");
    let cgnat: Ipv4Net = "100.64.0.0/10".parse().expect("valid CGNAT CIDR");
    let benchmark: Ipv4Net = "198.18.0.0/15".parse().expect("valid benchmark CIDR");
    let reserved_v4: Ipv4Net = "240.0.0.0/4".parse().expect("valid reserved IPv4 CIDR");
    let v6_ula: Ipv6Net = "fc00::/7".parse().expect("valid ULA CIDR");
    let v6_link_local: Ipv6Net = "fe80::/10".parse().expect("valid IPv6 link-local CIDR");
    let v6_nat64: Ipv6Net = "64:ff9b::/96".parse().expect("valid NAT64 CIDR");
    let v6_6to4: Ipv6Net = "2002::/16".parse().expect("valid 6to4 CIDR");
    let v6_teredo: Ipv6Net = "2001::/32".parse().expect("valid Teredo CIDR");

    match ip {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_multicast()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_documentation()
                || this_network.contains(&v4)
                || cgnat.contains(&v4)
                || benchmark.contains(&v4)
                || reserved_v4.contains(&v4)
        }
        IpAddr::V6(v6) => {
            v6.is_loopback()
                || v6.is_multicast()
                || v6.is_unspecified()
                || v6_ula.contains(&v6)
                || v6_link_local.contains(&v6)
                || v6_nat64.contains(&v6)
                || v6_6to4.contains(&v6)
                || v6_teredo.contains(&v6)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn resolver_rejects_private_dns_results_and_allows_public_ips() {
        let blocked = validate_url_with_resolver("https://rebind.test/img.png", |_, _| async {
            Ok(vec!["127.0.0.1".parse().unwrap()])
        })
        .await;
        assert!(blocked.is_err());

        let mixed = validate_url_with_resolver("https://dual.test/img.png", |_, _| async {
            Ok(vec!["93.184.216.34".parse().unwrap(), "10.0.0.1".parse().unwrap()])
        })
        .await;
        assert!(mixed.is_err());

        let metadata = validate_url_with_resolver("https://meta.test/img.png", |_, _| async {
            Ok(vec!["169.254.169.254".parse().unwrap()])
        })
        .await;
        assert!(metadata.is_err());

        let cgnat = validate_url_with_resolver("https://cgnat.test/img.png", |_, _| async {
            Ok(vec!["100.64.10.2".parse().unwrap()])
        })
        .await;
        assert!(cgnat.is_err());

        let empty = validate_url_with_resolver("https://empty.test/img.png", |_, _| async { Ok(vec![]) }).await;
        assert!(empty.is_err());

        let allowed = validate_url_with_resolver("https://public.test/img.png", |_, _| async {
            Ok(vec!["93.184.216.34".parse().unwrap()])
        })
        .await;
        assert!(allowed.is_ok());
    }
}
