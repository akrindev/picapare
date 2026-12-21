use laravel::inertia;
use laravel::model::update as update_model;
use laravel::prelude::*;

use crate::actions::reviews::{ReviewInput, delete_review, parse_review_url, upsert_review};
use crate::http::handlers::admin::{LocalizedTextInput, clean_opt, error_on_field, invalid_field, products};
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
    #[validate(max_length(160))]
    pub creator_name: Option<String>,
    #[validate(url("http", "https"), max_length(2048))]
    pub thumbnail_url: Option<String>,
    #[validate(max_length(16))]
    pub locale: Option<String>,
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
    mut review: ProductReview,
    Valid(form): Valid<UpdateReviewInput>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(review.product_id == product.id, 404)?;

    let next_url = clean_opt(form.url).unwrap_or_else(|| review.url.clone());
    let next_title = clean_opt(form.title).unwrap_or_else(|| review.title.clone());
    let parsed = parse_review_url(&next_url).map_err(|err| error_on_field("url", err))?;

    if parsed.canonical_url != review.canonical_url {
        let duplicate = ProductReview::query()
            .filter(
                ProductReview::product_id.eq(product.id)
                    & ProductReview::canonical_url.eq(&parsed.canonical_url)
                    & ProductReview::id.ne(review.id),
            )
            .exists()
            .await?;
        if duplicate {
            return Err(invalid_field(
                "url",
                "Another review with this canonical URL already exists for this product.",
            ));
        }
    }

    let next_thumbnail = clean_opt(form.thumbnail_url)
        .or(review.thumbnail_url.clone())
        .or(parsed.thumbnail_url);
    let next_creator = clean_opt(form.creator_name).or(review.creator_name.clone());
    let next_locale = clean_opt(form.locale).or(review.locale.clone());
    let next_verdict = form
        .verdict_summary
        .map(Into::into)
        .unwrap_or(review.verdict_summary.clone());
    let next_sort = form.sort_order.unwrap_or(review.sort_order);

    update_model!(review {
        platform: parsed.platform,
        url: next_url,
        canonical_url: parsed.canonical_url,
        embed_id: parsed.embed_id,
        title: next_title,
        creator_name: next_creator,
        thumbnail_url: next_thumbnail,
        locale: next_locale,
        verdict_summary: next_verdict,
        sort_order: next_sort,
    })
    .await?;

    inertia::flash("toast", "Review updated.")?;

    Ok(redirect!(products::edit, &product))
}

pub async fn destroy(product: Product, review: ProductReview) -> laravel::Result<Redirect> {
    laravel::abort_unless(review.product_id == product.id, 404)?;

    delete_review(review.id).await?;
    inertia::flash("toast", "Review deleted.")?;

    Ok(redirect!(products::edit, &product))
}
