use std::collections::{BTreeMap, HashMap};

use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::Value;

use crate::actions::catalog::{
    BrandDto, SubCategoryDto, blog_post_summary_dto, brand_dto, category_ref, empty_paginator_json,
    load_featured_comparisons, load_published_product_counts, product_summary_dto, resolve_primary_image_urls,
};
use crate::actions::exchange_rates::load_rate_map;
use crate::actions::localization::{ResolvedPreferences, resolve_from_request};
use crate::config::picapare::Picapare;
use crate::models::{
    BlogPost, BlogStatus, Brand, Category, Locale, Product, ProductStatus, ProductVariant, SpecDataType, SpecDefinition,
};

const PRODUCTS_PER_PAGE: u64 = 24;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FilterDefinitionDto {
    id: u64,
    key: String,
    label: String,
    tooltip: String,
    data_type: SpecDataType,
    unit: Option<String>,
    options: Vec<String>,
    min_value: Option<f64>,
    max_value: Option<f64>,
}

pub async fn show(
    Params((locale, category_slug)): Params<(Locale, String)>,
    request: Request,
) -> laravel::Result<Page> {
    let prefs = request.extension::<ResolvedPreferences>().copied().unwrap_or_else(|| {
        let app_config = laravel::config();
        let config = app_config.section::<Picapare>();
        resolve_from_request(&request, config)
    });
    let rates = load_rate_map().await?;

    let category = Category::query()
        .filter(Category::slug.eq(&category_slug))
        .first_or_fail()
        .await?;

    let mut metadata = laravel::head::Head::new().title(category.name.resolve(locale));
    let tagline = category.tagline.resolve(locale);
    if !tagline.is_empty() {
        metadata = metadata.description(tagline);
    }
    laravel::head::merge(metadata);

    let parent = match category.parent_id {
        Some(parent_id) => Category::find(parent_id).await?.map(|row| category_ref(&row, locale)),
        None => None,
    };

    let children = Category::query()
        .filter(Category::parent_id.eq(category.id))
        .order_by(Category::sort_order)
        .order_by(Category::id)
        .get()
        .await?;

    let scope_category_ids: Vec<u64> = if category.is_comparable {
        vec![category.id]
    } else {
        let mut ids: Vec<u64> = children.iter().map(|child| child.id).collect();
        ids.push(category.id);
        ids
    };

    let featured_comparisons =
        load_featured_comparisons(Some(&scope_category_ids), 6, &rates, locale, prefs.currency).await?;

    let related_post_models = BlogPost::query()
        .filter(BlogPost::status.eq(BlogStatus::Published) & BlogPost::related_category_id.is_in(&scope_category_ids))
        .with((BlogPost::blog_category, BlogPost::author, BlogPost::tags))
        .order_by(BlogPost::published_at.desc())
        .order_by(BlogPost::id.desc())
        .limit(6)
        .get()
        .await?;
    let related_posts: Vec<_> = related_post_models
        .iter()
        .map(|post| blog_post_summary_dto(post, locale))
        .collect();

    let category_dto = serde_json::json!({
        "id": category.id,
        "slug": category.slug,
        "name": category.name.resolve(locale),
        "tagline": category.tagline.resolve(locale),
        "isComparable": category.is_comparable,
        "landingConfig": category.landing_config,
        "scoringPresets": category.scoring_presets,
    });

    if !category.is_comparable {
        let child_ids: Vec<u64> = children.iter().map(|child| child.id).collect();
        let counts = load_published_product_counts(&child_ids).await?;
        let sub_categories: Vec<SubCategoryDto> = children
            .into_iter()
            .map(|child| SubCategoryDto {
                product_count: counts.get(&child.id).copied().unwrap_or(0),
                id: child.id,
                slug: child.slug,
                name: child.name.resolve(locale).to_owned(),
                tagline: child.tagline.resolve(locale).to_owned(),
                is_comparable: child.is_comparable,
            })
            .collect();

        return Ok(inertia::render(
            "Categories/Show",
            props! {
                category => category_dto,
                parent => parent,
                isHub => true,
                subCategories => sub_categories,
                filterDefinitions => Vec::<FilterDefinitionDto>::new(),
                brands => Vec::<BrandDto>::new(),
                products => empty_paginator_json(),
                activeFilters => BTreeMap::<String, String>::new(),
                featuredComparisons => featured_comparisons,
                relatedPosts => related_posts,
            },
        ));
    }

    let filterable_defs = SpecDefinition::query()
        .filter(SpecDefinition::category_id.eq(category.id) & SpecDefinition::is_filterable.eq(true))
        .order_by(SpecDefinition::sort_order)
        .order_by(SpecDefinition::id)
        .get()
        .await?;

    let def_by_key: HashMap<&str, &SpecDefinition> = filterable_defs
        .iter()
        .filter(|def| is_safe_spec_key(&def.key))
        .map(|def| (def.key.as_str(), def))
        .collect();

    let raw_params: Vec<(String, String)> = request
        .uri()
        .query()
        .map(|query| {
            url::form_urlencoded::parse(query.as_bytes())
                .map(|(k, v)| (k.into_owned(), v.into_owned()))
                .collect()
        })
        .unwrap_or_default();

    let mut active_filters = BTreeMap::new();
    let mut query = Product::query()
        .filter(Product::category_id.eq(category.id) & Product::status.eq(ProductStatus::Published))
        .with((
            Product::brand,
            Product::category,
            Product::variants.with(ProductVariant::regional_prices),
            Product::images,
        ));

    let mut q_term: Option<String> = None;
    let mut brand_slugs: Vec<String> = Vec::new();
    let mut sort = "newest".to_owned();

    for (key, raw_value) in &raw_params {
        let value = raw_value.trim();
        if value.is_empty() {
            continue;
        }

        match key.as_str() {
            "q" => {
                q_term = Some(value.to_owned());
                active_filters.insert("q".to_owned(), value.to_owned());
            }
            "brand" => {
                let slugs: Vec<String> = value
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect();
                if !slugs.is_empty() {
                    active_filters.insert("brand".to_owned(), slugs.join(","));
                    brand_slugs.extend(slugs);
                }
            }
            "sort" => {
                sort = match value {
                    "score_desc" | "price_asc" | "price_desc" | "completeness_desc" | "name_asc" | "newest" => {
                        active_filters.insert("sort".to_owned(), value.to_owned());
                        value.to_owned()
                    }
                    _ => "newest".to_owned(),
                };
            }
            _ => {
                if let Some(inner) = key.strip_prefix("filter[").and_then(|s| s.strip_suffix(']')) {
                    if let Some(def) = def_by_key.get(inner) {
                        if let Some(condition) = build_spec_filter_condition(def, value) {
                            query = query.filter(condition);
                            active_filters.insert(key.clone(), value.to_owned());
                        }
                    } else if let Some(spec_key) = inner.strip_suffix("_min") {
                        if let Some(def) = def_by_key.get(spec_key)
                            && matches!(def.data_type, SpecDataType::Number | SpecDataType::Integer)
                            && let Ok(min_val) = value.parse::<f64>()
                            && min_val.is_finite()
                        {
                            let json_path = format!("$.{}", def.key);
                            query = query.filter(db::raw!(
                                "CAST(json_extract(base_specs, {json_path}) AS REAL) >= {min_val}"
                            ));
                            active_filters.insert(key.clone(), value.to_owned());
                        }
                    } else if let Some(spec_key) = inner.strip_suffix("_max")
                        && let Some(def) = def_by_key.get(spec_key)
                        && matches!(def.data_type, SpecDataType::Number | SpecDataType::Integer)
                        && let Ok(max_val) = value.parse::<f64>()
                        && max_val.is_finite()
                    {
                        let json_path = format!("$.{}", def.key);
                        query = query.filter(db::raw!(
                            "CAST(json_extract(base_specs, {json_path}) AS REAL) <= {max_val}"
                        ));
                        active_filters.insert(key.clone(), value.to_owned());
                    }
                }
            }
        }
    }

    if let Some(term) = q_term {
        query = query.filter(Product::name.contains(&term) | Product::model_code.contains(&term));
    }

    if !brand_slugs.is_empty() {
        let brand_ids: Vec<u64> = Brand::query()
            .filter(Brand::slug.is_in(&brand_slugs))
            .pluck(Brand::id)
            .await?;
        query = query.filter(Product::brand_id.is_in(brand_ids));
    }

    query = match sort.as_str() {
        "score_desc" => query
            .order_by(db::raw!("COALESCE(CAST(json_extract(computed_scores, '$.overall') AS REAL), -1.0)").desc())
            .order_by(Product::id.asc()),
        "completeness_desc" => query
            .order_by(Product::data_completeness.desc())
            .order_by(Product::id.asc()),
        "name_asc" => query.order_by(Product::name.asc()).order_by(Product::id.asc()),
        "price_asc" => {
            let default_price = db::table("product_variants")
                .select(["base_price_usd_cents"])
                .filter(
                    col("product_variants.product_id").eq(col("products.id"))
                        & col("product_variants.is_default").eq(true),
                )
                .limit(1);
            query.order_by(default_price.asc()).order_by(Product::id.asc())
        }
        "price_desc" => {
            let default_price = db::table("product_variants")
                .select(["base_price_usd_cents"])
                .filter(
                    col("product_variants.product_id").eq(col("products.id"))
                        & col("product_variants.is_default").eq(true),
                )
                .limit(1);
            query.order_by(default_price.desc()).order_by(Product::id.asc())
        }
        _ => query.order_by(Product::created_at.desc()).order_by(Product::id.desc()),
    };

    let paginator = query.paginate(PRODUCTS_PER_PAGE).await?.with_query_string();
    let mut image_map = resolve_primary_image_urls(paginator.items(), locale).await;
    let products = paginator.map(|product| {
        let image = image_map.remove(&product.id);
        product_summary_dto(&product, image, &rates, locale, prefs.currency)
    });

    let (filter_definitions, brands) = load_category_facets(category.id, &filterable_defs, locale).await?;

    Ok(inertia::render(
        "Categories/Show",
        props! {
            category => category_dto,
            parent => parent,
            isHub => false,
            subCategories => Vec::<SubCategoryDto>::new(),
            filterDefinitions => filter_definitions,
            brands => brands,
            products => products,
            activeFilters => active_filters,
            featuredComparisons => featured_comparisons,
            relatedPosts => related_posts,
        },
    ))
}

