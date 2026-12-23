use std::collections::HashMap;

use base64::Engine;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::actions::blog::{
    UpsertBlogCategoryInput, UpsertBlogPostInput, UpsertBlogTagInput, upsert_category, upsert_post, upsert_tag,
};
use crate::actions::comparisons::{ComparisonItemInput, resolve_and_upsert_featured};
use crate::actions::exchange_rates::sync_with_run;
use crate::actions::ingestion::run_connector;
use crate::actions::media::{
    ALLOWED_IMAGE_MIMES, HttpClient, MAX_IMAGE_BYTES, delete_image, fetch_and_compress_image, reorder_images,
    set_primary_image, store_compressed_product_image, store_product_image_bytes,
};
use crate::actions::products::{UpsertProductInput, upsert_product};
use crate::actions::reviews::{ReviewInput, delete_review, upsert_review};
use crate::actions::scoring::recompute_category_scores;
use crate::actions::variants::{VariantInput, upsert_variant};
use crate::config::picapare::Picapare;
use crate::jobs::{RunSourceConnectorJob, SyncExchangeRatesJob};
use crate::models::{Category, LocalizedText, Product, ProductVariant, SpecDefinition, SpecGroup, SyncRun, User};
use crate::services::ingestion::build_connector;

pub enum ToolDispatchResult {
    Ok(Value),
    ToolError(String),
    UnknownTool,
}

fn localized_text_schema(description: &str) -> Value {
    json!({
        "type": "object",
        "description": description,
        "properties": {
            "id": { "type": "string", "description": "Indonesian text." },
            "en": { "type": "string", "description": "English text." },
            "ja": { "type": "string", "description": "Japanese text." },
            "ar": { "type": "string", "description": "Arabic text (RTL)." }
        },
        "additionalProperties": false
    })
}

