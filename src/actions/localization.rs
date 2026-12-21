use laravel::http::Request;
use serde::Serialize;

use crate::config::picapare::Picapare;
use crate::models::{Currency, Locale};

pub const LOCALE_COOKIE: &str = "picapare_locale";
pub const CURRENCY_COOKIE: &str = "picapare_currency";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedPreferences {
    pub locale: Locale,
    pub currency: Currency,
    pub dir: &'static str,
}

pub fn resolve_from_headers(
    url_locale: Option<&str>,
    query_currency: Option<&str>,
    cookie_locale: Option<&str>,
    cookie_currency: Option<&str>,
    country_code: Option<&str>,
    accept_lang: Option<&str>,
    config: &Picapare,
) -> ResolvedPreferences {
    let country = country_code.and_then(normalize_country);

    let locale = url_locale
        .and_then(Locale::from_str_opt)
        .or_else(|| cookie_locale.and_then(Locale::from_str_opt))
        .or_else(|| country.as_deref().and_then(locale_for_country))
        .or_else(|| accept_lang.and_then(parse_accept_language))
        .unwrap_or(Locale::En);

    let currency = query_currency
        .and_then(Currency::from_str_opt)
        .or_else(|| cookie_currency.and_then(Currency::from_str_opt))
        .or_else(|| country.as_deref().and_then(|code| currency_for_country(code, config)))
        .unwrap_or(Currency::Usd);

    ResolvedPreferences {
        locale,
        currency,
        dir: locale.dir(),
    }
}

pub fn resolve_from_request(request: &Request, config: &Picapare) -> ResolvedPreferences {
    let url_locale = url_locale_segment(request.path());
    let query_currency = request.uri().query().and_then(extract_currency_query);
    let cookie_locale = request.cookie(LOCALE_COOKIE);
    let cookie_currency = request.cookie(CURRENCY_COOKIE);
    let country_code = country_from_headers(request, config);
    let accept_lang = request.header("accept-language");

    resolve_from_headers(
        url_locale,
        query_currency.as_deref(),
        cookie_locale.as_deref(),
        cookie_currency.as_deref(),
        country_code.as_deref(),
        accept_lang,
        config,
    )
}

pub fn country_from_headers(request: &Request, config: &Picapare) -> Option<String> {
    config
        .geo_ip_headers
        .iter()
        .filter_map(|header| request.header(header.as_str()))
        .find_map(normalize_country)
}

pub fn url_locale_segment(path: &str) -> Option<&str> {
    let segment = path.trim_start_matches('/').split('/').next()?;
    Locale::from_str_opt(segment).map(|locale| locale.as_str())
}

fn extract_currency_query(query: &str) -> Option<String> {
    url::form_urlencoded::parse(query.as_bytes())
        .find(|(key, _)| key == "currency")
        .map(|(_, value)| value.into_owned())
}

fn normalize_country(raw: &str) -> Option<String> {
    let code = raw.trim().to_ascii_uppercase();
    if code.is_empty() || code == "XX" || code == "T1" {
        return None;
    }

    Some(code)
}

fn locale_for_country(code: &str) -> Option<Locale> {
    match code {
        "ID" => Some(Locale::Id),
        "JP" => Some(Locale::Ja),
        "SA" | "AE" => Some(Locale::Ar),
        _ => None,
    }
}

fn currency_for_country(code: &str, config: &Picapare) -> Option<Currency> {
    match code {
        "ID" => Some(Currency::Idr),
        "JP" => Some(Currency::Jpy),
        "SA" => Some(Currency::Sar),
        "AE" => Some(Currency::Aed),
        "US" => Some(Currency::Usd),
        _ if config.eu_country_codes.iter().any(|eu| eu.eq_ignore_ascii_case(code)) => Some(Currency::Eur),
        _ => None,
    }
}

fn parse_accept_language(header: &str) -> Option<Locale> {
    let mut best: Option<(f32, Locale)> = None;

    for part in header.split(',') {
        let mut segments = part.split(';');
        let Some(tag) = segments.next().map(str::trim).filter(|tag| !tag.is_empty()) else {
            continue;
        };

        let mut quality = 1.0_f32;
        for param in segments {
            let trimmed = param.trim();
            if let Some(q_value) = trimmed.strip_prefix("q=").or_else(|| trimmed.strip_prefix("Q="))
                && let Ok(parsed) = q_value.trim().parse::<f32>()
            {
                quality = parsed;
            }
        }

        if quality <= 0.0 || !quality.is_finite() {
            continue;
        }

        let primary = tag.split(['-', '_']).next().unwrap_or(tag);
        let Some(locale) = Locale::from_str_opt(primary) else {
            continue;
        };

        if best.is_none_or(|(best_q, _)| quality > best_q) {
            best = Some((quality, locale));
        }
    }

    best.map(|(_, locale)| locale)
}
