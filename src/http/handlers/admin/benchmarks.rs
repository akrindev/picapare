use laravel::inertia;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::Sometimes;

use crate::actions::products::{BenchmarkInput, UpdateBenchmarkByIdInput, update_benchmark, upsert_benchmark};
use crate::http::handlers::admin::{clean_opt, error_on_field, products};
use crate::models::{AdminPolicy, Product, ProductBenchmark};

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
    #[serde(default)]
    pub variant_slug: Sometimes<Option<String>>,
    #[validate(max_length(120))]
    pub suite: Option<String>,
    #[validate(max_length(120))]
    pub metric: Option<String>,
    pub score: Option<f64>,
    #[serde(default)]
    pub unit: Sometimes<Option<String>>,
    #[validate(max_length(120))]
    pub source: Option<String>,
    #[serde(default)]
    pub tested_at: Sometimes<Option<Timestamp>>,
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
    benchmark: ProductBenchmark,
    Valid(form): Valid<UpdateBenchmarkInput>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(benchmark.product_id == product.id, 404)?;

    let variant_slug = match form.variant_slug {
        Sometimes::Missing => None,
        Sometimes::Present(value) => Some(clean_opt(value)),
    };
    let unit = match form.unit {
        Sometimes::Missing => None,
        Sometimes::Present(value) => Some(clean_opt(value)),
    };
    let tested_at = match form.tested_at {
        Sometimes::Missing => None,
        Sometimes::Present(value) => Some(value),
    };

    update_benchmark(
        product.id,
        benchmark.id,
        UpdateBenchmarkByIdInput {
            variant_slug,
            suite: clean_opt(form.suite),
            metric: clean_opt(form.metric),
            score: form.score,
            unit,
            source: clean_opt(form.source),
            tested_at,
        },
    )
    .await
    .map_err(|err| error_on_field("score", err))?;

    inertia::flash("toast", "Benchmark updated.")?;

    Ok(redirect!(products::edit, &product))
}

pub async fn destroy(product: Product, benchmark: ProductBenchmark) -> laravel::Result<Redirect> {
    laravel::abort_unless(benchmark.product_id == product.id, 404)?;

    benchmark.delete().await?;
    inertia::flash("toast", "Benchmark deleted.")?;

    Ok(redirect!(products::edit, &product))
}
