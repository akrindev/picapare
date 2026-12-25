use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{LocalizedTextInput, clean_opt};
use crate::actions::site_settings::{self, SiteSettings};
use crate::models::AdminPolicy;

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct SettingsInput {
    pub ga_enabled: bool,
    pub ga_id: Option<String>,
    pub pixel_enabled: bool,
    pub pixel_id: Option<String>,
    pub verification: Option<String>,
    pub description: LocalizedTextInput,
    pub structured_data: bool,
}

pub async fn edit() -> laravel::Result<Page> {
    let settings = site_settings::load().await?;
    Ok(inertia::render("Admin/Settings", props! { settings }))
}

pub async fn update(Valid(input): Valid<SettingsInput>) -> laravel::Result<Redirect> {
    site_settings::save(SiteSettings {
        ga_enabled: input.ga_enabled,
        ga_id: clean_opt(input.ga_id),
        pixel_enabled: input.pixel_enabled,
        pixel_id: clean_opt(input.pixel_id),
        verification: clean_opt(input.verification),
        description: input.description.into_localized(),
        structured_data: input.structured_data,
    })
    .await?;
    inertia::flash("toast", "Analytics and search settings saved.")?;
    Ok(redirect!(edit))
}
