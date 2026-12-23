use std::collections::HashMap;

use app::actions::exchange_rates::{ResolvedPrice, format_minor_amount, resolve_variant_price};
use app::actions::localization::{CURRENCY_COOKIE, LOCALE_COOKIE, ResolvedPreferences, resolve_from_headers};
use app::config::picapare::Picapare;
use app::jobs::SyncExchangeRatesJob;
use app::models::{Currency, ExchangeRate, Locale};
use laravel::http::client;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn root_redirects_by_geo_ip_headers_for_all_target_markets(app: Application) {
    let app_config = laravel::config();
    let config = app_config.section::<Picapare>();
    assert!(
        config.geo_ip_headers.iter().any(|header| header == "CF-IPCountry"),
        "expected Picapare config section to auto-discover geo_ip_headers"
    );
    assert!(
        config.eu_country_codes.iter().any(|code| code == "DE"),
        "expected Picapare config section to include DE in eu_country_codes"
    );

    let markets = [
        ("ID", "/id", Locale::Id, Currency::Idr),
        ("JP", "/ja", Locale::Ja, Currency::Jpy),
        ("SA", "/ar", Locale::Ar, Currency::Sar),
        ("AE", "/ar", Locale::Ar, Currency::Aed),
        ("DE", "/en", Locale::En, Currency::Eur),
        ("US", "/en", Locale::En, Currency::Usd),
    ];

    for (country, expected_redirect, expected_locale, expected_currency) in markets {
        let resolved = resolve_from_headers(None, None, None, None, Some(country), None, config);
        assert_eq!(resolved.locale, expected_locale, "locale mismatch for {country}");
        assert_eq!(resolved.currency, expected_currency, "currency mismatch for {country}");
        assert_eq!(resolved.dir, expected_locale.dir(), "dir mismatch for {country}");

        let response = app.get("/").header("CF-IPCountry", country).await;
        response.assert_redirect_to(expected_redirect);
        response.assert_header_contains("vary", "CF-IPCountry");
        response.assert_header_contains("vary", "Accept-Language");
        response.assert_header_contains("vary", "Cookie");
    }

    app.get("/")
        .header("X-Vercel-IP-Country", "JP")
        .await
        .assert_redirect_to("/ja");

    app.get("/")
        .header("X-Country-Code", "SA")
        .await
        .assert_redirect_to("/ar");
}

