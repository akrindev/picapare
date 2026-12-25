use std::collections::{HashMap, HashSet};

use laravel::db::{self, col};
use laravel::model::Relation;
use laravel::numeric::Decimal;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::actions::comparisons::ComparisonItem;
use crate::actions::exchange_rates::{format_minor_amount, resolve_variant_price};
use crate::actions::media::image_url;
use crate::actions::variants::effective_specs;
use crate::models::{
    BlogPost, Brand, Category, Comparison, Currency, ExchangeRate, Locale, Product, ProductBenchmark, ProductImage,
    ProductReview, ProductStatus, ProductVariant, ReviewPlatform, SpecDataType, SpecDefinition, SpecGroup,
    SpecPolarity,
};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryNodeDto {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub slug: String,
    pub name: String,
    pub tagline: String,
    pub is_comparable: bool,
    pub sort_order: i32,
    pub children: Vec<CategoryNodeDto>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryRefDto {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub tagline: String,
    pub is_comparable: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubCategoryDto {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub tagline: String,
    pub is_comparable: bool,
    pub product_count: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrandDto {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub logo_url: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedPriceDto {
    pub amount_minor: i64,
    pub currency: Currency,
    pub formatted: String,
    pub is_regional_override: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageDto {
    pub id: u64,
    pub variant_id: Option<u64>,
    pub url: Option<String>,
    pub alt_text: String,
    pub is_primary: bool,
    pub sort_order: i32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantSummaryDto {
    pub id: u64,
    pub slug: String,
    pub label: String,
    pub sku: Option<String>,
    pub is_default: bool,
    pub base_price_usd_cents: i64,
    pub price: ResolvedPriceDto,
    pub computed_scores: Value,
    pub overall_score: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantDetailDto {
    pub id: u64,
    pub slug: String,
    pub label: String,
    pub sku: Option<String>,
    pub gtin: Option<String>,
    pub is_default: bool,
    pub base_price_usd_cents: i64,
    pub price: ResolvedPriceDto,
    pub spec_overrides: Value,
    pub effective_specs: Value,
    pub computed_scores: Value,
    pub overall_score: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductSummaryDto {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub model_code: String,
    pub summary: String,
    pub release_date: Option<String>,
    pub brand: BrandDto,
    pub category: CategoryRefDto,
    pub default_variant: Option<VariantSummaryDto>,
    pub primary_image: Option<ImageDto>,
    pub preview_specs: Map<String, Value>,
    pub overall_score: Option<f64>,
    pub data_completeness: f64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonItemPreviewDto {
    pub product_id: u64,
    pub slug: String,
    pub name: String,
    pub brand_name: String,
    pub brand_logo_url: Option<String>,
    pub variant_slug: Option<String>,
    pub variant_label: Option<String>,
    pub primary_image: Option<ImageDto>,
    pub preview_specs: Map<String, Value>,
    pub price: Option<ResolvedPriceDto>,
    pub overall_score: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonSummaryDto {
    pub id: u64,
    pub short_slug: String,
    pub title: String,
    pub is_featured: bool,
    pub views_count: i64,
    pub category: CategoryRefDto,
    pub items: Vec<ComparisonItemPreviewDto>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecDefinitionRowDto {
    pub id: u64,
    pub key: String,
    pub label: String,
    pub tooltip: String,
    pub data_type: SpecDataType,
    pub unit: Option<String>,
    pub polarity: SpecPolarity,
    pub enum_rank_map: Value,
    pub scoring_weight: f64,
    pub norm_config: Value,
    pub is_key_spec: bool,
    pub is_chartable: bool,
    pub is_filterable: bool,
    pub value: Option<Value>,
    pub provenance: Option<Value>,
    pub is_overridden: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecGroupRowDto {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub score_weight: f64,
    pub sort_order: i32,
    pub definitions: Vec<SpecDefinitionRowDto>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewDto {
    pub id: u64,
    pub platform: ReviewPlatform,
    pub url: String,
    pub embed_id: Option<String>,
    pub title: String,
    pub creator_name: Option<String>,
    pub thumbnail_url: Option<String>,
    pub locale: Option<String>,
    pub verdict_summary: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchmarkDto {
    pub id: u64,
    pub variant_id: Option<u64>,
    pub suite: String,
    pub metric: String,
    pub score: f64,
    pub unit: Option<String>,
    pub source: String,
    pub tested_at: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlogCategoryDto {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub description: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlogTagDto {
    pub id: u64,
    pub slug: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlogAuthorDto {
    pub id: u64,
    pub name: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlogPostSummaryDto {
    pub id: u64,
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub cover_image_url: Option<String>,
    pub published_at: Option<String>,
    pub reading_time_min: i32,
    pub category: BlogCategoryDto,
    pub author: BlogAuthorDto,
    pub tags: Vec<BlogTagDto>,
}

pub async fn load_category_tree(locale: Locale) -> laravel::Result<Vec<CategoryNodeDto>> {
    let categories = Category::query()
        .order_by(Category::sort_order)
        .order_by(Category::id)
        .get()
        .await?;

    let mut by_parent: HashMap<Option<u64>, Vec<Category>> = HashMap::new();
    for category in categories {
        by_parent.entry(category.parent_id).or_default().push(category);
    }

    Ok(build_category_nodes(None, &by_parent, locale))
}

fn build_category_nodes(
    parent_id: Option<u64>,
    by_parent: &HashMap<Option<u64>, Vec<Category>>,
    locale: Locale,
) -> Vec<CategoryNodeDto> {
    let Some(items) = by_parent.get(&parent_id) else {
        return Vec::new();
    };

    items
        .iter()
        .map(|category| CategoryNodeDto {
            id: category.id,
            parent_id: category.parent_id,
            slug: category.slug.clone(),
            name: category.name.resolve(locale).to_owned(),
            tagline: category.tagline.resolve(locale).to_owned(),
            is_comparable: category.is_comparable,
            sort_order: category.sort_order,
            children: build_category_nodes(Some(category.id), by_parent, locale),
        })
        .collect()
}

pub fn category_ref(category: &Category, locale: Locale) -> CategoryRefDto {
    CategoryRefDto {
        id: category.id,
        slug: category.slug.clone(),
        name: category.name.resolve(locale).to_owned(),
        tagline: category.tagline.resolve(locale).to_owned(),
        is_comparable: category.is_comparable,
    }
}

pub fn brand_dto(brand: &Brand) -> BrandDto {
    BrandDto {
        id: brand.id,
        slug: brand.slug.clone(),
        name: brand.name.clone(),
        logo_url: crate::actions::brand_logos::resolve_logo_url(brand),
    }
}

pub async fn load_last_fx_sync() -> laravel::Result<Option<String>> {
    let latest = ExchangeRate::query()
        .order_by(ExchangeRate::fetched_at.desc())
        .order_by(ExchangeRate::id.desc())
        .first()
        .await?;

    Ok(latest.map(|rate| rate.fetched_at.to_string()))
}

pub fn resolve_price_dto(
    variant: &ProductVariant,
    rates: &HashMap<Currency, Decimal>,
    currency: Currency,
) -> ResolvedPriceDto {
    let overrides: Vec<(Currency, i64)> = variant
        .regional_prices
        .iter()
        .map(|price| (price.currency, price.amount_minor))
        .collect();
    let resolved = resolve_variant_price(variant.base_price_usd_cents, &overrides, rates, currency);

    ResolvedPriceDto {
        amount_minor: resolved.amount_minor,
        currency: resolved.currency,
        formatted: format_minor_amount(resolved.amount_minor, resolved.currency),
        is_regional_override: resolved.is_regional_override,
    }
}

pub fn sorted_variants(variants: &[ProductVariant]) -> Vec<&ProductVariant> {
    let mut sorted: Vec<&ProductVariant> = variants.iter().collect();
    sorted.sort_by_key(|variant| (variant.sort_order, variant.id));
    sorted
}

pub fn select_active_variant<'a>(
    variants: &'a [ProductVariant],
    requested_slug: Option<&str>,
) -> Option<&'a ProductVariant> {
    let sorted = sorted_variants(variants);
    if let Some(slug) = requested_slug.map(str::trim).filter(|s| !s.is_empty())
        && let Some(found) = sorted.iter().copied().find(|variant| variant.slug == slug)
    {
        return Some(found);
    }

    sorted
        .iter()
        .copied()
        .find(|variant| variant.is_default)
        .or_else(|| sorted.first().copied())
}

pub fn variant_summary_dto(
    variant: &ProductVariant,
    rates: &HashMap<Currency, Decimal>,
    currency: Currency,
) -> VariantSummaryDto {
    VariantSummaryDto {
        id: variant.id,
        slug: variant.slug.clone(),
        label: variant.label.clone(),
        sku: variant.sku.clone(),
        is_default: variant.is_default,
        base_price_usd_cents: variant.base_price_usd_cents,
        price: resolve_price_dto(variant, rates, currency),
        overall_score: overall_score(&variant.computed_scores),
        computed_scores: variant.computed_scores.clone(),
    }
}

pub fn variant_detail_dto(
    product: &Product,
    variant: &ProductVariant,
    rates: &HashMap<Currency, Decimal>,
    currency: Currency,
) -> VariantDetailDto {
    let specs = effective_specs(&product.base_specs, &variant.spec_overrides);
    let computed_scores = active_scores_for(product, Some(variant));

    VariantDetailDto {
        id: variant.id,
        slug: variant.slug.clone(),
        label: variant.label.clone(),
        sku: variant.sku.clone(),
        gtin: variant.gtin.clone(),
        is_default: variant.is_default,
        base_price_usd_cents: variant.base_price_usd_cents,
        price: resolve_price_dto(variant, rates, currency),
        spec_overrides: variant.spec_overrides.clone(),
        effective_specs: specs,
        overall_score: overall_score(&computed_scores),
        computed_scores,
    }
}

pub fn active_scores_for(product: &Product, variant: Option<&ProductVariant>) -> Value {
    if let Some(variant) = variant
        && variant.computed_scores.as_object().is_some_and(|map| !map.is_empty())
    {
        return variant.computed_scores.clone();
    }

    product.computed_scores.clone()
}

pub fn overall_score(scores: &Value) -> Option<f64> {
    scores.get("overall").and_then(Value::as_f64).filter(|n| n.is_finite())
}

pub fn prioritized_images(images: &[ProductImage], active_variant_id: Option<u64>) -> Vec<&ProductImage> {
    let mut ordered: Vec<&ProductImage> = images.iter().collect();
    ordered.sort_by_key(|image| {
        let bucket = match (active_variant_id, image.variant_id) {
            (Some(target), Some(vid)) if vid == target => 0_u8,
            (_, None) => 1_u8,
            _ => 2_u8,
        };
        (bucket, !image.is_primary, image.sort_order, image.id)
    });
    ordered
}

pub async fn build_gallery(images: &[ProductImage], active_variant_id: Option<u64>, locale: Locale) -> Vec<ImageDto> {
    let ordered = prioritized_images(images, active_variant_id);
    let mut gallery = Vec::with_capacity(ordered.len());
    for image in ordered {
        let url = image_url(&image.storage_disk, &image.path_or_url).await;
        gallery.push(ImageDto {
            id: image.id,
            variant_id: image.variant_id,
            url,
            alt_text: image.alt_text.resolve(locale).to_owned(),
            is_primary: image.is_primary,
            sort_order: image.sort_order,
        });
    }
    gallery
}

pub async fn resolve_primary_image_urls(products: &[Product], locale: Locale) -> HashMap<u64, ImageDto> {
    let mut map = HashMap::with_capacity(products.len());
    for product in products {
        let default_variant_id = select_active_variant(&product.variants, None).map(|v| v.id);
        let Some(image) = prioritized_images(&product.images, default_variant_id)
            .into_iter()
            .next()
        else {
            continue;
        };
        let url = image_url(&image.storage_disk, &image.path_or_url).await;
        map.insert(
            product.id,
            ImageDto {
                id: image.id,
                variant_id: image.variant_id,
                url,
                alt_text: image.alt_text.resolve(locale).to_owned(),
                is_primary: image.is_primary,
                sort_order: image.sort_order,
            },
        );
    }
    map
}

fn preview_specs(product: &Product, variant: Option<&ProductVariant>) -> Map<String, Value> {
    // Cards only need these measurements, not the full spec sheet for every product.
    [
        "display_size_in",
        "screen_size_in",
        "cores",
        "vram_gb",
        "net_capacity_l",
    ]
    .into_iter()
    .filter_map(|key| {
        let value = variant
            .and_then(|v| v.spec_overrides.get(key))
            .or_else(|| product.base_specs.get(key))?;
        value.is_number().then(|| (key.to_owned(), value.clone()))
    })
    .collect()
}

pub fn product_summary_dto(
    product: &Product,
    primary_image: Option<ImageDto>,
    rates: &HashMap<Currency, Decimal>,
    locale: Locale,
    currency: Currency,
) -> ProductSummaryDto {
    let default_variant = select_active_variant(&product.variants, None);
    let active_scores = active_scores_for(product, default_variant);

    ProductSummaryDto {
        id: product.id,
        slug: product.slug.clone(),
        name: product.name.clone(),
        model_code: product.model_code.clone(),
        summary: product.summary.resolve(locale).to_owned(),
        release_date: product.release_date.map(|date| date.to_string()),
        brand: brand_dto(&product.brand),
        category: category_ref(&product.category, locale),
        default_variant: default_variant.map(|variant| variant_summary_dto(variant, rates, currency)),
        primary_image,
        preview_specs: preview_specs(product, default_variant),
        overall_score: overall_score(&active_scores),
        data_completeness: product.data_completeness,
    }
}

pub async fn build_product_summaries(
    products: &[Product],
    rates: &HashMap<Currency, Decimal>,
    locale: Locale,
    currency: Currency,
) -> Vec<ProductSummaryDto> {
    let mut primary_images = resolve_primary_image_urls(products, locale).await;
    products
        .iter()
        .map(|product| product_summary_dto(product, primary_images.remove(&product.id), rates, locale, currency))
        .collect()
}

pub async fn load_featured_comparisons(
    category_ids: Option<&[u64]>,
    limit: u64,
    rates: &HashMap<Currency, Decimal>,
    locale: Locale,
    currency: Currency,
) -> laravel::Result<Vec<ComparisonSummaryDto>> {
    let mut query = Comparison::query()
        .filter(Comparison::is_featured.eq(true))
        .with(Comparison::category)
        .order_by(Comparison::views_count.desc())
        .order_by(Comparison::id.desc())
        .limit(limit);

    if let Some(ids) = category_ids {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        query = query.filter(Comparison::category_id.is_in(ids));
    }

    let comparisons = query.get().await?;
    build_comparison_summaries(comparisons, rates, locale, currency).await
}

pub async fn build_comparison_summaries(
    comparisons: Vec<Comparison>,
    rates: &HashMap<Currency, Decimal>,
    locale: Locale,
    currency: Currency,
) -> laravel::Result<Vec<ComparisonSummaryDto>> {
    if comparisons.is_empty() {
        return Ok(Vec::new());
    }

    let mut product_ids = HashSet::new();
    let mut parsed_items: Vec<(Comparison, Vec<ComparisonItem>)> = Vec::with_capacity(comparisons.len());
    for comparison in comparisons {
        let items: Vec<ComparisonItem> = serde_json::from_value(comparison.items.clone()).unwrap_or_default();
        for item in &items {
            product_ids.insert(item.product_id);
        }
        parsed_items.push((comparison, items));
    }

    let products_by_id: HashMap<u64, Product> = if product_ids.is_empty() {
        HashMap::new()
    } else {
        let ids: Vec<u64> = product_ids.into_iter().collect();
        Product::query()
            .filter(Product::id.is_in(ids) & Product::status.eq(ProductStatus::Published))
            .with((
                Product::brand,
                Product::variants.with(ProductVariant::regional_prices),
                Product::images,
            ))
            .get()
            .await?
            .into_iter()
            .map(|product| (product.id, product))
            .collect()
    };

    let mut summaries = Vec::new();
    for (comparison, raw_items) in parsed_items {
        let mut previews = Vec::new();
        for item in raw_items {
            let Some(product) = products_by_id.get(&item.product_id) else {
                continue;
            };
            let variant = item
                .variant_id
                .and_then(|vid| product.variants.iter().find(|v| v.id == vid))
                .or_else(|| select_active_variant(&product.variants, None));
            let primary_image = match prioritized_images(&product.images, variant.map(|v| v.id))
                .into_iter()
                .next()
            {
                Some(image) => Some(ImageDto {
                    id: image.id,
                    variant_id: image.variant_id,
                    url: image_url(&image.storage_disk, &image.path_or_url).await,
                    alt_text: image.alt_text.resolve(locale).to_owned(),
                    is_primary: image.is_primary,
                    sort_order: image.sort_order,
                }),
                None => None,
            };
            let scores = active_scores_for(product, variant);

            previews.push(ComparisonItemPreviewDto {
                product_id: product.id,
                slug: product.slug.clone(),
                name: product.name.clone(),
                brand_name: product.brand.name.clone(),
                brand_logo_url: crate::actions::brand_logos::resolve_logo_url(&product.brand),
                variant_slug: variant.map(|v| v.slug.clone()),
                variant_label: variant.map(|v| v.label.clone()),
                primary_image,
                preview_specs: preview_specs(product, variant),
                price: variant.map(|v| resolve_price_dto(v, rates, currency)),
                overall_score: overall_score(&scores),
            });
        }

        if previews.len() < 2 {
            continue;
        }

        let title = comparison
            .title
            .as_ref()
            .map(|text| text.resolve(locale).to_owned())
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| {
                previews
                    .iter()
                    .take(2)
                    .map(|item| item.name.as_str())
                    .collect::<Vec<_>>()
                    .join(" vs ")
            });

        summaries.push(ComparisonSummaryDto {
            id: comparison.id,
            short_slug: comparison.short_slug,
            title,
            is_featured: comparison.is_featured,
            views_count: comparison.views_count,
            category: category_ref(&comparison.category, locale),
            items: previews,
        });
    }

    Ok(summaries)
}

pub fn build_spec_groups(
    groups: &[SpecGroup],
    definitions: &[SpecDefinition],
    effective: Option<&Value>,
    provenance: Option<&Value>,
    overrides: Option<&Value>,
    locale: Locale,
) -> Vec<SpecGroupRowDto> {
    let mut defs_by_group: HashMap<u64, Vec<&SpecDefinition>> = HashMap::new();
    for def in definitions {
        defs_by_group.entry(def.spec_group_id).or_default().push(def);
    }

    let empty_obj = Map::new();
    let override_map = overrides.and_then(Value::as_object).unwrap_or(&empty_obj);
    let prov_map = provenance.and_then(Value::as_object).unwrap_or(&empty_obj);
    let effective_map = effective.and_then(Value::as_object).unwrap_or(&empty_obj);

    groups
        .iter()
        .map(|group| {
            let mut defs = defs_by_group.get(&group.id).cloned().unwrap_or_default();
            defs.sort_by_key(|def| (def.sort_order, def.id));

            let rows = defs
                .into_iter()
                .map(|def| SpecDefinitionRowDto {
                    id: def.id,
                    key: def.key.clone(),
                    label: def.label.resolve(locale).to_owned(),
                    tooltip: def.tooltip.resolve(locale).to_owned(),
                    data_type: def.data_type,
                    unit: def.unit.clone(),
                    polarity: def.polarity,
                    enum_rank_map: def.enum_rank_map.clone(),
                    scoring_weight: def.scoring_weight,
                    norm_config: def.norm_config.clone(),
                    is_key_spec: def.is_key_spec,
                    is_chartable: def.is_chartable,
                    is_filterable: def.is_filterable,
                    value: effective_map.get(&def.key).cloned(),
                    provenance: prov_map.get(&def.key).cloned(),
                    is_overridden: override_map.contains_key(&def.key),
                })
                .collect();

            SpecGroupRowDto {
                id: group.id,
                slug: group.slug.clone(),
                name: group.name.resolve(locale).to_owned(),
                score_weight: group.score_weight,
                sort_order: group.sort_order,
                definitions: rows,
            }
        })
        .collect()
}

pub fn review_dtos(reviews: &[ProductReview], locale: Locale) -> Vec<ReviewDto> {
    let mut ordered: Vec<&ProductReview> = reviews.iter().collect();
    ordered.sort_by_key(|review| (review.sort_order, review.id));

    ordered
        .into_iter()
        .map(|review| ReviewDto {
            id: review.id,
            platform: review.platform,
            url: review.url.clone(),
            embed_id: review.embed_id.clone(),
            title: review.title.clone(),
            creator_name: review.creator_name.clone(),
            thumbnail_url: review.thumbnail_url.clone(),
            locale: review.locale.clone(),
            verdict_summary: review.verdict_summary.resolve(locale).to_owned(),
        })
        .collect()
}

pub fn benchmark_dtos(benchmarks: &[ProductBenchmark], active_variant_id: Option<u64>) -> Vec<BenchmarkDto> {
    let mut filtered: Vec<&ProductBenchmark> = benchmarks
        .iter()
        .filter(|benchmark| benchmark.variant_id.is_none() || benchmark.variant_id == active_variant_id)
        .collect();
    filtered.sort_by(|a, b| {
        a.suite
            .cmp(&b.suite)
            .then_with(|| a.metric.cmp(&b.metric))
            .then_with(|| a.id.cmp(&b.id))
    });

    filtered
        .into_iter()
        .map(|benchmark| BenchmarkDto {
            id: benchmark.id,
            variant_id: benchmark.variant_id,
            suite: benchmark.suite.clone(),
            metric: benchmark.metric.clone(),
            score: benchmark.score,
            unit: benchmark.unit.clone(),
            source: benchmark.source.clone(),
            tested_at: benchmark.tested_at.map(|ts| ts.to_string()),
        })
        .collect()
}

pub fn blog_post_summary_dto(post: &BlogPost, locale: Locale) -> BlogPostSummaryDto {
    let mut tags: Vec<BlogTagDto> = post
        .tags
        .iter()
        .map(|tag| BlogTagDto {
            id: tag.id,
            slug: tag.slug.clone(),
            name: tag.name.resolve(locale).to_owned(),
        })
        .collect();
    tags.sort_by(|a, b| a.slug.cmp(&b.slug).then_with(|| a.id.cmp(&b.id)));

    BlogPostSummaryDto {
        id: post.id,
        slug: post.slug.clone(),
        title: post.title.resolve(locale).to_owned(),
        excerpt: post.excerpt.resolve(locale).to_owned(),
        cover_image_url: post.cover_image_url.clone(),
        published_at: post.published_at.map(|ts| ts.to_string()),
        reading_time_min: post.reading_time_min,
        category: BlogCategoryDto {
            id: post.blog_category.id,
            slug: post.blog_category.slug.clone(),
            name: post.blog_category.name.resolve(locale).to_owned(),
            description: post.blog_category.description.resolve(locale).to_owned(),
        },
        author: BlogAuthorDto {
            id: post.author.id,
            name: post.author.name.clone(),
        },
        tags,
    }
}

pub async fn load_published_product_counts(category_ids: &[u64]) -> laravel::Result<HashMap<u64, u64>> {
    if category_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let rows: Vec<(u64, i64)> = db::table("products")
        .select(("category_id", col("*").count().alias("cnt")))
        .filter(col("category_id").is_in(category_ids) & col("status").eq("published"))
        .group_by(["category_id"])
        .get()
        .await?;

    Ok(rows
        .into_iter()
        .map(|(cat_id, count)| (cat_id, count.max(0) as u64))
        .collect())
}

pub fn empty_paginator_json() -> Value {
    json!({
        "data": [],
        "current_page": 1,
        "last_page": 1,
        "per_page": 24,
        "total": 0,
        "links": []
    })
}
