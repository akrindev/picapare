use std::collections::{BTreeMap, BTreeSet, HashMap};

use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::actions::media::{CompressedImage, HttpClient, fetch_and_compress_image, store_compressed_product_image};
use crate::actions::products::{UpsertProductInput, read_locked_fields, upsert_benchmark, upsert_product};
use crate::actions::reviews::upsert_review;
use crate::actions::variants::upsert_variant;
use crate::config::picapare::Picapare;
use crate::jobs::RecalculateCategoryScoresJob;
use crate::models::{Brand, Category, LocalizedText, Product, ProductExternalRef, ProductVariant, SyncRun, SyncStatus};
use crate::services::ingestion::{
    CanonicalProductPayload, IngestionContext, SourceConnector, filter_eprel_specs, slugify_part,
};

enum RecordOutcome {
    Created { category_id: u64 },
    Updated { category_id: u64 },
    Skipped,
}

pub fn canonical_key(brand_slug: &str, model_code: &str) -> String {
    format!("{}:{}", slugify_part(brand_slug), slugify_part(model_code))
}

pub fn compute_source_hash(payload: &CanonicalProductPayload) -> laravel::Result<String> {
    let raw = serde_json::to_value(payload)
        .map_err(|err| laravel::Error::msg(format!("failed to serialize ingestion payload: {err}")))?;
    let sorted = sort_json_keys(raw);
    let bytes = serde_json::to_vec(&sorted)
        .map_err(|err| laravel::Error::msg(format!("failed to encode canonical payload: {err}")))?;
    Ok(hex::encode(Sha256::digest(&bytes)))
}

pub async fn run_connector(
    connector: &dyn SourceConnector,
    client: &HttpClient,
    disk: &str,
) -> laravel::Result<SyncRun> {
    let mut sync_run = create!(SyncRun {
        connector: connector.name(),
        status: SyncStatus::Running,
        started_at: laravel::now(),
    })
    .await?;

    let app_config = laravel::config();
    let ctx = IngestionContext {
        client: client.clone(),
        config: app_config.section::<Picapare>().clone(),
    };

    let payloads = match connector.fetch(&ctx).await {
        Ok(items) => items,
        Err(err) => {
            update!(sync_run {
                status: SyncStatus::Failed,
                finished_at: Some(laravel::now()),
                error_summary: Some(err.to_string()),
            })
            .await?;
            return Ok(sync_run);
        }
    };

    let mut items_processed: i32 = 0;
    let mut items_created: i32 = 0;
    let mut items_updated: i32 = 0;
    let mut items_skipped: i32 = 0;
    let mut dirty_categories = BTreeSet::new();
    let mut errors = Vec::new();

    for payload in &payloads {
        items_processed += 1;
        let source_label = if payload.source_name.trim().is_empty() {
            connector.name()
        } else {
            payload.source_name.trim()
        };
        let ext_label = payload.external_id.trim();

        let result = match prepare_record_images(connector, payload, client).await {
            Ok(PreparedRecord::Skipped) => Ok(RecordOutcome::Skipped),
            Ok(PreparedRecord::Ready { source_hash, images }) => {
                db::transaction(async |_| {
                    Box::pin(process_record(connector, payload, &source_hash, &images, disk)).await
                })
                .await
            }
            Err(err) => Err(err),
        };

        match result {
            Ok(RecordOutcome::Created { category_id }) => {
                items_created += 1;
                dirty_categories.insert(category_id);
            }
            Ok(RecordOutcome::Updated { category_id }) => {
                items_updated += 1;
                dirty_categories.insert(category_id);
            }
            Ok(RecordOutcome::Skipped) => {
                items_skipped += 1;
            }
            Err(err) => {
                errors.push(format!("{source_label}:{ext_label}: {err}"));
            }
        }
    }

    for category_id in dirty_categories {
        if let Err(err) = Box::pin(async { (RecalculateCategoryScoresJob { category_id }).dispatch().await }).await {
            errors.push(format!("score_recalc:{category_id}: {err}"));
        }
    }

    let status = if errors.is_empty() {
        SyncStatus::Succeeded
    } else if items_created == 0 && items_updated == 0 && items_skipped == 0 {
        SyncStatus::Failed
    } else {
        SyncStatus::Partial
    };

    let error_summary = if errors.is_empty() {
        None
    } else {
        Some(errors.join("\n"))
    };

    update!(sync_run {
        status,
        finished_at: Some(laravel::now()),
        items_processed,
        items_created,
        items_updated,
        items_skipped,
        error_summary,
    })
    .await?;

    Ok(sync_run)
}

