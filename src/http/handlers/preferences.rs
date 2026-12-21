use laravel::cookie::{Cookie, SameSite};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use url::Url;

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

    let mut redirect = locale
        .and_then(|next_locale| rewrite_referer_locale(&request, next_locale))
        .map(Redirect::to)
        .unwrap_or_else(Redirect::back);

    if let Some(locale) = locale {
        redirect = redirect.with_cookie(preference_cookie(LOCALE_COOKIE, locale.as_str()));
    }
    if let Some(currency) = currency {
        redirect = redirect.with_cookie(preference_cookie(CURRENCY_COOKIE, currency.as_str()));
    }

    Ok(redirect)
}

fn rewrite_referer_locale(request: &Request, next_locale: Locale) -> Option<String> {
    let referer = request.header("referer")?.trim();
    if referer.is_empty() {
        return None;
    }

    let (path, query, fragment) = if referer.starts_with('/') && !referer.starts_with("//") {
        let (without_fragment, fragment) = match referer.split_once('#') {
            Some((before, after)) => (before, Some(after)),
            None => (referer, None),
        };
        let (path, query) = match without_fragment.split_once('?') {
            Some((before, after)) => (before, Some(after)),
            None => (without_fragment, None),
        };
        (path.to_owned(), query.map(str::to_owned), fragment.map(str::to_owned))
    } else {
        let parsed = Url::parse(referer).ok()?;
        let referer_host = parsed.host_str()?;
        let app_host = Url::parse(&laravel::config().app.url)
            .ok()
            .and_then(|url| url.host_str().map(str::to_owned));
        let request_host = request
            .header("host")
            .and_then(|raw| raw.split(':').next())
            .or_else(|| request.uri().host());
        let same_host = request_host.is_some_and(|host| referer_host.eq_ignore_ascii_case(host))
            || app_host
                .as_deref()
                .is_some_and(|host| referer_host.eq_ignore_ascii_case(host));
        if !same_host {
            return None;
        }
        (
            parsed.path().to_owned(),
            parsed.query().map(str::to_owned),
            parsed.fragment().map(str::to_owned),
        )
    };

    let trimmed = path.strip_prefix('/')?;
    let (first_segment, rest) = match trimmed.split_once('/') {
        Some((first, rest)) => (first, Some(rest)),
        None => (trimmed, None),
    };
    Locale::from_str_opt(first_segment)?;

    let mut target = format!("/{}", next_locale.as_str());
    if let Some(rest) = rest {
        target.push('/');
        target.push_str(rest);
    }
    if let Some(query) = query {
        target.push('?');
        target.push_str(&query);
    }
    if let Some(fragment) = fragment {
        target.push('#');
        target.push_str(&fragment);
    }

    Some(target)
}

fn preference_cookie(name: &'static str, value: &'static str) -> Cookie {
    Cookie::new(name, value)
        .max_age(365.days())
        .same_site(SameSite::Lax)
        .path("/")
}
