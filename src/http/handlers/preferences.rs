use laravel::cookie::{Cookie, SameSite};
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::actions::localization::{CURRENCY_COOKIE, LOCALE_COOKIE};
use crate::models::{Currency, Locale};

#[laravel::input]
pub struct UpdatePreferences {
    pub locale: Option<String>,
    pub currency: Option<String>,
}

pub async fn store(request: Request) -> laravel::Result<Redirect> {
    let input: UpdatePreferences = request.parse()?;
    let mut errors = InvalidInput::new();

    let locale = match input.locale.as_deref() {
        Some(raw) => match Locale::from_str_opt(raw) {
            Some(locale) => Some(locale),
            None => {
                errors.add("locale", "The selected locale is invalid.");
                None
            }
        },
        None => None,
    };

    let currency = match input.currency.as_deref() {
        Some(raw) => match Currency::from_str_opt(raw) {
            Some(currency) => Some(currency),
            None => {
                errors.add("currency", "The selected currency is invalid.");
                None
            }
        },
        None => None,
    };

    if !errors.is_empty() {
        return Err(errors.into());
    }

    let mut redirect = Redirect::back();
    if let Some(locale) = locale {
        redirect = redirect.with_cookie(preference_cookie(LOCALE_COOKIE, locale.as_str()));
    }
    if let Some(currency) = currency {
        redirect = redirect.with_cookie(preference_cookie(CURRENCY_COOKIE, currency.as_str()));
    }

    Ok(redirect)
}

fn preference_cookie(name: &'static str, value: &'static str) -> Cookie {
    Cookie::new(name, value)
        .max_age(365.days())
        .same_site(SameSite::Lax)
        .path("/")
}