enum PreparedRecord {
    Skipped,
    Ready {
        source_hash: String,
        images: Vec<CompressedImage>,
    },
}

async fn prepare_record_images(
    connector: &dyn SourceConnector,
    payload: &CanonicalProductPayload,
    client: &HttpClient,
) -> laravel::Result<PreparedRecord> {
    let source_name = if payload.source_name.trim().is_empty() {
        connector.name()
    } else {
        payload.source_name.trim()
    };
    let external_id = payload.external_id.trim();
    if external_id.is_empty() {
        return Err(laravel::Error::msg("external_id cannot be empty"));
    }

    let source_hash = compute_source_hash(payload)?;

    // Check Tier 1 external ref before downloading images so unchanged rows avoid network I/O.
    if let Some(ext_ref) = ProductExternalRef::query()
        .filter(ProductExternalRef::source_name.eq(source_name) & ProductExternalRef::external_id.eq(external_id))
        .first()
        .await?
        && ext_ref.source_hash == source_hash
    {
        return Ok(PreparedRecord::Skipped);
    }

    let mut images = Vec::with_capacity(if connector.is_enrich_only() {
        0
    } else {
        payload.images.len()
    });
    if !connector.is_enrich_only() {
        for img in &payload.images {
            let compressed = Box::pin(fetch_and_compress_image(&img.source_url, client)).await?;
            images.push(compressed);
        }
    }

    Ok(PreparedRecord::Ready { source_hash, images })
}

