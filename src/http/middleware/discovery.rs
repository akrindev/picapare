use laravel::head::{self, Head, OgType, Robots, TwitterCard};
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::actions::localization::url_locale_segment;
use crate::actions::site_settings;
use crate::models::Locale;

#[middleware]
pub async fn public_settings(mut request: Request, next: Next) -> laravel::Result<Response> {
    if request.path() == "/admin" || request.path().starts_with("/admin/") {
        head::merge(Head::new().robots([Robots::NoIndex, Robots::NoFollow]));
        return Ok(next.run(request).await);
    }
    let Some(locale) = url_locale_segment(request.path()).and_then(Locale::from_str_opt) else {
        return Ok(next.run(request).await);
    };
    let settings = site_settings::load().await?;
    let config = laravel::config();
    let origin = config.app.url.trim_end_matches('/');
    let path = request.path().trim_end_matches('/');
    let suffix = path
        .trim_start_matches('/')
        .split_once('/')
        .map_or(String::new(), |(_, path)| format!("/{path}"));
    let mut metadata = Head::new()
        .title_template("%s — PICAPARE")
        .canonical_url(format!("{origin}{path}"))
        .og_type(OgType::Website)
        .og_site_name("PICAPARE")
        .twitter_card(TwitterCard::SummaryLargeImage);
    for language in Locale::ALL {
        let code = language.as_str();
        metadata = metadata.alternate(code, format!("{origin}/{code}{suffix}"));
    }
    metadata = metadata.alternate("x-default", format!("{origin}/en{suffix}"));
    let description = settings.description.resolve(locale);
    if !description.is_empty() {
        metadata = metadata.description(description);
    }
    if let Some(token) = &settings.verification {
        metadata = metadata.meta("google-site-verification", token);
    }
    head::merge(metadata);
    request.extensions_mut().insert(settings);
    Ok(next.run(request).await)
}
