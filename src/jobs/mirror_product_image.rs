use laravel::queue::{Queueable, job};

use crate::actions::media::{HttpClient, mirror_from_url};
use crate::config::picapare::Picapare;
use crate::models::{LocalizedText, Product};

#[derive(Clone, Debug, Queueable)]
pub struct MirrorProductImageJob {
    pub product_id: u64,
    pub variant_id: Option<u64>,
    pub source_url: String,
    #[serde(default)]
    pub alt_text: LocalizedText,
    #[serde(default)]
    pub is_primary: bool,
    #[serde(default)]
    pub sort_order: i32,
}

#[job]
impl MirrorProductImageJob {
    pub async fn handle(self) -> laravel::Result<()> {
        let product = Product::find_or_fail(self.product_id).await?;
        let app_config = laravel::config();
        let disk = &app_config.section::<Picapare>().media_disk;

        mirror_from_url(
            &product,
            self.variant_id,
            &self.source_url,
            self.alt_text,
            self.is_primary,
            self.sort_order,
            &HttpClient::new(),
            disk,
        )
        .await?;

        Ok(())
    }
}
