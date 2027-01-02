use std::collections::{BTreeMap, HashMap};
use std::str::FromStr;

pub use laravel::http::client::Client as HttpClient;
use laravel::model::{create, row, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::Value;
use url::Url;

use crate::config::picapare::Picapare;
use crate::models::{Currency, ExchangeRate, SyncRun, SyncStatus};

pub const FX_TARGET_CURRENCIES: [Currency; 5] = [
    Currency::Idr,
    Currency::Eur,
    Currency::Jpy,
    Currency::Sar,
    Currency::Aed,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedPrice {
    pub amount_minor: i64,
    pub currency: Currency,
    pub is_regional_override: bool,
}

pub async fn sync_from_provider(client: &HttpClient, config: &Picapare) -> laravel::Result<usize> {
    let mut request = client
        .get(&config.fx_api_url)
        .accept_json()
        .timeout(10.seconds())
        .ensure_successful();

    if let Some(api_key) = config.fx_api_key.as_deref().filter(|key| !key.trim().is_empty()) {
        request = request.token(api_key);
    }

    let payload: Value = request.await?.json()?;

    if let Some(result) = payload.get("result").and_then(Value::as_str)
        && result != "success"
    {
        return Err(laravel::Error::msg(format!("FX provider returned result `{result}`")));
    }

    let rates = payload
        .get("rates")
        .and_then(Value::as_object)
        .ok_or_else(|| laravel::Error::msg("FX provider response is missing a `rates` object"))?;

    let mut parsed_rates = Vec::with_capacity(FX_TARGET_CURRENCIES.len());
    for currency in FX_TARGET_CURRENCIES {
        let raw = rates
            .get(currency.as_str())
            .ok_or_else(|| laravel::Error::msg(format!("FX provider response is missing `{}`", currency.as_str())))?;
        let rate = parse_positive_decimal(raw, currency)?;
        parsed_rates.push((currency, rate));
    }

    let source = provider_source(&config.fx_api_url);
    let fetched_at = laravel::now();
    let rows = parsed_rates.into_iter().map(|(currency, rate)| {
        row!(ExchangeRate {
            base_currency: Currency::Usd,
            target_currency: currency,
            rate,
            source: source.clone(),
            fetched_at: fetched_at.clone(),
        })
    });

    ExchangeRate::upsert(
        rows,
        [ExchangeRate::base_currency, ExchangeRate::target_currency],
        (ExchangeRate::rate, ExchangeRate::source, ExchangeRate::fetched_at),
    )
    .await?;

    Ok(FX_TARGET_CURRENCIES.len())
}

pub async fn sync_with_run(client: &HttpClient, config: &Picapare) -> laravel::Result<SyncRun> {
    let mut run = create!(SyncRun {
        connector: "exchange_rates",
        status: SyncStatus::Running,
        started_at: laravel::now().timestamp(),
    })
    .await?;

    match sync_from_provider(client, config).await {
        Ok(count) => {
            update!(run {
                status: SyncStatus::Succeeded,
                finished_at: Some(laravel::now().timestamp()),
                items_processed: count as i32,
                items_updated: count as i32,
            })
            .await?;
        }
        Err(err) => {
            let msg = err.to_string();
            update!(run {
                status: SyncStatus::Failed,
                finished_at: Some(laravel::now().timestamp()),
                error_summary: Some(msg),
            })
            .await?;
        }
    }

    Ok(run)
}

pub fn resolve_variant_price(
    base_price_usd_cents: i64,
    regional_overrides: &[(Currency, i64)],
    rates: &HashMap<Currency, Decimal>,
    target: Currency,
) -> ResolvedPrice {
    if let Some((_, amount_minor)) = regional_overrides.iter().find(|(currency, _)| *currency == target) {
        return ResolvedPrice {
            amount_minor: *amount_minor,
            currency: target,
            is_regional_override: true,
        };
    }

    if target == Currency::Usd {
        return ResolvedPrice {
            amount_minor: base_price_usd_cents,
            currency: Currency::Usd,
            is_regional_override: false,
        };
    }

    let Some(rate) = rates.get(&target).filter(|rate| **rate > Decimal::default()) else {
        return ResolvedPrice {
            amount_minor: base_price_usd_cents,
            currency: Currency::Usd,
            is_regional_override: false,
        };
    };

    let cents = Decimal::from(base_price_usd_cents);
    let scaled = match target.minor_decimals() {
        2 => cents * rate.clone(),
        0 => cents * rate.clone() / Decimal::from(100_i64),
        decimals => cents * rate.clone() * Decimal::from(10_i64.pow(u32::from(decimals))) / Decimal::from(100_i64),
    };

    let Some(amount_minor) = scaled.round(0).to_i64() else {
        return ResolvedPrice {
            amount_minor: base_price_usd_cents,
            currency: Currency::Usd,
            is_regional_override: false,
        };
    };

    ResolvedPrice {
        amount_minor,
        currency: target,
        is_regional_override: false,
    }
}

/// The bare decimal amount for a minor-unit value, e.g. `499.00` for 49900 USD
/// cents and `15999000` for an IDR amount. Structured data needs this shape;
/// display code wants [`format_minor_amount`] instead.
pub fn minor_amount_decimal(amount_minor: i64, currency: Currency) -> String {
    let decimals = usize::from(currency.minor_decimals());
    if decimals == 0 {
        return amount_minor.to_string();
    }

    let divisor = 10_u64.pow(decimals as u32);
    let sign = if amount_minor < 0 { "-" } else { "" };
    let abs = amount_minor.unsigned_abs();
    format!("{sign}{}.{:0width$}", abs / divisor, abs % divisor, width = decimals)
}

pub fn format_minor_amount(amount_minor: i64, currency: Currency) -> String {
    format!("{} {}", currency.as_str(), minor_amount_decimal(amount_minor, currency))
}

pub async fn load_rate_map() -> laravel::Result<HashMap<Currency, Decimal>> {
    let rows = ExchangeRate::query()
        .filter(ExchangeRate::base_currency.eq(Currency::Usd))
        .get()
        .await?;

    Ok(rows.into_iter().map(|row| (row.target_currency, row.rate)).collect())
}

pub async fn load_shared_rate_map() -> laravel::Result<BTreeMap<String, String>> {
    let mut rates = BTreeMap::from([(Currency::Usd.as_str().to_owned(), "1".to_owned())]);
    for (currency, rate) in load_rate_map().await? {
        rates.insert(currency.as_str().to_owned(), rate.normalized().to_string());
    }

    Ok(rates)
}

fn parse_positive_decimal(value: &Value, currency: Currency) -> laravel::Result<Decimal> {
    let text = match value {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        _ => {
            return Err(laravel::Error::msg(format!(
                "FX rate for `{}` must be a number or numeric string",
                currency.as_str()
            )));
        }
    };

    let rate = Decimal::from_str(&text)
        .map_err(|err| laravel::Error::msg(format!("invalid FX rate `{text}` for `{}`: {err}", currency.as_str())))?;

    if rate <= Decimal::default() {
        return Err(laravel::Error::msg(format!(
            "FX rate for `{}` must be positive, got `{rate}`",
            currency.as_str()
        )));
    }

    Ok(rate)
}

fn provider_source(url: &str) -> String {
    Url::parse(url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(str::to_owned))
        .unwrap_or_else(|| "fx_provider".to_owned())
}
