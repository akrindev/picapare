use laravel::config::{Env, Section};

const DEFAULT_FX_API_URL: &str = "https://open.er-api.com/v6/latest/USD";
const DEFAULT_EPREL_API_BASE: &str = "https://eprel.ec.europa.eu/api";
const DEFAULT_REVIEW_SEARCH_PROVIDER: &str = "serper";

const DEFAULT_GEO_IP_HEADERS: &[&str] = &["CF-IPCountry", "X-Vercel-IP-Country", "X-Country-Code"];

const DEFAULT_EU_COUNTRY_CODES: &[&str] = &[
    "AT", "BE", "BG", "HR", "CY", "CZ", "DK", "EE", "FI", "FR", "DE", "GR", "HU", "IE", "IT", "LV", "LT", "LU", "MT",
    "NL", "PL", "PT", "RO", "SK", "SI", "ES", "SE", "IS", "LI", "NO",
];

fn default_geo_ip_headers() -> Vec<String> {
    DEFAULT_GEO_IP_HEADERS
        .iter()
        .map(|header| (*header).to_owned())
        .collect()
}

fn default_eu_country_codes() -> Vec<String> {
    DEFAULT_EU_COUNTRY_CODES.iter().map(|code| (*code).to_owned()).collect()
}

fn resolve_media_disk(env: &Env) -> Option<String> {
    if let Some(disk) = env.get::<String>("PICAPARE_MEDIA_DISK") {
        return Some(disk);
    }

    let app_env = env.get::<String>("APP_ENV");
    if matches!(
        app_env.as_deref().map(str::to_ascii_lowercase).as_deref(),
        Some("local" | "testing")
    ) {
        Some("public".to_owned())
    } else {
        Some("s3".to_owned())
    }
}

/// Application settings for media storage, ingestion connectors, localization, and Admin MCP.
#[derive(Debug, Clone, Section)]
pub struct Picapare {
    #[env(with = resolve_media_disk, default = "s3")]
    pub media_disk: String,

    #[env("PICAPARE_FX_API_URL", default = DEFAULT_FX_API_URL.to_owned())]
    pub fx_api_url: String,

    #[env("PICAPARE_FX_API_KEY")]
    pub fx_api_key: Option<String>,

    #[env("PICAPARE_EPREL_API_BASE", default = DEFAULT_EPREL_API_BASE.to_owned())]
    pub eprel_api_base: String,

    #[env("PICAPARE_FEED_SOURCE")]
    pub feed_source: Option<String>,

    #[env("PICAPARE_FEED_BEARER_TOKEN")]
    pub feed_bearer_token: Option<String>,

    #[env(
        "PICAPARE_GEO_IP_HEADERS",
        separator = ",",
        default = default_geo_ip_headers()
    )]
    pub geo_ip_headers: Vec<String>,

    #[env(
        "PICAPARE_EU_COUNTRY_CODES",
        separator = ",",
        default = default_eu_country_codes()
    )]
    pub eu_country_codes: Vec<String>,

    #[env("PICAPARE_MCP_ALLOWED_ORIGINS", separator = ",")]
    pub mcp_allowed_origins: Vec<String>,

    #[env("PICAPARE_MCP_RATE_LIMIT_PER_MIN", default = 60)]
    pub mcp_rate_limit_per_min: u32,

    #[env("PICAPARE_REVIEW_SEARCH_PROVIDER", default = DEFAULT_REVIEW_SEARCH_PROVIDER.to_owned())]
    pub review_search_provider: String,

    #[env("PICAPARE_REVIEW_SEARCH_API_URL")]
    pub review_search_api_url: Option<String>,

    #[env("PICAPARE_REVIEW_SEARCH_API_KEY")]
    pub review_search_api_key: Option<String>,

    #[env("PICAPARE_REVIEW_SEARCH_CACHE_HOURS", default = 24)]
    pub review_search_cache_hours: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_media_disk_by_environment() {
        let local = Picapare::from_env(&Env::from_iter([("APP_ENV", "local")]));
        assert_eq!(local.media_disk, "public");

        let testing = Picapare::from_env(&Env::from_iter([("APP_ENV", "testing")]));
        assert_eq!(testing.media_disk, "public");

        let prod = Picapare::from_env(&Env::from_iter([("APP_ENV", "production")]));
        assert_eq!(prod.media_disk, "s3");

        let unset = Picapare::from_env(&Env::default());
        assert_eq!(unset.media_disk, "s3");

        let overridden = Picapare::from_env(&Env::from_iter([
            ("APP_ENV", "production"),
            ("PICAPARE_MEDIA_DISK", "public"),
        ]));
        assert_eq!(overridden.media_disk, "public");
    }

    #[test]
    fn parses_picapare_defaults_and_lists() {
        let config = Picapare::from_env(&Env::from_iter([
            ("PICAPARE_MCP_ALLOWED_ORIGINS", "https://a.test, https://b.test "),
            ("PICAPARE_MCP_RATE_LIMIT_PER_MIN", "120"),
        ]));

        assert_eq!(config.fx_api_url, DEFAULT_FX_API_URL);
        assert_eq!(config.eprel_api_base, DEFAULT_EPREL_API_BASE);
        assert_eq!(config.fx_api_key, None);
        assert_eq!(config.feed_source, None);
        assert_eq!(config.feed_bearer_token, None);
        assert_eq!(
            config.geo_ip_headers,
            ["CF-IPCountry", "X-Vercel-IP-Country", "X-Country-Code"]
        );
        assert_eq!(config.eu_country_codes.len(), 30);
        assert!(config.eu_country_codes.contains(&"DE".to_owned()));
        assert!(!config.eu_country_codes.contains(&"CH".to_owned()));
        assert_eq!(config.mcp_allowed_origins, ["https://a.test", "https://b.test"]);
        assert_eq!(config.mcp_rate_limit_per_min, 120);
        assert_eq!(config.review_search_provider, "serper");
        assert_eq!(config.review_search_api_url, None);
        assert_eq!(config.review_search_api_key, None);
        assert_eq!(config.review_search_cache_hours, 24);
    }
}