#[laravel::test]
async fn arabic_page_renders_server_side_rtl_dir_in_root_html(app: Application) {
    let arabic_response = app.get("/ar").await;
    arabic_response
        .assert_ok()
        .assert_see_html(r#"<html lang="ar" dir="rtl">"#);

    let english_response = app.get("/en").await;
    english_response
        .assert_ok()
        .assert_see_html(r#"<html lang="en" dir="ltr">"#);

    app.get("/fr").await.assert_not_found();
}

#[laravel::test]
async fn manual_cookies_override_geo_ip_and_accept_language(app: Application) {
    let app_config = laravel::config();
    let config = app_config.section::<Picapare>();
    let resolved = resolve_from_headers(
        None,
        None,
        Some("en"),
        Some("AED"),
        Some("ID"),
        Some("ja-JP,id;q=0.9"),
        config,
    );
    assert_eq!(
        resolved,
        ResolvedPreferences {
            locale: Locale::En,
            currency: Currency::Aed,
            dir: "ltr",
        }
    );

    app.get("/")
        .header("CF-IPCountry", "ID")
        .header("Accept-Language", "ja-JP,id;q=0.9")
        .cookie(LOCALE_COOKIE, "en")
        .cookie(CURRENCY_COOKIE, "AED")
        .await
        .assert_redirect_to("/en");

    app.get("/en")
        .header("CF-IPCountry", "ID")
        .header("Accept-Language", "ja-JP,id;q=0.9")
        .cookie(LOCALE_COOKIE, "en")
        .cookie(CURRENCY_COOKIE, "AED")
        .await
        .assert_inertia()
        .equals("locale", "en")
        .equals("dir", "ltr")
        .equals("currency", "AED")
        .has("exchangeRates");

    let saved = app
        .post("/preferences")
        .form([("locale", "ar"), ("currency", "SAR")])
        .await;
    saved
        .assert_redirect()
        .assert_cookie(LOCALE_COOKIE, "ar")
        .assert_cookie(CURRENCY_COOKIE, "SAR");

    let set_cookies: Vec<&str> = saved
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .collect();
    for name in [LOCALE_COOKIE, CURRENCY_COOKIE] {
        let header = set_cookies
            .iter()
            .find(|value| value.starts_with(&format!("{name}=")))
            .unwrap_or_else(|| panic!("missing Set-Cookie for {name}: {set_cookies:?}"));
        let lower = header.to_ascii_lowercase();
        assert!(lower.contains("samesite=lax"), "expected SameSite=Lax in {header}");
        assert!(lower.contains("max-age=31536000"), "expected 1y Max-Age in {header}");
    }

    app.get("/")
        .header("CF-IPCountry", "ID")
        .with_cookies_from(&saved)
        .await
        .assert_redirect_to("/ar");

    app.get("/ar")
        .header("CF-IPCountry", "ID")
        .with_cookies_from(&saved)
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="ar" dir="rtl">"#)
        .assert_inertia()
        .equals("locale", "ar")
        .equals("dir", "rtl")
        .equals("currency", "SAR");

    app.post("/preferences")
        .from("/en")
        .form([("locale", "zz"), ("currency", "BTC")])
        .await
        .assert_redirect_back_with_errors(&["locale", "currency"]);
}

#[test]
fn regional_price_override_beats_fx_conversion_and_formats_minor_units() {
    let rates = HashMap::from([
        (Currency::Idr, "15500".parse::<Decimal>().unwrap()),
        (Currency::Jpy, "150.5".parse::<Decimal>().unwrap()),
        (Currency::Eur, "0.92".parse::<Decimal>().unwrap()),
        (Currency::Sar, "3.75".parse::<Decimal>().unwrap()),
        (Currency::Aed, "3.6725".parse::<Decimal>().unwrap()),
    ]);
    let overrides = [(Currency::Idr, 7_499_000_i64), (Currency::Aed, 179_900_i64)];

    assert_eq!(
        resolve_variant_price(49_900, &overrides, &rates, Currency::Idr),
        ResolvedPrice {
            amount_minor: 7_499_000,
            currency: Currency::Idr,
            is_regional_override: true,
        }
    );
    assert_eq!(
        resolve_variant_price(49_900, &overrides, &rates, Currency::Aed),
        ResolvedPrice {
            amount_minor: 179_900,
            currency: Currency::Aed,
            is_regional_override: true,
        }
    );
    assert_eq!(
        resolve_variant_price(49_900, &overrides, &rates, Currency::Jpy),
        ResolvedPrice {
            amount_minor: 75_100,
            currency: Currency::Jpy,
            is_regional_override: false,
        }
    );
    assert_eq!(
        resolve_variant_price(1_000, &[], &rates, Currency::Aed),
        ResolvedPrice {
            amount_minor: 3_673,
            currency: Currency::Aed,
            is_regional_override: false,
        }
    );
    assert_eq!(
        resolve_variant_price(49_900, &[], &rates, Currency::Eur),
        ResolvedPrice {
            amount_minor: 45_908,
            currency: Currency::Eur,
            is_regional_override: false,
        }
    );
    assert_eq!(
        resolve_variant_price(49_900, &[], &rates, Currency::Sar),
        ResolvedPrice {
            amount_minor: 187_125,
            currency: Currency::Sar,
            is_regional_override: false,
        }
    );
    assert_eq!(
        resolve_variant_price(49_900, &[], &rates, Currency::Usd),
        ResolvedPrice {
            amount_minor: 49_900,
            currency: Currency::Usd,
            is_regional_override: false,
        }
    );
    assert_eq!(
        resolve_variant_price(49_900, &[], &HashMap::new(), Currency::Eur),
        ResolvedPrice {
            amount_minor: 49_900,
            currency: Currency::Usd,
            is_regional_override: false,
        }
    );

    assert_eq!(format_minor_amount(7_499_000, Currency::Idr), "IDR 7499000");
    assert_eq!(format_minor_amount(75_100, Currency::Jpy), "JPY 75100");
    assert_eq!(format_minor_amount(3_673, Currency::Aed), "AED 36.73");
    assert_eq!(format_minor_amount(187_125, Currency::Sar), "SAR 1871.25");
    assert_eq!(format_minor_amount(45_908, Currency::Eur), "EUR 459.08");
    assert_eq!(format_minor_amount(49_900, Currency::Usd), "USD 499.00");
}

#[laravel::test]
async fn sync_exchange_rates_job_upserts_five_currencies_and_survives_provider_failure(
    app: Application,
) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "open.er-api.com/*",
            client::sequence()
                .push(json!({
                    "result": "success",
                    "base_code": "USD",
                    "rates": {
                        "IDR": 15800.25,
                        "EUR": 0.92,
                        "JPY": 151.4,
                        "SAR": 3.75,
                        "AED": 3.6725,
                    }
                }))
                .push(json!({
                    "result": "success",
                    "base_code": "USD",
                    "rates": {
                        "IDR": 16000.0,
                        "EUR": 0.91,
                        "JPY": 149.0,
                        "SAR": 3.75,
                        "AED": 3.6725,
                    }
                }))
                .push(500)
                .push(client::failed_connection()),
        )
        .prevent_stray_requests();

    app.job(SyncExchangeRatesJob).await.assert_succeeded();
    assert_eq!(ExchangeRate::query().count().await?, 5);

    let first_idr = ExchangeRate::query()
        .filter(ExchangeRate::base_currency.eq(Currency::Usd))
        .filter(ExchangeRate::target_currency.eq(Currency::Idr))
        .first_or_fail()
        .await?;
    assert_eq!(first_idr.rate, "15800.25".parse::<Decimal>().unwrap());

    app.job(SyncExchangeRatesJob).await.assert_succeeded();
    assert_eq!(ExchangeRate::query().count().await?, 5);

    let updated_idr = ExchangeRate::query()
        .filter(ExchangeRate::target_currency.eq(Currency::Idr))
        .first_or_fail()
        .await?;
    assert_eq!(updated_idr.rate, "16000.0".parse::<Decimal>().unwrap());

    app.job(SyncExchangeRatesJob).await.assert_failed();
    app.job(SyncExchangeRatesJob).await.assert_failed();
    assert_eq!(ExchangeRate::query().count().await?, 5);

    let surviving_eur = ExchangeRate::query()
        .filter(ExchangeRate::target_currency.eq(Currency::Eur))
        .first_or_fail()
        .await?;
    assert_eq!(surviving_eur.rate, "0.91".parse::<Decimal>().unwrap());

    http.assert_sent_count(4);

    app.get("/en")
        .await
        .assert_inertia()
        .equals("exchangeRates.USD", "1")
        .equals("exchangeRates.EUR", "0.91")
        .equals("exchangeRates.IDR", "16000")
        .equals("exchangeRates.JPY", "149")
        .equals("exchangeRates.SAR", "3.75")
        .equals("exchangeRates.AED", "3.6725");

    Ok(())
}
