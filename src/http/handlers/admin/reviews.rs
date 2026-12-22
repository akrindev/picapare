use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::actions::reviews::{ReviewInput, UpdateReviewByIdInput, delete_review, update_review, upsert_review};
use crate::http::handlers::admin::{LocalizedTextInput, clean_opt, error_on_field, products};
use crate::models::{AdminPolicy, Product, ProductReview};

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
