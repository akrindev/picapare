mod admin_api_token;
mod blog;
mod brand;
mod category;
mod comparison;
mod exchange_rate;
mod product;
mod product_media;
mod spec_schema;
mod sync_run;
mod user;

use laravel::db;
use laravel::prelude::Enum;
use serde::{Deserialize, Serialize};

pub use admin_api_token::{AdminApiToken, AdminApiTokenFactory};
pub use blog::{BlogCategory, BlogCategoryFactory, BlogPost, BlogPostFactory, BlogStatus, BlogTag, BlogTagFactory};
pub use brand::{Brand, BrandFactory};
pub use category::{Category, CategoryFactory};
pub use comparison::{Comparison, ComparisonFactory};
pub use exchange_rate::{Currency, ExchangeRate, ExchangeRateFactory};
pub use product::{
    Product, ProductFactory, ProductStatus, ProductVariant, ProductVariantFactory, VariantRegionalPrice,
    VariantRegionalPriceFactory,
};
pub use product_media::{
    ProductBenchmark, ProductBenchmarkFactory, ProductImage, ProductImageFactory, ProductReview, ProductReviewFactory,
    ReviewPlatform,
};
pub use spec_schema::{SpecDataType, SpecDefinition, SpecDefinitionFactory, SpecGroup, SpecGroupFactory, SpecPolarity};
pub use sync_run::{ProductExternalRef, ProductExternalRefFactory, SyncRun, SyncRunFactory, SyncStatus};
pub use user::{AdminPolicy, User, UserFactory, UserRole};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Locale {
    Id,
    #[default]
    En,
    Ja,
    Ar,
}

impl Locale {
    pub const ALL: [Self; 4] = [Self::En, Self::Id, Self::Ja, Self::Ar];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::En => "en",
            Self::Ja => "ja",
            Self::Ar => "ar",
        }
    }

    pub fn dir(&self) -> &'static str {
        match self {
            Self::Ar => "rtl",
            Self::Id | Self::En | Self::Ja => "ltr",
        }
    }

    pub fn from_str_opt(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "id" => Some(Self::Id),
            "en" => Some(Self::En),
            "ja" => Some(Self::Ja),
            "ar" => Some(Self::Ar),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, db::Json)]
pub struct LocalizedText {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ja: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ar: Option<String>,
}

impl LocalizedText {
    pub fn resolve(&self, locale: Locale) -> &str {
        self.non_empty(locale)
            .or_else(|| self.non_empty(Locale::En))
            .or_else(|| self.non_empty(Locale::Id))
            .or_else(|| self.non_empty(Locale::Ja))
            .or_else(|| self.non_empty(Locale::Ar))
            .unwrap_or("")
    }

    fn non_empty(&self, locale: Locale) -> Option<&str> {
        let value = match locale {
            Locale::Id => self.id.as_deref(),
            Locale::En => self.en.as_deref(),
            Locale::Ja => self.ja.as_deref(),
            Locale::Ar => self.ar.as_deref(),
        };

        value.filter(|text| !text.trim().is_empty())
    }
}