fn is_safe_spec_key(key: &str) -> bool {
    !key.is_empty() && key.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn build_spec_filter_condition(def: &SpecDefinition, value: &str) -> Option<db::Condition> {
    let json_path = format!("$.{}", def.key);

    match def.data_type {
        SpecDataType::Integer => {
            let number = value.parse::<i64>().ok()?;
            Some(db::raw!("json_extract(base_specs, {json_path}) = {number}").into())
        }
        SpecDataType::Number => {
            let number = value.parse::<f64>().ok().filter(|n| n.is_finite())?;
            Some(db::raw!("CAST(json_extract(base_specs, {json_path}) AS REAL) = {number}").into())
        }
        SpecDataType::Boolean => {
            let flag = match value.to_ascii_lowercase().as_str() {
                "true" | "1" => 1_i64,
                "false" | "0" => 0_i64,
                _ => return None,
            };
            Some(db::raw!("json_extract(base_specs, {json_path}) = {flag}").into())
        }
        SpecDataType::Enum | SpecDataType::String => {
            Some(db::raw!("json_extract(base_specs, {json_path}) = {value}").into())
        }
        SpecDataType::MultiEnum => {
            Some(db::raw!("EXISTS (SELECT 1 FROM json_each(base_specs, {json_path}) WHERE value = {value})").into())
        }
    }
}

async fn load_category_facets(
    category_id: u64,
    filterable_defs: &[SpecDefinition],
    locale: Locale,
) -> laravel::Result<(Vec<FilterDefinitionDto>, Vec<BrandDto>)> {
    let published = Product::query()
        .filter(Product::category_id.eq(category_id) & Product::status.eq(ProductStatus::Published))
        .with(Product::brand)
        .get()
        .await?;

    let mut brands_with_counts: HashMap<String, (u64, BrandDto)> = HashMap::new();
    for product in &published {
        brands_with_counts
            .entry(product.brand.slug.clone())
            .and_modify(|(count, _)| *count += 1)
            .or_insert_with(|| (1, brand_dto(&product.brand)));
    }
    let mut sorted_brands: Vec<(u64, BrandDto)> = brands_with_counts.into_values().collect();
    sorted_brands.sort_by(|(count_a, a), (count_b, b)| {
        count_b
            .cmp(count_a)
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
            .then_with(|| a.slug.cmp(&b.slug))
    });
    let brands: Vec<BrandDto> = sorted_brands.into_iter().map(|(_, dto)| dto).collect();

    let mut facets = Vec::with_capacity(filterable_defs.len());
    for def in filterable_defs {
        let mut option_counts: HashMap<String, u64> = HashMap::new();
        let mut min_value: Option<f64> = None;
        let mut max_value: Option<f64> = None;

        for product in &published {
            let Some(val) = product.base_specs.get(&def.key).filter(|v| !v.is_null()) else {
                continue;
            };
            match def.data_type {
                SpecDataType::Number | SpecDataType::Integer => {
                    if let Some(num) = val.as_f64().filter(|n| n.is_finite()) {
                        min_value = Some(min_value.map_or(num, |lo| lo.min(num)));
                        max_value = Some(max_value.map_or(num, |hi| hi.max(num)));
                    }
                }
                SpecDataType::Enum | SpecDataType::String => {
                    if let Some(text) = val.as_str().filter(|s| !s.is_empty()) {
                        *option_counts.entry(text.to_owned()).or_insert(0) += 1;
                    }
                }
                SpecDataType::MultiEnum => {
                    if let Some(items) = val.as_array() {
                        for item in items.iter().filter_map(Value::as_str) {
                            if !item.is_empty() {
                                *option_counts.entry(item.to_owned()).or_insert(0) += 1;
                            }
                        }
                    }
                }
                SpecDataType::Boolean => {
                    option_counts.entry("true".to_owned()).or_insert(0);
                    option_counts.entry("false".to_owned()).or_insert(0);
                }
            }
        }

        let is_numeric = matches!(def.data_type, SpecDataType::Number | SpecDataType::Integer);
        if is_numeric && min_value.is_none() && max_value.is_none() {
            continue;
        }
        if !is_numeric && option_counts.is_empty() {
            continue;
        }

        let mut sorted_options: Vec<(String, u64)> = option_counts.into_iter().collect();
        sorted_options
            .sort_by(|(opt_a, count_a), (opt_b, count_b)| count_b.cmp(count_a).then_with(|| opt_a.cmp(opt_b)));
        let options: Vec<String> = sorted_options.into_iter().map(|(opt, _)| opt).collect();

        facets.push(FilterDefinitionDto {
            id: def.id,
            key: def.key.clone(),
            label: def.label.resolve(locale).to_owned(),
            tooltip: def.tooltip.resolve(locale).to_owned(),
            data_type: def.data_type,
            unit: def.unit.clone(),
            options,
            min_value,
            max_value,
        });
    }

    Ok((facets, brands))
}
