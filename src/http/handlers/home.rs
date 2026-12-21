use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::localization::{ResolvedPreferences, resolve_from_request};
use crate::config::picapare::Picapare;
use crate::models::Locale;

pub async fn redirect_locale(request: Request) -> Redirect {
    let prefs = request.extension::<ResolvedPreferences>().copied().unwrap_or_else(|| {
        let app_config = laravel::config();
        let config = app_config.section::<Picapare>();
        resolve_from_request(&request, config)
    });

    Redirect::to(format!("/{}", prefs.locale.as_str()))
}

pub async fn show(Params(locale): Params<String>) -> laravel::Result<Page> {
    let _locale = Locale::from_str_opt(&locale).or_abort(404)?;

    Ok(inertia::render(
        "Welcome",
        props! { laravelVersion => laravel::VERSION },
    ))
}
