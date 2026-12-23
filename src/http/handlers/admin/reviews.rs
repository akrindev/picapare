use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::json;

use crate::actions::review_search::{HttpClient, ReviewSearchConfigError, ReviewSearchQuery, search_reviews};
use crate::actions::reviews::{ReviewInput, UpdateReviewByIdInput, delete_review, update_review, upsert_review};
use crate::config::picapare::Picapare;
use crate::http::handlers::admin::{LocalizedTextInput, clean_opt, error_on_field, products};
use crate::models::{AdminPolicy, Product, ProductReview, ReviewPlatform};

#[laravel::query]
pub struct SearchReviewsQuery {
    #[default]
    #[validate(max_length(200))]
    pub q: String,
    pub platform: Option<ReviewPlatform>,
    #[validate(max_length(16))]
    pub locale: Option<String>,
    #[default = 10]
    #[validate(min_value(1), max_value(25))]
    pub limit: usize,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct StoreReviewInput {
    #[validate(required, url("http", "https"), max_length(2048))]
    pub url: String,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(160))]
    pub creator_name: Option<String>,
    #[validate(url("http", "https"), max_length(2048))]
    pub thumbnail_url: Option<String>,
    #[validate(max_length(16))]
    pub locale: Option<String>,
    #[serde(default)]
    pub verdict_summary: LocalizedTextInput,
    #[serde(default)]
    pub sort_order: i32,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct UpdateReviewInput {
    #[validate(url("http", "https"), max_length(2048))]
    pub url: Option<String>,
    #[validate(max_length(255))]
    pub title: Option<String>,
    #[serde(default)]
    pub creator_name: Sometimes<Option<String>>,
    #[serde(default)]
    pub thumbnail_url: Sometimes<Option<String>>,
    #[serde(default)]
    pub locale: Sometimes<Option<String>>,
    pub verdict_summary: Option<LocalizedTextInput>,
    pub sort_order: Option<i32>,
}

pub async fn search(product: Product, Query(filters): Query<SearchReviewsQuery>) -> laravel::Result<Response> {
    let query = {
        let trimmed = filters.q.trim();
        if trimmed.is_empty() {
            format!("{} review", product.name)
        } else {
            trimmed.to_owned()
        }
    };

    let app_config = laravel::config();
    let config = app_config.section::<Picapare>();
    let client = HttpClient::new();

    match search_reviews(
        ReviewSearchQuery {
            query,
            platform: filters.platform,
            locale: clean_opt(filters.locale),
            limit: filters.limit,
        },
        &client,
        config,
    )
    .await
    {
        Ok(payload) => Ok(Json(payload).into_response()),
        Err(err) if err.is::<ReviewSearchConfigError>() => Ok((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "message": err.to_string() })),
        )
            .into_response()),
        Err(err) => Err(err),
    }
}

pub async fn store(product: Product, Valid(form): Valid<StoreReviewInput>) -> laravel::Result<Redirect> {
    upsert_review(
        product.id,
        ReviewInput {
            url: form.url,
            title: form.title,
            creator_name: clean_opt(form.creator_name),
            thumbnail_url: clean_opt(form.thumbnail_url),
            locale: clean_opt(form.locale),
            verdict_summary: form.verdict_summary.into_localized(),
            sort_order: form.sort_order,
        },
    )
    .await
    .map_err(|err| error_on_field("url", err))?;

    inertia::flash("toast", "Review saved.")?;

    Ok(redirect!(products::edit, &product))
}

pub async fn update(
    product: Product,
    review: ProductReview,
    Valid(form): Valid<UpdateReviewInput>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(review.product_id == product.id, 404)?;

    let creator_name = match form.creator_name {
        Sometimes::Missing => None,
        Sometimes::Present(value) => Some(clean_opt(value)),
    };
    let thumbnail_url = match form.thumbnail_url {
        Sometimes::Missing => None,
        Sometimes::Present(value) => Some(clean_opt(value)),
    };
    let locale = match form.locale {
        Sometimes::Missing => None,
        Sometimes::Present(value) => Some(clean_opt(value)),
    };

    update_review(
        product.id,
        review.id,
        UpdateReviewByIdInput {
            url: clean_opt(form.url),
            title: clean_opt(form.title),
            creator_name,
            thumbnail_url,
            locale,
            verdict_summary: form.verdict_summary.map(Into::into),
            sort_order: form.sort_order,
        },
    )
    .await
    .map_err(|err| error_on_field("url", err))?;

    inertia::flash("toast", "Review updated.")?;

    Ok(redirect!(products::edit, &product))
}

pub async fn destroy(product: Product, review: ProductReview) -> laravel::Result<Redirect> {
    laravel::abort_unless(review.product_id == product.id, 404)?;

    delete_review(review.id).await?;
    inertia::flash("toast", "Review deleted.")?;

    Ok(redirect!(products::edit, &product))
}