pub fn tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "list_categories",
            "description": "Return the full category tree with parent_id, is_comparable, slug, and localized name.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        }),
        json!({
            "name": "get_category_spec_schema",
            "description": "Return spec_groups, spec_definitions (key, data_type, unit, polarity, enum_rank_map), and scoring_presets for a category.",
            "inputSchema": {
                "type": "object",
                "required": ["category_slug"],
                "properties": {
                    "category_slug": { "type": "string", "description": "Category slug, e.g. \"smartphones\" or \"gpus\"." }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "upsert_product",
            "description": "Create or update a product with strict spec validation, auto-upsert brand, optional benchmarks, locked_fields protection, publish image invariant, and score recomputation.",
            "inputSchema": {
                "type": "object",
                "required": ["category_slug", "brand_slug", "canonical_key", "model_code", "name"],
                "properties": {
                    "category_slug": { "type": "string", "description": "Leaf category slug, e.g. \"smartphones\" or \"gpus\"." },
                    "brand_slug": { "type": "string", "description": "Normalized brand slug (auto-upserted if missing), e.g. \"nvidia\"." },
                    "brand_name": { "type": "string", "description": "Human-readable brand name used when creating a new brand." },
                    "slug": { "type": "string", "description": "Optional explicit URL slug; defaults to slugified product name." },
                    "canonical_key": { "type": "string", "description": "Canonical dedup key: \"{brand_slug}:{normalized_model_code}\"." },
                    "gtin": { "type": "string", "description": "Optional global trade item number (EAN/UPC/GTIN) for deduplication." },
                    "model_code": { "type": "string", "description": "Manufacturer model identifier, e.g. \"RTX-5090\"." },
                    "name": { "type": "string", "description": "Display product name." },
                    "summary": localized_text_schema("Localized short summary."),
                    "release_date": { "type": "string", "description": "ISO date YYYY-MM-DD." },
                    "status": { "type": "string", "enum": ["draft", "published", "archived"], "description": "Publication status (publishing requires >= 1 image)." },
                    "base_specs": { "type": "object", "description": "Map of spec_key -> typed value matching get_category_spec_schema." },
                    "spec_provenance": { "type": "object", "description": "Map of spec_key -> \"official\" | \"lab_tested\" | \"benchmark\" | \"estimated\"." },
                    "benchmarks": {
                        "type": "array",
                        "description": "Optional benchmark entries to upsert for the product or a specific variant.",
                        "items": {
                            "type": "object",
                            "required": ["suite", "metric", "score", "source"],
                            "properties": {
                                "variant_slug": { "type": "string", "description": "Optional variant slug if benchmark is variant-specific." },
                                "suite": { "type": "string", "description": "Benchmark suite name, e.g. \"geekbench6\" or \"3dmark\"." },
                                "metric": { "type": "string", "description": "Metric identifier within the suite, e.g. \"single_core\"." },
                                "score": { "type": "number", "description": "Finite numeric benchmark score." },
                                "unit": { "type": "string", "description": "Optional measurement unit, e.g. \"pts\" or \"fps\"." },
                                "source": { "type": "string", "description": "Benchmark source label, e.g. \"official\" or \"lab\"." },
                                "tested_at": { "type": "string", "description": "Optional RFC 3339 timestamp of the benchmark run." }
                            },
                            "additionalProperties": false
                        }
                    }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "upsert_product_variant",
            "description": "Add or update a product variant (spec_overrides, is_default, base_price_usd_cents, regional_prices) and recompute scores.",
            "inputSchema": {
                "type": "object",
                "required": ["slug", "label"],
                "properties": {
                    "product_id": { "type": "integer", "description": "Target product ID (provide product_id or product_slug)." },
                    "product_slug": { "type": "string", "description": "Target product slug (provide product_id or product_slug)." },
                    "slug": { "type": "string", "description": "Variant slug unique within the product, e.g. \"12gb-256gb\"." },
                    "label": { "type": "string", "description": "Human-readable variant label." },
                    "sku": { "type": "string", "description": "Optional manufacturer or retail SKU." },
                    "gtin": { "type": "string", "description": "Optional variant-level GTIN." },
                    "is_default": { "type": "boolean", "description": "Whether this variant is the product default." },
                    "base_price_usd_cents": { "type": "integer", "minimum": 0, "description": "Canonical base price in USD cents." },
                    "spec_overrides": { "type": "object", "description": "Spec key overrides merged onto product base_specs." },
                    "sort_order": { "type": "integer", "description": "Display order ascending." },
                    "regional_prices": {
                        "type": "array",
                        "description": "Optional regional price overrides by currency.",
                        "items": {
                            "type": "object",
                            "required": ["currency", "amount_minor"],
                            "properties": {
                                "currency": { "type": "string", "enum": ["IDR", "EUR", "USD", "JPY", "SAR", "AED"], "description": "Supported currency code." },
                                "amount_minor": { "type": "integer", "minimum": 0, "description": "Price in minor units (whole IDR/JPY; cents/halala/fils otherwise)." },
                                "source": { "type": "string", "description": "Price source label, e.g. \"mcp\" or \"manual\"." }
                            },
                            "additionalProperties": false
                        }
                    }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "manage_product_images",
            "description": "Manage product images (add, reorder, set_primary, delete). Supports https:// source_url (SSRF-guarded) or data_base64 + mime_type; compresses to WebP max 1600px; blocks deleting last image of published product.",
            "inputSchema": {
                "type": "object",
                "required": ["action"],
                "properties": {
                    "action": { "type": "string", "enum": ["add", "reorder", "set_primary", "delete"], "description": "Image operation to perform." },
                    "product_id": { "type": "integer", "description": "Target product ID (required for add/reorder if product_slug omitted)." },
                    "product_slug": { "type": "string", "description": "Target product slug (required for add/reorder if product_id omitted)." },
                    "variant_slug": { "type": "string", "description": "Optional variant slug to attach the added image to." },
                    "image_id": { "type": "integer", "description": "Image ID (required for set_primary and delete)." },
                    "image_ids": { "type": "array", "items": { "type": "integer" }, "description": "Ordered list of product image IDs (required for reorder)." },
                    "source_url": { "type": "string", "description": "Public https:// image URL to mirror and compress." },
                    "data_base64": { "type": "string", "description": "Base64-encoded image bytes (max 5MB)." },
                    "mime_type": { "type": "string", "enum": ALLOWED_IMAGE_MIMES, "description": "MIME type matching data_base64 payload." },
                    "alt_text": localized_text_schema("Localized image alt text."),
                    "is_primary": { "type": "boolean", "description": "Set added image as primary in its product/variant scope." },
                    "sort_order": { "type": "integer", "description": "Display order ascending for the added image." }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "manage_product_reviews",
            "description": "Upsert or delete external product review links (YouTube, TikTok, Instagram, article) with canonical URL normalization and deduplication.",
            "inputSchema": {
                "type": "object",
                "required": ["action"],
                "properties": {
                    "action": { "type": "string", "enum": ["upsert", "delete"], "description": "Review operation to perform." },
                    "review_id": { "type": "integer", "description": "Review ID to delete (required for delete)." },
                    "product_id": { "type": "integer", "description": "Target product ID (required for upsert if product_slug omitted)." },
                    "product_slug": { "type": "string", "description": "Target product slug (required for upsert if product_id omitted)." },
                    "url": { "type": "string", "description": "External review URL (required for upsert)." },
                    "title": { "type": "string", "description": "Review title (required for upsert)." },
                    "creator_name": { "type": "string", "description": "Optional reviewer or channel name." },
                    "thumbnail_url": { "type": "string", "description": "Optional thumbnail URL override." },
                    "locale": { "type": "string", "description": "Optional review language code (id, en, ja, ar)." },
                    "verdict_summary": localized_text_schema("Localized verdict summary."),
                    "sort_order": { "type": "integer", "description": "Display order ascending." }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "upsert_blog_post",
            "description": "Create or update a localized Markdown blog post with category, tags, optional nullable cover_image_url, and linked products/comparison.",
            "inputSchema": {
                "type": "object",
                "required": ["slug", "blog_category_slug", "title", "body_markdown"],
                "properties": {
                    "slug": { "type": "string", "description": "Unique URL slug for the blog post." },
                    "blog_category_slug": { "type": "string", "description": "Existing blog_categories slug." },
                    "title": localized_text_schema("Localized post title."),
                    "excerpt": localized_text_schema("Localized post excerpt."),
                    "body_markdown": localized_text_schema("Localized Markdown body."),
                    "cover_image_url": { "type": ["string", "null"], "description": "Optional cover image path/URL, or null." },
                    "status": { "type": "string", "enum": ["draft", "published", "archived"], "description": "Post publication status." },
                    "published_at": { "type": ["string", "null"], "description": "Optional RFC 3339 publication timestamp." },
                    "reading_time_min": { "type": "integer", "minimum": 1, "description": "Optional reading time override in minutes." },
                    "related_category_slug": { "type": ["string", "null"], "description": "Optional linked catalog category slug." },
                    "related_product_ids": { "type": "array", "items": { "type": "integer" }, "description": "Linked product IDs rendered as cards below the article." },
                    "related_comparison_slug": { "type": ["string", "null"], "description": "Optional linked comparison short_slug." },
                    "tag_slugs": { "type": "array", "items": { "type": "string" }, "description": "Existing blog_tags slugs (empty array clears all tags; omit to keep existing tags)." }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "manage_blog_taxonomy",
            "description": "Create or update blog_categories or blog_tags.",
            "inputSchema": {
                "type": "object",
                "required": ["taxonomy", "slug", "name"],
                "properties": {
                    "taxonomy": { "type": "string", "enum": ["category", "tag"], "description": "Target blog taxonomy table." },
                    "slug": { "type": "string", "description": "Unique slug for the category or tag." },
                    "name": localized_text_schema("Localized taxonomy name."),
                    "description": localized_text_schema("Localized category description (category only)."),
                    "sort_order": { "type": "integer", "description": "Display order ascending (category only)." }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "upsert_featured_comparison",
            "description": "Create or update a featured comparison (2 to 10 products from one comparable leaf category), deduplicated by canonical items_hash.",
            "inputSchema": {
                "type": "object",
                "required": ["category_slug", "items"],
                "properties": {
                    "category_slug": { "type": "string", "description": "Comparable leaf category slug shared by all items." },
                    "short_slug": { "type": "string", "description": "Optional explicit short slug; errors if owned by another comparison." },
                    "title": localized_text_schema("Localized comparison title."),
                    "is_featured": { "type": "boolean", "description": "Whether the comparison is featured on landing/category pages." },
                    "items": {
                        "type": "array",
                        "minItems": 2,
                        "maxItems": 10,
                        "description": "2 to 10 distinct products from category_slug with optional variants.",
                        "items": {
                            "type": "object",
                            "properties": {
                                "product_id": { "type": "integer", "description": "Product ID (provide product_id or product_slug)." },
                                "product_slug": { "type": "string", "description": "Product slug (provide product_id or product_slug)." },
                                "variant_id": { "type": "integer", "description": "Optional variant ID belonging to the product." },
                                "variant_slug": { "type": "string", "description": "Optional variant slug belonging to the product." }
                            },
                            "additionalProperties": false
                        }
                    }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "trigger_sync",
            "description": "Trigger exchange_rates, eprel (enrich-only), or structured_feed sync in sync or queue mode and return sync_run_id when run synchronously.",
            "inputSchema": {
                "type": "object",
                "required": ["connector"],
                "properties": {
                    "connector": { "type": "string", "enum": ["exchange_rates", "eprel", "structured_feed"], "description": "Connector to execute." },
                    "mode": { "type": "string", "enum": ["sync", "queue"], "description": "Execution mode; defaults to \"sync\"." }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "list_sync_runs",
            "description": "List recent sync_runs with status and item counts.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "connector": { "type": "string", "enum": ["exchange_rates", "eprel", "structured_feed"], "description": "Optional connector filter." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100, "description": "Maximum rows to return (default 20)." }
                },
                "additionalProperties": false
            }
        }),
    ]
}

pub async fn call_tool(name: &str, args: Value, actor: &User, token_name: &str) -> ToolDispatchResult {
    let result = match name {
        "list_categories" => handle_list_categories().await,
        "get_category_spec_schema" => handle_get_category_spec_schema(args).await,
        "upsert_product" => handle_upsert_product(args).await,
        "upsert_product_variant" => handle_upsert_product_variant(args).await,
        "manage_product_images" => handle_manage_product_images(args).await,
        "manage_product_reviews" => handle_manage_product_reviews(args).await,
        "upsert_blog_post" => handle_upsert_blog_post(actor.id, args).await,
        "manage_blog_taxonomy" => handle_manage_blog_taxonomy(args).await,
        "upsert_featured_comparison" => handle_upsert_featured_comparison(args).await,
        "trigger_sync" => handle_trigger_sync(args).await,
        "list_sync_runs" => handle_list_sync_runs(args).await,
        _ => {
            tracing::warn!(
                tool_name = %name,
                actor_user_id = actor.id,
                token_name = %token_name,
                status = "unknown_tool",
                "mcp tool call"
            );
            return ToolDispatchResult::UnknownTool;
        }
    };

    match result {
        Ok(value) => {
            tracing::info!(
                tool_name = %name,
                actor_user_id = actor.id,
                token_name = %token_name,
                status = "ok",
                "mcp tool call"
            );
            ToolDispatchResult::Ok(value)
        }
        Err(err) => {
            let message = err.to_string();
            tracing::warn!(
                tool_name = %name,
                actor_user_id = actor.id,
                token_name = %token_name,
                status = "error",
                error = %message,
                "mcp tool call"
            );
            ToolDispatchResult::ToolError(message)
        }
    }
}

async fn handle_list_categories() -> laravel::Result<Value> {
    let categories = Category::query()
        .order_by(Category::sort_order)
        .order_by(Category::id)
        .get()
        .await?;

    let mut children_by_parent: HashMap<Option<u64>, Vec<&Category>> = HashMap::new();
    for category in &categories {
        children_by_parent.entry(category.parent_id).or_default().push(category);
    }

    fn build_node(cat: &Category, by_parent: &HashMap<Option<u64>, Vec<&Category>>) -> Value {
        let children: Vec<Value> = by_parent
            .get(&Some(cat.id))
            .map(|list| list.iter().map(|child| build_node(child, by_parent)).collect())
            .unwrap_or_default();

        json!({
            "id": cat.id,
            "parent_id": cat.parent_id,
            "slug": cat.slug,
            "name": cat.name,
            "tagline": cat.tagline,
            "is_comparable": cat.is_comparable,
            "sort_order": cat.sort_order,
            "children": children,
        })
    }

    let roots: Vec<Value> = children_by_parent
        .get(&None)
        .map(|list| list.iter().map(|cat| build_node(cat, &children_by_parent)).collect())
        .unwrap_or_default();

    Ok(json!({ "categories": roots }))
}

#[derive(Deserialize)]
struct CategorySchemaArgs {
    category_slug: String,
}

async fn handle_get_category_spec_schema(args: Value) -> laravel::Result<Value> {
    let input: CategorySchemaArgs = parse_args(args)?;
    let slug = input.category_slug.trim();
    let category = Category::query()
        .filter(Category::slug.eq(slug))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("unknown category `{slug}`")))?;

    let groups = SpecGroup::query()
        .filter(SpecGroup::category_id.eq(category.id))
        .order_by(SpecGroup::sort_order)
        .order_by(SpecGroup::id)
        .get()
        .await?;
    let group_slug_by_id: HashMap<u64, &str> = groups.iter().map(|g| (g.id, g.slug.as_str())).collect();

    let definitions = SpecDefinition::query()
        .filter(SpecDefinition::category_id.eq(category.id))
        .order_by(SpecDefinition::sort_order)
        .order_by(SpecDefinition::id)
        .get()
        .await?;

    let defs_json: Vec<Value> = definitions
        .iter()
        .map(|def| {
            json!({
                "key": def.key,
                "spec_group_id": def.spec_group_id,
                "spec_group_slug": group_slug_by_id.get(&def.spec_group_id).copied().unwrap_or(""),
                "label": def.label,
                "tooltip": def.tooltip,
                "data_type": def.data_type,
                "unit": def.unit,
                "polarity": def.polarity,
                "enum_rank_map": def.enum_rank_map,
                "scoring_weight": def.scoring_weight,
                "norm_config": def.norm_config,
                "is_key_spec": def.is_key_spec,
                "is_chartable": def.is_chartable,
                "is_filterable": def.is_filterable,
                "sort_order": def.sort_order,
            })
        })
        .collect();

    Ok(json!({
        "category": {
            "id": category.id,
            "slug": category.slug,
            "name": category.name,
            "is_comparable": category.is_comparable,
            "scoring_presets": category.scoring_presets,
        },
        "spec_groups": groups,
        "spec_definitions": defs_json,
    }))
}

async fn handle_upsert_product(args: Value) -> laravel::Result<Value> {
    let mut input: UpsertProductInput = parse_args(args)?;
    input.lock_edited_fields = true;

    let product = upsert_product(input).await?;
    recompute_category_scores(product.category_id).await?;
    let refreshed = Product::find_or_fail(product.id).await?;

    Ok(json!({ "product": refreshed }))
}

#[derive(Deserialize)]
struct UpsertVariantArgs {
    #[serde(default)]
    product_id: Option<u64>,
    #[serde(default)]
    product_slug: Option<String>,
    #[serde(flatten)]
    variant: VariantInput,
}

async fn handle_upsert_product_variant(args: Value) -> laravel::Result<Value> {
    let input: UpsertVariantArgs = parse_args(args)?;
    let product = resolve_product(input.product_id, input.product_slug.as_deref()).await?;
    let variant = upsert_variant(&product, input.variant).await?;
    recompute_category_scores(product.category_id).await?;
    let refreshed = ProductVariant::find_or_fail(variant.id).await?;

    Ok(json!({ "variant": refreshed }))
}

#[derive(Deserialize)]
struct ManageImagesArgs {
    action: String,
    #[serde(default)]
    product_id: Option<u64>,
    #[serde(default)]
    product_slug: Option<String>,
    #[serde(default)]
    variant_slug: Option<String>,
    #[serde(default)]
    image_id: Option<u64>,
    #[serde(default)]
    image_ids: Vec<u64>,
    #[serde(default)]
    source_url: Option<String>,
    #[serde(default)]
    data_base64: Option<String>,
    #[serde(default)]
    mime_type: Option<String>,
    #[serde(default)]
    alt_text: LocalizedText,
    #[serde(default)]
    is_primary: bool,
    #[serde(default)]
    sort_order: i32,
}

async fn handle_manage_product_images(args: Value) -> laravel::Result<Value> {
    let input: ManageImagesArgs = parse_args(args)?;
    let disk = laravel::config().section::<Picapare>().media_disk.clone();

    match input.action.trim() {
        "add" => {
            let product = resolve_product(input.product_id, input.product_slug.as_deref()).await?;
            let variant_id = resolve_variant_id(product.id, input.variant_slug.as_deref()).await?;

            let source_url = input.source_url.as_deref().map(str::trim).filter(|s| !s.is_empty());
            let data_b64 = input.data_base64.as_deref().map(str::trim).filter(|s| !s.is_empty());

            let image = match (source_url, data_b64) {
                (Some(url), None) => {
                    // Fetch and compress outside any DB transaction to avoid holding SQLite write locks.
                    let client = HttpClient::new();
                    let compressed = fetch_and_compress_image(url, &client).await?;
                    store_compressed_product_image(
                        &product,
                        variant_id,
                        &compressed,
                        Some(url),
                        input.alt_text,
                        input.is_primary,
                        input.sort_order,
                        &disk,
                    )
                    .await?
                }
                (None, Some(b64)) => {
                    let mime = input
                        .mime_type
                        .as_deref()
                        .map(|m| m.split(';').next().unwrap_or("").trim().to_ascii_lowercase())
                        .ok_or_else(|| laravel::Error::msg("mime_type is required when using data_base64"))?;
                    if !ALLOWED_IMAGE_MIMES.contains(&mime.as_str()) {
                        return Err(laravel::Error::msg(format!("unsupported image mime_type `{mime}`")));
                    }
                    let max_b64_len = (MAX_IMAGE_BYTES / 3 + 2) * 4;
                    if b64.len() > max_b64_len {
                        return Err(laravel::Error::msg(format!(
                            "image exceeds maximum allowed size of {MAX_IMAGE_BYTES} bytes"
                        )));
                    }
                    let raw = base64::engine::general_purpose::STANDARD
                        .decode(b64)
                        .map_err(|err| laravel::Error::msg(format!("invalid base64 image payload: {err}")))?;
                    if raw.len() > MAX_IMAGE_BYTES {
                        return Err(laravel::Error::msg(format!(
                            "image exceeds maximum allowed size of {MAX_IMAGE_BYTES} bytes"
                        )));
                    }
                    store_product_image_bytes(
                        &product,
                        variant_id,
                        &raw,
                        None,
                        input.alt_text,
                        input.is_primary,
                        input.sort_order,
                        &disk,
                    )
                    .await?
                }
                (Some(_), Some(_)) => {
                    return Err(laravel::Error::msg(
                        "provide either source_url or data_base64, not both",
                    ));
                }
                (None, None) => {
                    return Err(laravel::Error::msg("add action requires source_url or data_base64"));
                }
            };

            Ok(json!({ "image": image }))
        }
        "reorder" => {
            let product = resolve_product(input.product_id, input.product_slug.as_deref()).await?;
            let reordered = reorder_images(&product, &input.image_ids).await?;
            Ok(json!({ "images": reordered }))
        }
        "set_primary" => {
            let image_id = input
                .image_id
                .ok_or_else(|| laravel::Error::msg("set_primary action requires image_id"))?;
            let updated = set_primary_image(image_id).await?;
            Ok(json!({ "image": updated }))
        }
        "delete" => {
            let image_id = input
                .image_id
                .ok_or_else(|| laravel::Error::msg("delete action requires image_id"))?;
            delete_image(image_id).await?;
            Ok(json!({ "deleted_image_id": image_id }))
        }
        other => Err(laravel::Error::msg(format!("unsupported image action `{other}`"))),
    }
}

#[derive(Deserialize)]
struct ManageReviewsArgs {
    action: String,
    #[serde(default)]
    review_id: Option<u64>,
    #[serde(default)]
    product_id: Option<u64>,
    #[serde(default)]
    product_slug: Option<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    creator_name: Option<String>,
    #[serde(default)]
    thumbnail_url: Option<String>,
    #[serde(default)]
    locale: Option<String>,
    #[serde(default)]
    verdict_summary: LocalizedText,
    #[serde(default)]
    sort_order: i32,
}

async fn handle_manage_product_reviews(args: Value) -> laravel::Result<Value> {
    let input: ManageReviewsArgs = parse_args(args)?;

    match input.action.trim() {
        "upsert" => {
            let product = resolve_product(input.product_id, input.product_slug.as_deref()).await?;
            let url = input
                .url
                .ok_or_else(|| laravel::Error::msg("upsert review requires url"))?;
            let title = input
                .title
                .ok_or_else(|| laravel::Error::msg("upsert review requires title"))?;
            let review = upsert_review(
                product.id,
                ReviewInput {
                    url,
                    title,
                    creator_name: input.creator_name,
                    thumbnail_url: input.thumbnail_url,
                    locale: input.locale,
                    verdict_summary: input.verdict_summary,
                    sort_order: input.sort_order,
                },
            )
            .await?;

            Ok(json!({ "review": review }))
        }
        "delete" => {
            let review_id = input
                .review_id
                .ok_or_else(|| laravel::Error::msg("delete review requires review_id"))?;
            delete_review(review_id).await?;
            Ok(json!({ "deleted_review_id": review_id }))
        }
        other => Err(laravel::Error::msg(format!("unsupported review action `{other}`"))),
    }
}

async fn handle_upsert_blog_post(author_id: u64, args: Value) -> laravel::Result<Value> {
    let input: UpsertBlogPostInput = parse_args(args)?;
    let post = upsert_post(author_id, input).await?;
    Ok(json!({ "post": post }))
}

#[derive(Deserialize)]
struct ManageTaxonomyArgs {
    taxonomy: String,
    slug: String,
    name: LocalizedText,
    #[serde(default)]
    description: LocalizedText,
    #[serde(default)]
    sort_order: i32,
}

async fn handle_manage_blog_taxonomy(args: Value) -> laravel::Result<Value> {
    let input: ManageTaxonomyArgs = parse_args(args)?;
    match input.taxonomy.trim() {
        "category" => {
            let category = upsert_category(UpsertBlogCategoryInput {
                slug: input.slug,
                name: input.name,
                description: input.description,
                sort_order: input.sort_order,
            })
            .await?;
            Ok(json!({ "category": category }))
        }
        "tag" => {
            let tag = upsert_tag(UpsertBlogTagInput {
                slug: input.slug,
                name: input.name,
            })
            .await?;
            Ok(json!({ "tag": tag }))
        }
        other => Err(laravel::Error::msg(format!(
            "unsupported blog taxonomy `{other}`, expected `category` or `tag`"
        ))),
    }
}

fn default_true() -> bool {
    true
}

#[derive(Deserialize)]
struct UpsertFeaturedArgs {
    category_slug: String,
    #[serde(default)]
    short_slug: Option<String>,
    #[serde(default)]
    title: Option<LocalizedText>,
    items: Vec<ComparisonItemInput>,
    #[serde(default = "default_true")]
    is_featured: bool,
}

async fn handle_upsert_featured_comparison(args: Value) -> laravel::Result<Value> {
    let input: UpsertFeaturedArgs = parse_args(args)?;
    let comparison = resolve_and_upsert_featured(
        &input.category_slug,
        input.short_slug,
        input.title,
        &input.items,
        input.is_featured,
    )
    .await?;

    Ok(json!({ "comparison": comparison }))
}

#[derive(Deserialize)]
struct TriggerSyncArgs {
    connector: String,
    #[serde(default = "default_sync_mode")]
    mode: String,
}

fn default_sync_mode() -> String {
    "sync".to_owned()
}

async fn handle_trigger_sync(args: Value) -> laravel::Result<Value> {
    let input: TriggerSyncArgs = parse_args(args)?;
    let connector = input.connector.trim();
    let mode = input.mode.trim();

    if !matches!(connector, "exchange_rates" | "eprel" | "structured_feed") {
        return Err(laravel::Error::msg(format!("unknown sync connector `{connector}`")));
    }

    match mode {
        "queue" => {
            if connector == "exchange_rates" {
                SyncExchangeRatesJob.dispatch().await?;
            } else {
                (RunSourceConnectorJob {
                    connector: connector.to_owned(),
                })
                .dispatch()
                .await?;
            }
            Ok(json!({
                "connector": connector,
                "mode": "queue",
                "queued": true,
                "sync_run_id": Value::Null,
            }))
        }
        "sync" => {
            let client = HttpClient::new();
            let app_config = laravel::config();
            let config = app_config.section::<Picapare>();

            let run = if connector == "exchange_rates" {
                sync_with_run(&client, config).await?
            } else {
                let source = build_connector(connector)?;
                run_connector(source.as_ref(), &client, &config.media_disk).await?
            };

            Ok(json!({
                "sync_run_id": run.id,
                "connector": run.connector,
                "mode": "sync",
                "status": run.status,
                "items_processed": run.items_processed,
                "items_created": run.items_created,
                "items_updated": run.items_updated,
                "items_skipped": run.items_skipped,
                "error_summary": run.error_summary,
            }))
        }
        other => Err(laravel::Error::msg(format!(
            "unsupported sync mode `{other}`, expected `sync` or `queue`"
        ))),
    }
}

#[derive(Deserialize)]
struct ListSyncRunsArgs {
    #[serde(default)]
    connector: Option<String>,
    #[serde(default = "default_list_limit")]
    limit: u64,
}

fn default_list_limit() -> u64 {
    20
}

async fn handle_list_sync_runs(args: Value) -> laravel::Result<Value> {
    let input: ListSyncRunsArgs = parse_args(args)?;
    let limit = input.limit.clamp(1, 100);

    let mut query = SyncRun::query();
    if let Some(connector) = input.connector.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(SyncRun::connector.eq(connector));
    }

    let runs = query.order_by(SyncRun::id.desc()).limit(limit).get().await?;
    Ok(json!({ "sync_runs": runs }))
}

async fn resolve_product(product_id: Option<u64>, product_slug: Option<&str>) -> laravel::Result<Product> {
    if let Some(id) = product_id {
        Product::find(id)
            .await?
            .ok_or_else(|| laravel::Error::msg(format!("unknown product id `{id}`")))
    } else if let Some(slug) = product_slug.map(str::trim).filter(|s| !s.is_empty()) {
        Product::query()
            .filter(Product::slug.eq(slug))
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg(format!("unknown product slug `{slug}`")))
    } else {
        Err(laravel::Error::msg("product_id or product_slug is required"))
    }
}

async fn resolve_variant_id(product_id: u64, variant_slug: Option<&str>) -> laravel::Result<Option<u64>> {
    let Some(slug) = variant_slug.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let variant = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(product_id) & ProductVariant::slug.eq(slug))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("unknown variant `{slug}` for product `{product_id}`")))?;
    Ok(Some(variant.id))
}

fn parse_args<T: for<'de> Deserialize<'de>>(args: Value) -> laravel::Result<T> {
    serde_json::from_value(args).map_err(|err| laravel::Error::msg(format!("invalid tool arguments: {err}")))
}
