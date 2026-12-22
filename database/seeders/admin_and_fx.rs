use std::str::FromStr;

use laravel::config::app::Environment;
use laravel::db::seeder;
use laravel::model::{create, update};
use laravel::numeric::Decimal;

use crate::models::{Currency, ExchangeRate, User, UserRole};

const DEV_ADMIN_EMAIL: &str = "admin@picapare.com";
const DEV_ADMIN_PASSWORD: &str = "picapare-dev-admin";
const DEFAULT_ADMIN_NAME: &str = "Picapare Admin";

const BASELINE_FX_RATES: [(Currency, &str); 5] = [
    (Currency::Idr, "16200.00000000"),
    (Currency::Eur, "0.92000000"),
    (Currency::Jpy, "154.00000000"),
    (Currency::Sar, "3.75000000"),
    (Currency::Aed, "3.67250000"),
];

#[seeder(without_events)]
pub async fn admin_and_fx() -> laravel::Result<()> {
    seed_admin().await?;
    seed_fx_rates().await?;
    Ok(())
}

async fn seed_admin() -> laravel::Result<()> {
    let is_dev = matches!(&laravel::config().app.env, Environment::Local | Environment::Testing);

    let env_email = non_empty_env("PICAPARE_ADMIN_EMAIL");
    let env_password = non_empty_env("PICAPARE_ADMIN_PASSWORD");

    let (email, password) = if is_dev {
        (
            env_email.unwrap_or_else(|| DEV_ADMIN_EMAIL.to_owned()),
            env_password.unwrap_or_else(|| DEV_ADMIN_PASSWORD.to_owned()),
        )
    } else {
        match (env_email, env_password) {
            (Some(email), Some(password)) => (email, password),
            _ => {
                return Err(laravel::Error::msg(
                    "PICAPARE_ADMIN_EMAIL and PICAPARE_ADMIN_PASSWORD must be set outside local/testing environments",
                ));
            }
        }
    };

    let normalized_email = email.trim().to_ascii_lowercase();
    if normalized_email.is_empty() || !normalized_email.contains('@') {
        return Err(laravel::Error::msg(format!(
            "invalid PICAPARE_ADMIN_EMAIL `{normalized_email}`"
        )));
    }
    if !(8..=72).contains(&password.len()) {
        return Err(laravel::Error::msg(
            "PICAPARE_ADMIN_PASSWORD must be between 8 and 72 bytes",
        ));
    }

    let now = laravel::now();
    if let Some(mut existing) = User::query().filter(User::email.eq(&normalized_email)).first().await? {
        if !existing.is_admin() || existing.email_verified_at.is_none() {
            let verified_at = existing.email_verified_at.or_else(|| Some(now.timestamp()));
            update!(existing {
                role: UserRole::Admin,
                email_verified_at: verified_at,
            })
            .await?;
        }
    } else {
        create!(User {
            name: DEFAULT_ADMIN_NAME,
            email: &normalized_email,
            email_verified_at: now,
            password: &password,
            role: UserRole::Admin,
        })
        .await?;
    }

    Ok(())
}

async fn seed_fx_rates() -> laravel::Result<()> {
    let fetched_at = laravel::now();
    for (target, raw_rate) in BASELINE_FX_RATES {
        let exists = ExchangeRate::query()
            .filter(ExchangeRate::base_currency.eq(Currency::Usd) & ExchangeRate::target_currency.eq(target))
            .exists()
            .await?;
        if exists {
            continue;
        }

        let rate = Decimal::from_str(raw_rate)
            .map_err(|err| laravel::Error::msg(format!("invalid baseline FX rate `{raw_rate}`: {err}")))?;

        create!(ExchangeRate {
            base_currency: Currency::Usd,
            target_currency: target,
            rate,
            source: "seed",
            fetched_at: fetched_at.clone(),
        })
        .await?;
    }

    Ok(())
}

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|val| val.trim().to_owned())
        .filter(|val| !val.is_empty())
}
