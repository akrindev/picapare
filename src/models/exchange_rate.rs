use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "UPPERCASE")]
pub enum Currency {
    Idr,
    Eur,
    #[default]
    Usd,
    Jpy,
    Sar,
    Aed,
}

impl Currency {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Idr => "IDR",
            Self::Eur => "EUR",
            Self::Usd => "USD",
            Self::Jpy => "JPY",
            Self::Sar => "SAR",
            Self::Aed => "AED",
        }
    }

    pub fn minor_decimals(&self) -> u8 {
        match self {
            Self::Idr | Self::Jpy => 0,
            Self::Eur | Self::Usd | Self::Sar | Self::Aed => 2,
        }
    }

    pub fn from_str_opt(value: &str) -> Option<Self> {
        match value.trim().to_ascii_uppercase().as_str() {
            "IDR" => Some(Self::Idr),
            "EUR" => Some(Self::Eur),
            "USD" => Some(Self::Usd),
            "JPY" => Some(Self::Jpy),
            "SAR" => Some(Self::Sar),
            "AED" => Some(Self::Aed),
            _ => None,
        }
    }
}

#[model]
pub struct ExchangeRate {
    pub id: u64,
    #[default]
    pub base_currency: Currency,
    pub target_currency: Currency,
    pub rate: Decimal,
    pub source: String,
    pub fetched_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(ExchangeRate)]
pub struct ExchangeRateFactory;

impl ExchangeRateFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ExchangeRate> {
        create!(ExchangeRate {
            base_currency: Currency::Usd,
            target_currency: Currency::Eur,
            rate: fake.decimal(1..=2, 4),
            source: "manual",
            fetched_at: laravel::now(),
        })
    }
}
