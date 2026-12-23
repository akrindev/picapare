pub mod admin_and_fx;
pub mod blog_and_featured;
pub mod catalog;
pub mod categories_and_specs;

use laravel::db::seeder;

pub use admin_and_fx::admin_and_fx;
pub use blog_and_featured::blog_and_featured;
pub use catalog::catalog;
pub use categories_and_specs::categories_and_specs;

use crate::models::LocalizedText;

pub(crate) fn loc(en: &str, id: &str, ja: &str, ar: &str) -> LocalizedText {
    LocalizedText {
        en: Some(en.to_owned()),
        id: Some(id.to_owned()),
        ja: Some(ja.to_owned()),
        ar: Some(ar.to_owned()),
    }
}

/// Seed baseline admin, FX rates, MVP taxonomy, real product catalog, featured comparisons, and blog.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    admin_and_fx().await?;
    categories_and_specs().await?;
    catalog().await?;
    blog_and_featured().await?;

    Ok(())
}
