use laravel::head::{self, Head, OgImage, OgType, schema};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::catalog::{
    active_scores_for, benchmark_dtos, brand_dto, build_gallery, build_product_summaries, build_spec_groups,
    category_ref, overall_score, review_dtos, select_active_variant, sorted_variants, variant_detail_dto,
};
use crate::actions::exchange_rates::load_rate_map;
use crate::actions::localization::{ResolvedPreferences, resolve_from_request};
use crate::actions::site_settings::SiteSettings;
use crate::actions::variants::effective_specs;
use crate::config::picapare::Picapare;
use crate::models::{Category, Locale, Product, ProductStatus, ProductVariant, SpecDefinition, SpecGroup};

#[laravel::query]
pub struct ProductShowQuery {
    pub variant: Option<String>,
}

pub async fn show(
    Params((locale, product_slug)): Params<(Locale, String)>,
    Query(query): Query<ProductShowQuery>,
    request: Request,
) -> laravel::Result<Page> {
    let prefs = request.extension::<ResolvedPreferences>().copied().unwrap_or_else(|| {
        let app_config = laravel::config();
        let config = app_config.section::<Picapare>();
        resolve_from_request(&request, config)
    });
    let rates = load_rate_map().await?;

    let product = Product::query()
        .filter(Product::slug.eq(&product_slug) & Product::status.eq(ProductStatus::Published))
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

    let parent_category = match product.category.parent_id {
        Some(parent_id) => Category::find(parent_id).await?.map(|cat| category_ref(&cat, locale)),
        None => None,
    };

    let active_variant_model = select_active_variant(&product.variants, query.variant.as_deref());
    let active_variant_id = active_variant_model.map(|variant| variant.id);
    let active_specs = match active_variant_model {
        Some(variant) => effective_specs(&product.base_specs, &variant.spec_overrides),
        None => product.base_specs.clone(),
    };
    let active_overrides = active_variant_model.map(|variant| &variant.spec_overrides);
    let active_scores = active_scores_for(&product, active_variant_model);

    let variants: Vec<_> = sorted_variants(&product.variants)
        .into_iter()
        .map(|variant| variant_detail_dto(&product, variant, &rates, prefs.currency))
        .collect();
    let active_variant =
        active_variant_model.map(|variant| variant_detail_dto(&product, variant, &rates, prefs.currency));

    let gallery = build_gallery(&product.images, active_variant_id, locale).await;
    let primary_image = gallery.first().cloned();
    let summary = product.summary.resolve(locale);
    let title = if product
        .name
        .to_lowercase()
        .starts_with(&product.brand.name.to_lowercase())
    {
        product.name.clone()
    } else {
        format!("{} {}", product.brand.name, product.name)
    };
    let mut metadata = Head::new().title(title).og_type(OgType::Other("product".to_owned()));
    if let Some(url) = primary_image.as_ref().and_then(|image| image.url.as_deref()) {
        metadata = metadata.og_image(OgImage::new(url).alt(&product.name));
    }
    if !summary.is_empty() {
        metadata = metadata.description(summary);
    }
    // Google requires offers, review, or aggregateRating on a Product snippet.
    // Picapare has no ratings, so only priced variants may emit Product schema;
    // an unknown price is not a price of zero and must not be invented.
    if request.extension::<SiteSettings>().is_some_and(|s| s.structured_data)
        && let Some(price) = active_variant
            .as_ref()
            .map(|variant| &variant.price)
            .filter(|price| price.amount_minor > 0)
    {
        let decimals = usize::from(price.currency.minor_decimals());
        let divisor = 10_i64.pow(price.currency.minor_decimals().into());
        let amount = if decimals == 0 {
            price.amount_minor.to_string()
        } else {
            format!(
                "{}.{:0width$}",
                price.amount_minor / divisor,
                price.amount_minor % divisor,
                width = decimals
            )
        };
        let mut item = schema::Product::new()
            .name(&product.name)
            .brand(schema::Brand::new().name(&product.brand.name))
            .offers(schema::Offer::new().price(amount).currency(price.currency.as_str()));
        if !summary.is_empty() {
            item = item.description(summary);
        }
        if let Some(url) = primary_image.as_ref().and_then(|image| image.url.as_deref()) {
            item = item.image(url);
        }
        metadata = metadata.schema(item);
    }
    head::merge(metadata);

    let groups = SpecGroup::query()
        .filter(SpecGroup::category_id.eq(product.category_id))
        .order_by(SpecGroup::sort_order)
        .order_by(SpecGroup::id)
        .get()
        .await?;
    let definitions = SpecDefinition::query()
        .filter(SpecDefinition::category_id.eq(product.category_id))
        .order_by(SpecDefinition::sort_order)
        .order_by(SpecDefinition::id)
        .get()
        .await?;
    let spec_groups = build_spec_groups(
        &groups,
        &definitions,
        Some(&active_specs),
        Some(&product.spec_provenance),
        active_overrides,
        locale,
    );

    let reviews = review_dtos(&product.reviews, locale);
    let benchmarks = benchmark_dtos(&product.benchmarks, active_variant_id);

    let rival_candidates = Product::query()
        .filter(
            Product::category_id.eq(product.category_id)
                & Product::status.eq(ProductStatus::Published)
                & Product::id.ne(product.id),
        )
        .with((
            Product::brand,
            Product::category,
            Product::variants.with(ProductVariant::regional_prices),
            Product::images,
        ))
        .order_by(Product::data_completeness.desc())
        .order_by(Product::id.asc())
        .limit(24)
        .get()
        .await?;

    let target_score = overall_score(&active_scores);
    let target_price = active_variant_model.map(|variant| variant.base_price_usd_cents);
    let mut ranked_rivals = rival_candidates;
    ranked_rivals.sort_by(|a, b| {
        let key_a = rival_distance(a, target_score, target_price);
        let key_b = rival_distance(b, target_score, target_price);
        key_a
            .partial_cmp(&key_b)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.id.cmp(&b.id))
    });
    ranked_rivals.truncate(4);
    let rivals = build_product_summaries(&ranked_rivals, &rates, locale, prefs.currency).await;

    let product_dto = json!({
        "id": product.id,
        "slug": product.slug,
        "name": product.name,
        "modelCode": product.model_code,
        "gtin": product.gtin,
        "summary": product.summary.resolve(locale),
        "releaseDate": product.release_date.map(|d| d.to_string()),
        "dataCompleteness": product.data_completeness,
        "specProvenance": product.spec_provenance,
        "overallScore": overall_score(&active_scores),
    });

    Ok(inertia::render(
        "Products/Show",
        props! {
            product => product_dto,
            brand => brand_dto(&product.brand),
            category => category_ref(&product.category, locale),
            parentCategory => parent_category,
            gallery => gallery,
            primaryImage => primary_image,
            variants => variants,
            activeVariant => active_variant,
            effectiveSpecs => active_specs,
            specGroups => spec_groups,
            reviews => reviews,
            benchmarks => benchmarks,
            rivals => rivals,
            scoringPresets => product.category.scoring_presets.clone(),
            activeScores => active_scores,
        },
    ))
}

fn rival_distance(candidate: &Product, target_score: Option<f64>, target_price: Option<i64>) -> (u8, f64) {
    let candidate_variant = select_active_variant(&candidate.variants, None);
    let candidate_score = overall_score(&active_scores_for(candidate, candidate_variant));

    if let (Some(t), Some(c)) = (target_score, candidate_score) {
        return (0, (t - c).abs());
    }

    if let (Some(tp), Some(variant)) = (target_price, candidate_variant) {
        return (1, (tp - variant.base_price_usd_cents).unsigned_abs() as f64);
    }

    (2, 0.0)
}