async fn process_record(
    connector: &dyn SourceConnector,
    payload: &CanonicalProductPayload,
    source_hash: &str,
    compressed_images: &[CompressedImage],
    disk: &str,
) -> laravel::Result<RecordOutcome> {
    let source_name = if payload.source_name.trim().is_empty() {
        connector.name()
    } else {
        payload.source_name.trim()
    };
    let external_id = payload.external_id.trim();
    if external_id.is_empty() {
        return Err(laravel::Error::msg("external_id cannot be empty"));
    }

    let incoming_gtin = payload
        .gtin
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let canon_key = canonical_key(&payload.brand_slug, &payload.model_code);

    // 3-tier deduplication lookup: external_ref -> gtin -> canonical_key.
    let existing_ref = ProductExternalRef::query()
        .filter(ProductExternalRef::source_name.eq(source_name) & ProductExternalRef::external_id.eq(external_id))
        .first()
        .await?;

    let existing_product = if let Some(ref ext_ref) = existing_ref {
        if ext_ref.source_hash == source_hash {
            return Ok(RecordOutcome::Skipped);
        }
        Some(Product::find_or_fail(ext_ref.product_id).await?)
    } else if let Some(gtin_val) = incoming_gtin.as_deref()
        && let Some(product) = Product::query().filter(Product::gtin.eq(gtin_val)).first().await?
    {
        Some(product)
    } else if !payload.brand_slug.trim().is_empty() && !payload.model_code.trim().is_empty() {
        Product::query()
            .filter(Product::canonical_key.eq(&canon_key))
            .first()
            .await?
    } else {
        None
    };

    if connector.is_enrich_only() {
        let Some(product) = existing_product else {
            return Ok(RecordOutcome::Skipped);
        };
        return Box::pin(enrich_existing_product(
            product,
            existing_ref,
            source_name,
            external_id,
            source_hash,
            &payload.specs,
        ))
        .await;
    }

    let was_existing = existing_product.is_some();
    let (resolved_canonical_key, resolved_slug, resolved_gtin) = match &existing_product {
        Some(product) => {
            let locked = read_locked_fields(&product.locked_fields);
            let next_gtin = if locked.contains("gtin") {
                product.gtin.clone()
            } else if let Some(ref gtin_val) = incoming_gtin {
                if product.gtin.as_deref() != Some(gtin_val.as_str()) {
                    let conflict = Product::query()
                        .filter(Product::gtin.eq(gtin_val) & Product::id.ne(product.id))
                        .exists()
                        .await?;
                    if conflict {
                        return Err(laravel::Error::msg(format!(
                            "gtin `{gtin_val}` already belongs to another product"
                        )));
                    }
                }
                Some(gtin_val.clone())
            } else {
                product.gtin.clone()
            };
            (product.canonical_key.clone(), Some(product.slug.clone()), next_gtin)
        }
        None => {
            if payload.brand_slug.trim().is_empty() || payload.model_code.trim().is_empty() {
                return Err(laravel::Error::msg("brand_slug and model_code are required"));
            }
            (canon_key, None, incoming_gtin)
        }
    };

    // Never pass lock_edited_fields: true or force Published status during automated sync.
    let product = Box::pin(upsert_product(UpsertProductInput {
        category_slug: payload.category_slug.clone(),
        brand_slug: slugify_part(&payload.brand_slug),
        brand_name: payload.brand_name.clone(),
        slug: resolved_slug,
        canonical_key: resolved_canonical_key,
        gtin: resolved_gtin,
        model_code: payload.model_code.clone(),
        name: payload.name.clone(),
        summary: payload.summary.clone(),
        release_date: payload
            .release_date
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .and_then(|s| s.parse::<Date>().ok()),
        status: None,
        base_specs: payload.specs.clone(),
        spec_provenance: payload.provenance.clone(),
        benchmarks: Vec::new(),
        lock_edited_fields: false,
    }))
    .await?;

    let mut variant_ids_by_slug: HashMap<String, u64> = HashMap::new();
    let mut variant_slugs_by_requested: HashMap<String, String> = HashMap::new();
    for raw_variant in &payload.variants {
        let mut variant_input = raw_variant.clone();
        let requested_slug = variant_input.slug.trim().to_owned();

        if let Some(vg) = variant_input.gtin.as_deref().map(str::trim).filter(|s| !s.is_empty())
            && let Some(existing_variant) = ProductVariant::query()
                .filter(ProductVariant::product_id.eq(product.id) & ProductVariant::gtin.eq(vg))
                .first()
                .await?
        {
            variant_input.slug = existing_variant.slug;
        }

        let variant = Box::pin(upsert_variant(&product, variant_input)).await?;
        variant_ids_by_slug.insert(requested_slug.clone(), variant.id);
        variant_ids_by_slug.insert(variant.slug.clone(), variant.id);
        variant_slugs_by_requested.insert(requested_slug, variant.slug);
    }

    for benchmark in &payload.benchmarks {
        let mut benchmark_input = benchmark.clone();
        if let Some(requested_slug) = benchmark_input
            .variant_slug
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            && let Some(resolved_variant_slug) = variant_slugs_by_requested.get(requested_slug)
        {
            benchmark_input.variant_slug = Some(resolved_variant_slug.clone());
        }
        Box::pin(upsert_benchmark(product.id, benchmark_input)).await?;
    }

    for (img, compressed) in payload.images.iter().zip(compressed_images.iter()) {
        let variant_id =
            resolve_image_variant_id(product.id, img.variant_slug.as_deref(), &variant_ids_by_slug).await?;
        Box::pin(store_compressed_product_image(
            &product,
            variant_id,
            compressed,
            Some(&img.source_url),
            img.alt_text.clone(),
            img.is_primary,
            img.sort_order,
            disk,
        ))
        .await?;
    }

    for review in &payload.reviews {
        Box::pin(upsert_review(product.id, review.clone())).await?;
    }

    upsert_external_ref(existing_ref, product.id, source_name, external_id, source_hash).await?;

    if was_existing {
        Ok(RecordOutcome::Updated {
            category_id: product.category_id,
        })
    } else {
        Ok(RecordOutcome::Created {
            category_id: product.category_id,
        })
    }
}

