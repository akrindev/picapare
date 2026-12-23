use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::update as update_model;
use laravel::prelude::*;

use crate::actions::media::{
    HttpClient, delete_image, fetch_and_compress_image, reorder_images, set_primary_image,
    store_compressed_product_image, store_product_image_bytes,
};
use crate::config::picapare::Picapare;
use crate::http::handlers::admin::{LocalizedTextInput, clean_opt, error_on_field, invalid_field, products};
use crate::models::{AdminPolicy, Product, ProductImage};

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct StoreImageInput {
    #[validate(image, max_kilobytes(5120))]
    pub file: Option<UploadedFile>,
    #[validate(url("https"), max_length(2048))]
    pub source_url: Option<String>,
    pub variant_id: Option<u64>,
    #[serde(default)]
    pub alt_text: LocalizedTextInput,
    #[serde(default)]
    pub is_primary: bool,
    #[serde(default)]
    pub sort_order: i32,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct UpdateImagesInput {
    #[serde(default)]
    pub image_ids: Vec<u64>,
    pub primary_image_id: Option<u64>,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct UpdateImageItemInput {
    pub alt_text: Option<LocalizedTextInput>,
    pub is_primary: Option<bool>,
    pub sort_order: Option<i32>,
}

pub async fn store(product: Product, Valid(form): Valid<StoreImageInput>) -> laravel::Result<Redirect> {
    let disk = laravel::config().section::<Picapare>().media_disk.clone();
    let source_url = clean_opt(form.source_url);
    let alt_text = form.alt_text.into_localized();

    match (form.file, source_url) {
        (Some(upload), None) => {
            let bytes = upload.bytes().await?;
            store_product_image_bytes(
                &product,
                form.variant_id,
                &bytes,
                None,
                alt_text,
                form.is_primary,
                form.sort_order,
                &disk,
            )
            .await
            .map_err(|err| error_on_field("file", err))?;
        }
        (None, Some(url)) => {
            // Fetch and compress outside any DB transaction to avoid holding SQLite write locks.
            let client = HttpClient::new();
            let compressed = fetch_and_compress_image(&url, &client)
                .await
                .map_err(|err| error_on_field("source_url", err))?;
            store_compressed_product_image(
                &product,
                form.variant_id,
                &compressed,
                Some(&url),
                alt_text,
                form.is_primary,
                form.sort_order,
                &disk,
            )
            .await
            .map_err(|err| error_on_field("source_url", err))?;
        }
        (Some(_), Some(_)) => {
            return Err(invalid_field(
                "file",
                "Provide either an uploaded file or a source URL, not both.",
            ));
        }
        (None, None) => {
            return Err(invalid_field(
                "file",
                "Provide an uploaded image file or an https:// source URL.",
            ));
        }
    }

    inertia::flash("toast", "Image added.")?;

    Ok(redirect!(products::edit, &product))
}

pub async fn update(product: Product, Valid(form): Valid<UpdateImagesInput>) -> laravel::Result<Redirect> {
    if form.image_ids.is_empty() && form.primary_image_id.is_none() {
        return Err(invalid_field(
            "image_ids",
            "Provide image_ids to reorder or primary_image_id to set primary.",
        ));
    }

    if !form.image_ids.is_empty() {
        reorder_images(&product, &form.image_ids)
            .await
            .map_err(|err| error_on_field("image_ids", err))?;
    }

    if let Some(primary_id) = form.primary_image_id {
        let belongs = ProductImage::query()
            .filter(ProductImage::id.eq(primary_id) & ProductImage::product_id.eq(product.id))
            .exists()
            .await?;
        laravel::abort_unless(belongs, 404)?;

        set_primary_image(primary_id)
            .await
            .map_err(|err| error_on_field("primary_image_id", err))?;
    }

    inertia::flash("toast", "Images updated.")?;

    Ok(redirect!(products::edit, &product))
}

pub async fn update_item(
    product: Product,
    mut image: ProductImage,
    Valid(form): Valid<UpdateImageItemInput>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(image.product_id == product.id, 404)?;

    if form.is_primary == Some(true) {
        image = set_primary_image(image.id)
            .await
            .map_err(|err| error_on_field("is_primary", err))?;
    }

    let next_alt = form.alt_text.map(Into::into).unwrap_or(image.alt_text.clone());
    let next_sort = form.sort_order.unwrap_or(image.sort_order);

    if form.is_primary == Some(false) {
        update_model!(image {
            alt_text: next_alt,
            sort_order: next_sort,
            is_primary: false,
        })
        .await?;
    } else {
        update_model!(image {
            alt_text: next_alt,
            sort_order: next_sort,
        })
        .await?;
    }

    inertia::flash("toast", "Image updated.")?;

    Ok(redirect!(products::edit, &product))
}

pub async fn destroy(product: Product, image: ProductImage) -> laravel::Result<Redirect> {
    laravel::abort_unless(image.product_id == product.id, 404)?;

    delete_image(image.id)
        .await
        .map_err(|err| error_on_field("images", err))?;

    inertia::flash("toast", "Image deleted.")?;

    Ok(redirect!(products::edit, &product))
}
