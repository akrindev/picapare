use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage;
use laravel::time::civil::Date;
use laravel::validation::Sometimes;
use serde_json::{Value, json};

use crate::actions::catalog::overall_score;
use crate::actions::media::image_url;
use crate::actions::products::{UpsertProductInput, upsert_product};
use crate::actions::scoring::recompute_category_scores;
use crate::http::handlers::admin::{
    LocalizedTextInput, clean_opt, error_on_field, invalid_field, parse_json_object, product_error_field,
};
use crate::models::{
    AdminPolicy, Brand, Category, Locale, Product, ProductImage, ProductStatus, ProductVariant, SpecDefinition,
    SpecGroup,
};

const PER_PAGE: u64 = 24;

#[laravel::query]
pub struct ProductFilters {
    pub category: Option<String>,
    pub status: Option<ProductStatus>,
    #[default]
    #[validate(max_length(100))]
    pub q: String,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct StoreProductInput {
    #[validate(required, max_length(100))]
    pub category_slug: String,
    #[validate(required, max_length(100))]
    pub brand_slug: String,
    #[validate(max_length(160))]
    pub brand_name: Option<String>,
    #[validate(max_length(160))]
    pub slug: Option<String>,
    #[validate(required, max_length(200))]
    pub canonical_key: String,
    #[validate(max_length(64))]
    pub gtin: Option<String>,
    #[validate(required, max_length(120))]
    pub model_code: String,
    #[validate(required, max_length(200))]
    pub name: String,
    #[serde(default)]
    pub summary: LocalizedTextInput,
    pub release_date: Option<Date>,
    pub status: Option<ProductStatus>,
    #[serde(default)]
    pub base_specs: Value,
    #[serde(default)]
    pub spec_provenance: Value,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct UpdateProductInput {
    #[validate(max_length(100))]
    pub category_slug: Option<String>,
    #[validate(max_length(100))]
    pub brand_slug: Option<String>,
    #[validate(max_length(160))]
    pub brand_name: Option<String>,
    #[validate(max_length(160))]
    pub slug: Option<String>,
    #[validate(max_length(200))]
    pub canonical_key: Option<String>,
    #[serde(default)]
    pub gtin: Sometimes<Option<String>>,
    #[validate(max_length(120))]
    pub model_code: Option<String>,
    #[validate(max_length(200))]
    pub name: Option<String>,
    pub summary: Option<LocalizedTextInput>,
    #[serde(default)]
    pub release_date: Sometimes<Option<Date>>,
    pub status: Option<ProductStatus>,
    #[serde(default)]
    pub base_specs: Option<Value>,
    #[serde(default)]
    pub spec_provenance: Option<Value>,
}

pub async fn index(Query(filters): Query<ProductFilters>) -> laravel::Result<Page> {
    let categories = Category::query()
        .filter(Category::is_comparable.eq(true))
        .order_by(Category::sort_order)
        .order_by(Category::id)
        .get()
        .await?;

    let mut query = Product::query().with((Product::brand, Product::category, Product::images, Product::variants));

    if let Some(ref cat_slug) = clean_opt(filters.category.clone())
        && let Some(cat) = categories.iter().find(|c| c.slug == *cat_slug)
    {
        query = query.filter(Product::category_id.eq(cat.id));
    }

    if let Some(status) = filters.status {
        query = query.filter(Product::status.eq(status));
    }

    let search = filters.q.trim().to_owned();
    if !search.is_empty() {
        let pattern = format!("%{search}%");
        query = query.filter(
            Product::name.like(&pattern)
                | Product::slug.like(&pattern)
                | Product::model_code.like(&pattern)
                | Product::canonical_key.like(&pattern),
        );
    }

    let page_num = u64::from(filters.page.max(1));
    let total = query.clone().count().await?;
    let last_page = total.div_ceil(PER_PAGE).max(1);
    let current_page = page_num.min(last_page);
    let offset = (current_page - 1) * PER_PAGE;

    let rows = query
        .order_by(Product::updated_at.desc())
        .order_by(Product::id.desc())
        .limit(PER_PAGE)
        .offset(offset)
        .get()
        .await?;

    let mut products = Vec::with_capacity(rows.len());
    for product in rows {
        let primary_img = product
            .images
            .iter()
            .find(|img| img.is_primary && img.variant_id.is_none())
            .or_else(|| product.images.first());
        let primary_image_url = match primary_img {
            Some(img) => image_url(&img.storage_disk, &img.path_or_url).await,
            None => None,
        };

        products.push(json!({
            "id": product.id,
            "slug": product.slug,
            "name": product.name,
            "modelCode": product.model_code,
            "canonicalKey": product.canonical_key,
            "status": product.status,
            "dataCompleteness": product.data_completeness,
            "overallScore": overall_score(&product.computed_scores),
            "category": {
                "id": product.category.id,
                "slug": product.category.slug,
                "name": product.category.name.resolve(Locale::En),
            },
            "brand": {
                "id": product.brand.id,
                "slug": product.brand.slug,
                "name": product.brand.name,
            },
            "variantCount": product.variants.len(),
            "imageCount": product.images.len(),
            "primaryImageUrl": primary_image_url,
            "lockedFields": product.locked_fields,
            "updatedAt": product.updated_at.to_string(),
        }));
    }

    let category_options: Vec<_> = categories
        .into_iter()
        .map(|cat| {
            json!({
                "id": cat.id,
                "slug": cat.slug,
                "name": cat.name.resolve(Locale::En),
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Products/Index",
        props! {
            products => products,
            pagination => json!({
                "currentPage": current_page,
                "perPage": PER_PAGE,
                "total": total,
                "lastPage": last_page,
            }),
            filters => json!({
                "category": filters.category,
                "status": filters.status,
                "q": search,
                "page": current_page,
            }),
            categories => category_options,
        },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    let (categories, brands) = load_form_options().await?;

    Ok(inertia::render(
        "Admin/Products/Form",
        props! {
            mode => "create",
            product => Value::Null,
            variants => json!([]),
            images => json!([]),
            reviews => json!([]),
            benchmarks => json!([]),
            categories => categories,
            brands => brands,
        },
    ))
}

pub async fn store(Valid(form): Valid<StoreProductInput>) -> laravel::Result<Redirect> {
    let base_specs = parse_json_object(form.base_specs, "base_specs")?;
    let spec_provenance = parse_json_object(form.spec_provenance, "spec_provenance")?;

    let product = upsert_product(UpsertProductInput {
        category_slug: form.category_slug,
        brand_slug: form.brand_slug,
        brand_name: clean_opt(form.brand_name),
        slug: clean_opt(form.slug),
        canonical_key: form.canonical_key,
        gtin: clean_opt(form.gtin),
        model_code: form.model_code,
        name: form.name,
        summary: form.summary.into_localized(),
        release_date: form.release_date,
        status: form.status,
        base_specs,
        spec_provenance,
        benchmarks: Vec::new(),
        lock_edited_fields: true,
    })
    .await
    .map_err(|err| error_on_field(product_error_field(&err), err))?;

    recompute_category_scores(product.category_id).await?;
    inertia::flash("toast", "Product created.")?;

    Ok(redirect!(edit, &product))
}

pub async fn edit(product: Product) -> laravel::Result<Page> {
    let loaded = Product::query()
        .filter(Product::id.eq(product.id))
        .with((
            Product::brand,
            Product::category,
            Product::variants.with(ProductVariant::regional_prices),
            Product::images,
            Product::reviews,
            Product::benchmarks,
        ))
        .first_or_fail()
        .await?;

    let (categories, brands) = load_form_options().await?;

    let mut variants: Vec<_> = loaded.variants.iter().collect();
    variants.sort_by_key(|v| (v.sort_order, v.id));
    let variants_dto: Vec<_> = variants
        .into_iter()
        .map(|variant| {
            let mut prices: Vec<_> = variant.regional_prices.iter().collect();
            prices.sort_by_key(|p| p.currency.as_str().to_owned());
            let regional_prices: Vec<_> = prices
                .into_iter()
                .map(|price| {
                    json!({
                        "id": price.id,
                        "currency": price.currency,
                        "amountMinor": price.amount_minor,
                        "source": price.source,
                    })
                })
                .collect();

            json!({
                "id": variant.id,
                "slug": variant.slug,
                "label": variant.label,
                "sku": variant.sku,
                "gtin": variant.gtin,
                "isDefault": variant.is_default,
                "basePriceUsdCents": variant.base_price_usd_cents,
                "specOverrides": variant.spec_overrides,
                "computedScores": variant.computed_scores,
                "overallScore": overall_score(&variant.computed_scores),
                "sortOrder": variant.sort_order,
                "regionalPrices": regional_prices,
            })
        })
        .collect();

    let mut images: Vec<_> = loaded.images.iter().collect();
    images.sort_by_key(|img| (img.sort_order, img.id));
    let mut images_dto = Vec::with_capacity(images.len());
    for img in images {
        let url = image_url(&img.storage_disk, &img.path_or_url).await;
        images_dto.push(json!({
            "id": img.id,
            "variantId": img.variant_id,
            "storageDisk": img.storage_disk,
            "pathOrUrl": img.path_or_url,
            "url": url,
            "sourceUrl": img.source_url,
            "contentHash": img.content_hash,
            "altText": img.alt_text,
            "isPrimary": img.is_primary,
            "sortOrder": img.sort_order,
        }));
    }

    let mut reviews: Vec<_> = loaded.reviews.iter().collect();
    reviews.sort_by_key(|rev| (rev.sort_order, rev.id));
    let reviews_dto: Vec<_> = reviews
        .into_iter()
        .map(|review| {
            json!({
                "id": review.id,
                "platform": review.platform,
                "url": review.url,
                "canonicalUrl": review.canonical_url,
                "embedId": review.embed_id,
                "title": review.title,
                "creatorName": review.creator_name,
                "thumbnailUrl": review.thumbnail_url,
                "locale": review.locale,
                "verdictSummary": review.verdict_summary,
                "sortOrder": review.sort_order,
            })
        })
        .collect();

    let mut benchmarks: Vec<_> = loaded.benchmarks.iter().collect();
    benchmarks.sort_by(|a, b| {
        a.suite
            .cmp(&b.suite)
            .then(a.metric.cmp(&b.metric))
            .then(a.id.cmp(&b.id))
    });
    let benchmarks_dto: Vec<_> = benchmarks
        .into_iter()
        .map(|bench| {
            json!({
                "id": bench.id,
                "variantId": bench.variant_id,
                "suite": bench.suite,
                "metric": bench.metric,
                "score": bench.score,
                "unit": bench.unit,
                "source": bench.source,
                "testedAt": bench.tested_at.map(|ts| ts.to_string()),
            })
        })
        .collect();

    let product_dto = json!({
        "id": loaded.id,
        "categoryId": loaded.category_id,
        "categorySlug": loaded.category.slug,
        "brandId": loaded.brand_id,
        "brandSlug": loaded.brand.slug,
        "brandName": loaded.brand.name,
        "slug": loaded.slug,
        "canonicalKey": loaded.canonical_key,
        "gtin": loaded.gtin,
        "modelCode": loaded.model_code,
        "name": loaded.name,
        "summary": loaded.summary,
        "releaseDate": loaded.release_date.map(|d| d.to_string()),
        "status": loaded.status,
        "baseSpecs": loaded.base_specs,
        "specProvenance": loaded.spec_provenance,
        "lockedFields": loaded.locked_fields,
        "computedScores": loaded.computed_scores,
        "overallScore": overall_score(&loaded.computed_scores),
        "dataCompleteness": loaded.data_completeness,
    });

    Ok(inertia::render(
        "Admin/Products/Form",
        props! {
            mode => "edit",
            product => product_dto,
            variants => variants_dto,
            images => images_dto,
            reviews => reviews_dto,
            benchmarks => benchmarks_dto,
            categories => categories,
            brands => brands,
        },
    ))
}

pub async fn update(product: Product, Valid(form): Valid<UpdateProductInput>) -> laravel::Result<Redirect> {
    let current_category = Category::find_or_fail(product.category_id).await?;
    let current_brand = Brand::find_or_fail(product.brand_id).await?;

    if let Some(requested_key) = clean_opt(form.canonical_key)
        && requested_key != product.canonical_key
    {
        return Err(invalid_field(
            "canonical_key",
            "Canonical key cannot be changed on an existing product.",
        ));
    }

    let next_gtin = match form.gtin {
        Sometimes::Missing => product.gtin.clone(),
        Sometimes::Present(raw) => {
            let cleaned = clean_opt(raw);
            if let Some(ref gtin_val) = cleaned
                && product.gtin.as_deref() != Some(gtin_val.as_str())
            {
                let exists = Product::query()
                    .filter(Product::gtin.eq(gtin_val) & Product::id.ne(product.id))
                    .exists()
                    .await?;
                if exists {
                    return Err(invalid_field("gtin", "GTIN is already assigned to another product."));
                }
            }
            cleaned
        }
    };

    let base_specs = match form.base_specs {
        Some(raw) => parse_json_object(raw, "base_specs")?,
        None => Value::Object(serde_json::Map::new()),
    };
    let spec_provenance = match form.spec_provenance {
        Some(raw) => parse_json_object(raw, "spec_provenance")?,
        None => Value::Object(serde_json::Map::new()),
    };

    let next_release_date = match form.release_date {
        Sometimes::Missing => product.release_date,
        Sometimes::Present(date) => date,
    };

    let old_category_id = product.category_id;
    let updated = upsert_product(UpsertProductInput {
        category_slug: clean_opt(form.category_slug).unwrap_or(current_category.slug),
        brand_slug: clean_opt(form.brand_slug).unwrap_or(current_brand.slug),
        brand_name: clean_opt(form.brand_name).or(Some(current_brand.name)),
        slug: clean_opt(form.slug).or(Some(product.slug)),
        canonical_key: product.canonical_key,
        gtin: next_gtin,
        model_code: clean_opt(form.model_code).unwrap_or(product.model_code),
        name: clean_opt(form.name).unwrap_or(product.name),
        summary: form.summary.map(Into::into).unwrap_or(product.summary),
        release_date: next_release_date,
        status: form.status.or(Some(product.status)),
        base_specs,
        spec_provenance,
        benchmarks: Vec::new(),
        lock_edited_fields: true,
    })
    .await
    .map_err(|err| error_on_field(product_error_field(&err), err))?;

    recompute_category_scores(updated.category_id).await?;
    if updated.category_id != old_category_id {
        recompute_category_scores(old_category_id).await?;
    }

    inertia::flash("toast", "Product updated.")?;

    Ok(redirect!(edit, &updated))
}

pub async fn destroy(product: Product) -> laravel::Result<Redirect> {
    let category_id = product.category_id;
    let image_blobs: Vec<(String, String)> = ProductImage::query()
        .filter(ProductImage::product_id.eq(product.id))
        .get()
        .await?
        .into_iter()
        .map(|img| (img.storage_disk, img.path_or_url))
        .collect();

    product.delete().await?;
    recompute_category_scores(category_id).await?;

    for (disk_name, path) in image_blobs {
        let still_used = ProductImage::query()
            .filter(ProductImage::storage_disk.eq(&disk_name) & ProductImage::path_or_url.eq(&path))
            .exists()
            .await?;
        if !still_used && let Ok(disk) = storage::disk(&disk_name) {
            let _ = disk.delete(&path).await;
        }
    }

    inertia::flash("toast", "Product deleted.")?;

    Ok(redirect!(index))
}

async fn load_form_options() -> laravel::Result<(Vec<Value>, Vec<Value>)> {
    let categories = Category::query()
        .filter(Category::is_comparable.eq(true))
        .order_by(Category::sort_order)
        .order_by(Category::id)
        .get()
        .await?;

    let category_ids: Vec<u64> = categories.iter().map(|c| c.id).collect();
    let mut groups_by_cat: HashMap<u64, Vec<SpecGroup>> = HashMap::new();
    let mut defs_by_cat: HashMap<u64, Vec<SpecDefinition>> = HashMap::new();

    if !category_ids.is_empty() {
        for group in SpecGroup::query()
            .filter(SpecGroup::category_id.is_in(category_ids.clone()))
            .order_by(SpecGroup::sort_order)
            .order_by(SpecGroup::id)
            .get()
            .await?
        {
            groups_by_cat.entry(group.category_id).or_default().push(group);
        }

        for def in SpecDefinition::query()
            .filter(SpecDefinition::category_id.is_in(category_ids))
            .order_by(SpecDefinition::sort_order)
            .order_by(SpecDefinition::id)
            .get()
            .await?
        {
            defs_by_cat.entry(def.category_id).or_default().push(def);
        }
    }

    let category_dtos: Vec<Value> = categories
        .into_iter()
        .map(|cat| {
            let groups: Vec<Value> = groups_by_cat
                .remove(&cat.id)
                .unwrap_or_default()
                .into_iter()
                .map(|g| {
                    json!({
                        "id": g.id,
                        "slug": g.slug,
                        "name": g.name,
                        "scoreWeight": g.score_weight,
                        "sortOrder": g.sort_order,
                    })
                })
                .collect();
            let definitions: Vec<Value> = defs_by_cat
                .remove(&cat.id)
                .unwrap_or_default()
                .into_iter()
                .map(|d| {
                    json!({
                        "id": d.id,
                        "specGroupId": d.spec_group_id,
                        "key": d.key,
                        "label": d.label,
                        "tooltip": d.tooltip,
                        "dataType": d.data_type,
                        "unit": d.unit,
                        "polarity": d.polarity,
                        "enumRankMap": d.enum_rank_map,
                        "scoringWeight": d.scoring_weight,
                        "isKeySpec": d.is_key_spec,
                        "isChartable": d.is_chartable,
                        "isFilterable": d.is_filterable,
                        "sortOrder": d.sort_order,
                    })
                })
                .collect();

            json!({
                "id": cat.id,
                "slug": cat.slug,
                "name": cat.name,
                "nameEn": cat.name.resolve(Locale::En),
                "specGroups": groups,
                "specDefinitions": definitions,
            })
        })
        .collect();

    let brands: Vec<Value> = Brand::query()
        .order_by(Brand::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|brand| {
            json!({
                "id": brand.id,
                "slug": brand.slug,
                "name": brand.name,
            })
        })
        .collect();

    Ok((category_dtos, brands))
}