async fn enrich_existing_product(
    product: Product,
    existing_ref: Option<ProductExternalRef>,
    source_name: &str,
    external_id: &str,
    source_hash: &str,
    incoming_specs: &Value,
) -> laravel::Result<RecordOutcome> {
    let category = Category::find_or_fail(product.category_id).await?;
    let specs_map = match incoming_specs {
        Value::Null => Map::new(),
        Value::Object(map) => map.clone(),
        _ => return Err(laravel::Error::msg("specs must be a JSON object")),
    };

    let Some((filtered_specs, official_provenance)) = filter_eprel_specs(&category.slug, &specs_map) else {
        return Ok(RecordOutcome::Skipped);
    };

    if filtered_specs.is_empty() {
        upsert_external_ref(existing_ref, product.id, source_name, external_id, source_hash).await?;
        return Ok(RecordOutcome::Skipped);
    }

    let before_specs = product.base_specs.clone();
    let before_provenance = product.spec_provenance.clone();
    let brand = Brand::find_or_fail(product.brand_id).await?;

    let updated = Box::pin(upsert_product(UpsertProductInput {
        category_slug: category.slug,
        brand_slug: brand.slug,
        brand_name: Some(brand.name),
        slug: Some(product.slug),
        canonical_key: product.canonical_key,
        gtin: product.gtin,
        model_code: product.model_code,
        name: product.name,
        summary: LocalizedText::default(),
        release_date: None,
        status: None,
        base_specs: Value::Object(filtered_specs),
        spec_provenance: Value::Object(official_provenance),
        benchmarks: Vec::new(),
        lock_edited_fields: false,
    }))
    .await?;

    upsert_external_ref(existing_ref, updated.id, source_name, external_id, source_hash).await?;

    if updated.base_specs != before_specs || updated.spec_provenance != before_provenance {
        Ok(RecordOutcome::Updated {
            category_id: updated.category_id,
        })
    } else {
        Ok(RecordOutcome::Skipped)
    }
}

async fn resolve_image_variant_id(
    product_id: u64,
    variant_slug: Option<&str>,
    known_map: &HashMap<String, u64>,
) -> laravel::Result<Option<u64>> {
    let Some(slug) = variant_slug.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };

    if let Some(&id) = known_map.get(slug) {
        return Ok(Some(id));
    }

    let variant = ProductVariant::query()
        .filter(ProductVariant::product_id.eq(product_id) & ProductVariant::slug.eq(slug))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("unknown variant `{slug}` for product `{product_id}`")))?;

    Ok(Some(variant.id))
}

async fn upsert_external_ref(
    existing_ref: Option<ProductExternalRef>,
    product_id: u64,
    source_name: &str,
    external_id: &str,
    source_hash: &str,
) -> laravel::Result<()> {
    let now = laravel::now();
    if let Some(mut ext_ref) = existing_ref {
        update!(ext_ref {
            product_id,
            source_hash,
            last_synced_at: now,
        })
        .await?;
    } else {
        create!(ProductExternalRef {
            product_id,
            source_name,
            external_id,
            source_hash,
            last_synced_at: now,
        })
        .await?;
    }
    Ok(())
}

fn sort_json_keys(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<String, Value> = map.into_iter().map(|(k, v)| (k, sort_json_keys(v))).collect();
            let mut out = Map::new();
            for (k, v) in sorted {
                out.insert(k, v);
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sort_json_keys).collect()),
        other => other,
    }
}
