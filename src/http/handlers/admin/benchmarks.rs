use laravel::inertia;
use laravel::model::update as update_model;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::actions::products::{BenchmarkInput, upsert_benchmark};
use crate::http::handlers::admin::{clean_opt, error_on_field, invalid_field, products};
use crate::models::{AdminPolicy, Product, ProductBenchmark, ProductVariant};

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct StoreBenchmarkInput {
    pub variant_slug: Option<String>,
    #[validate(required, max_length(120))]
    pub suite: String,
    #[validate(required, max_length(120))]
    pub metric: String,
    pub score: f64,
    #[validate(max_length(32))]
    pub unit: Option<String>,
    #[validate(required, max_length(120))]
    pub source: String,
    pub tested_at: Option<Timestamp>,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct UpdateBenchmarkInput {
    pub variant_slug: Option<String>,
    #[validate(max_length(120))]
    pub suite: Option<String>,
    #[validate(max_length(120))]
    pub metric: Option<String>,
    pub score: Option<f64>,
    #[validate(max_length(32))]
    pub unit: Option<String>,
    #[validate(max_length(120))]
    pub source: Option<String>,
    pub tested_at: Option<Timestamp>,
}

pub async fn store(product: Product, Valid(form): Valid<StoreBenchmarkInput>) -> laravel::Result<Redirect> {
    upsert_benchmark(
        product.id,
        BenchmarkInput {
            variant_slug: clean_opt(form.variant_slug),
            suite: form.suite,
            metric: form.metric,
            score: form.score,
            unit: clean_opt(form.unit),
            source: form.source,
            tested_at: form.tested_at,
        },
    )
    .await
    .map_err(|err| error_on_field("score", err))?;

    inertia::flash("toast", "Benchmark saved.")?;

    Ok(redirect!(products::edit, &product))
}

pub async fn update(
    product: Product,
    mut benchmark: ProductBenchmark,
    Valid(form): Valid<UpdateBenchmarkInput>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(benchmark.product_id == product.id, 404)?;

    let next_score = form.score.unwrap_or(benchmark.score);
    if !next_score.is_finite() {
        return Err(invalid_field("score", "Benchmark score must be finite."));
    }

    let next_variant_id = match clean_opt(form.variant_slug) {
        Some(variant_slug) => {
            let variant = ProductVariant::query()
                .filter(ProductVariant::product_id.eq(product.id) & ProductVariant::slug.eq(&variant_slug))
                .first()
                .await?
                .ok_or_else(|| invalid_field("variant_slug", format!("Unknown variant `{variant_slug}`.")))?;
            Some(variant.id)
        }
        None => benchmark.variant_id,
    };

    let next_suite = clean_opt(form.suite).unwrap_or_else(|| benchmark.suite.clone());
    let next_metric = clean_opt(form.metric).unwrap_or_else(|| benchmark.metric.clone());
    let next_source = clean_opt(form.source).unwrap_or_else(|| benchmark.source.clone());
    let next_unit = clean_opt(form.unit).or(benchmark.unit.clone());
    let next_tested_at = form.tested_at.or(benchmark.tested_at);

    let key_changed = next_variant_id != benchmark.variant_id
        || next_suite != benchmark.suite
        || next_metric != benchmark.metric
        || next_source != benchmark.source;

    if key_changed {
        let base_query = ProductBenchmark::query()
            .filter(ProductBenchmark::product_id.eq(product.id))
            .filter(ProductBenchmark::suite.eq(&next_suite))
            .filter(ProductBenchmark::metric.eq(&next_metric))
            .filter(ProductBenchmark::source.eq(&next_source))
            .filter(ProductBenchmark::id.ne(benchmark.id));
        let conflict = match next_variant_id {
            Some(vid) => base_query.filter(ProductBenchmark::variant_id.eq(vid)).exists().await?,
            None => {
                base_query
                    .filter(ProductBenchmark::variant_id.is_null())
                    .exists()
                    .await?
            }
        };
        if conflict {
            return Err(invalid_field(
                "metric",
                "Another benchmark already exists for this suite, metric, source, and variant.",
            ));
        }
    }

    update_model!(benchmark {
        variant_id: next_variant_id,
        suite: next_suite,
        metric: next_metric,
        score: next_score,
        unit: next_unit,
        source: next_source,
        tested_at: next_tested_at,
    })
    .await?;

    inertia::flash("toast", "Benchmark updated.")?;

    Ok(redirect!(products::edit, &product))
}

pub async fn destroy(product: Product, benchmark: ProductBenchmark) -> laravel::Result<Redirect> {
    laravel::abort_unless(benchmark.product_id == product.id, 404)?;

    benchmark.delete().await?;
    inertia::flash("toast", "Benchmark deleted.")?;

    Ok(redirect!(products::edit, &product))
}
