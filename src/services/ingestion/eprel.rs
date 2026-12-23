use laravel::prelude::*;
use serde_json::{Map, Value, json};

use crate::services::ingestion::{BoxFuture, CanonicalProductPayload, IngestionContext, SourceConnector, slugify_part};

pub const EPREL_SOURCE_NAME: &str = "eprel";
pub const EPREL_ALLOWED_CATEGORIES: &[&str] = &["smart-tvs", "refrigerators"];
pub const EPREL_COMMON_SPEC_KEYS: &[&str] = &[
    "eprel_registration_number",
    "energy_class",
    "energy_kwh_year",
    "noise_dba",
];
pub const EPREL_REFRIGERATOR_EXTRA_KEYS: &[&str] = &["net_capacity_l", "fridge_capacity_l", "freezer_capacity_l"];

const EPREL_ENDPOINTS: &[(&str, &str)] = &[
    ("electronicdisplays", "smart-tvs"),
    ("refrigeratingappliances2019", "refrigerators"),
];

/// EU EPREL enrich-only connector for Smart TVs and Refrigerators.
#[derive(Clone, Debug, Default)]
pub struct EprelConnector;

impl EprelConnector {
    pub fn new() -> Self {
        Self
    }
}

impl SourceConnector for EprelConnector {
    fn name(&self) -> &'static str {
        EPREL_SOURCE_NAME
    }

    fn is_enrich_only(&self) -> bool {
        true
    }

    fn fetch<'a>(&'a self, ctx: &'a IngestionContext) -> BoxFuture<'a, laravel::Result<Vec<CanonicalProductPayload>>> {
        Box::pin(async move {
            let base = ctx.config.eprel_api_base.trim().trim_end_matches('/');
            if base.is_empty() {
                return Err(laravel::Error::msg("PICAPARE_EPREL_API_BASE cannot be empty"));
            }

            let mut payloads = Vec::new();
            for &(group, category_slug) in EPREL_ENDPOINTS {
                let url = format!("{base}/products/{group}");
                let body: Value = ctx
                    .client
                    .get(&url)
                    .accept_json()
                    .timeout(15.seconds())
                    .ensure_successful()
                    .await?
                    .json()?;

                for item in extract_items(&body) {
                    if let Some(payload) = map_eprel_item(item, category_slug) {
                        payloads.push(payload);
                    }
                }
            }

            Ok(payloads)
        })
    }
}

/// Filters incoming specs strictly to official EU EPREL keys for eligible categories.
/// Returns `None` when `category_slug` is not eligible for EPREL enrichment.
pub fn filter_eprel_specs(
    category_slug: &str,
    specs: &Map<String, Value>,
) -> Option<(Map<String, Value>, Map<String, Value>)> {
    if !EPREL_ALLOWED_CATEGORIES.contains(&category_slug) {
        return None;
    }

    let mut filtered = Map::new();
    let mut provenance = Map::new();

    for &key in EPREL_COMMON_SPEC_KEYS {
        if let Some(value) = specs.get(key).filter(|v| !v.is_null()) {
            filtered.insert(key.to_owned(), value.clone());
            provenance.insert(key.to_owned(), json!("official"));
        }
    }

    if category_slug == "refrigerators" {
        for &key in EPREL_REFRIGERATOR_EXTRA_KEYS {
            if let Some(value) = specs.get(key).filter(|v| !v.is_null()) {
                filtered.insert(key.to_owned(), value.clone());
                provenance.insert(key.to_owned(), json!("official"));
            }
        }
    }

    Some((filtered, provenance))
}

fn extract_items(body: &Value) -> &[Value] {
    if let Some(hits) = body.get("hits").and_then(Value::as_array) {
        hits.as_slice()
    } else if let Some(items) = body.get("items").and_then(Value::as_array) {
        items.as_slice()
    } else if let Some(list) = body.as_array() {
        list.as_slice()
    } else {
        &[]
    }
}

fn map_eprel_item(item: &Value, category_slug: &str) -> Option<CanonicalProductPayload> {
    let obj = item.as_object()?;

    let reg_no = first_string(
        obj,
        &[
            "eprelRegistrationNumber",
            "registrationNumber",
            "eprel_registration_number",
        ],
    );
    let external_id = reg_no
        .clone()
        .or_else(|| first_string(obj, &["id"]))
        .unwrap_or_default();
    let gtin = first_string(obj, &["gtin", "ean"]);
    let brand_name = first_string(obj, &["supplierOrTrademark", "brand", "brand_name"]);
    let brand_slug = first_string(obj, &["brand_slug"])
        .or_else(|| brand_name.as_deref().map(slugify_part))
        .unwrap_or_default();
    let model_code = first_string(obj, &["modelIdentifier", "model_code"]).unwrap_or_default();
    let name = first_string(obj, &["name"]).unwrap_or_else(|| model_code.clone());

    let mut raw_specs = Map::new();
    if let Some(val) = reg_no {
        raw_specs.insert("eprel_registration_number".to_owned(), Value::String(val));
    }
    if let Some(val) = first_string(obj, &["energyClass", "energy_class"]) {
        raw_specs.insert("energy_class".to_owned(), Value::String(val));
    }
    if let Some(val) = first_value(obj, &["energyConsAnnual", "energyConsumptionAnnual", "energy_kwh_year"]) {
        raw_specs.insert("energy_kwh_year".to_owned(), val.clone());
    }
    if let Some(val) = first_value(obj, &["noiseEmissions", "acousticalNoiseEmission", "noise_dba"]) {
        raw_specs.insert("noise_dba".to_owned(), val.clone());
    }

    if category_slug == "refrigerators" {
        if let Some(val) = first_value(obj, &["totalVolume", "net_capacity_l"]) {
            raw_specs.insert("net_capacity_l".to_owned(), val.clone());
        }
        if let Some(val) = first_value(obj, &["volumeFreshFood", "fridge_capacity_l"]) {
            raw_specs.insert("fridge_capacity_l".to_owned(), val.clone());
        }
        if let Some(val) = first_value(obj, &["volumeFrozen", "freezer_capacity_l"]) {
            raw_specs.insert("freezer_capacity_l".to_owned(), val.clone());
        }
    }

    let (specs, provenance) = filter_eprel_specs(category_slug, &raw_specs)?;

    Some(CanonicalProductPayload {
        source_name: EPREL_SOURCE_NAME.to_owned(),
        external_id,
        gtin,
        brand_slug,
        brand_name,
        model_code,
        category_slug: category_slug.to_owned(),
        name,
        specs: Value::Object(specs),
        provenance: Value::Object(provenance),
        ..Default::default()
    })
}

fn first_string(obj: &Map<String, Value>, keys: &[&str]) -> Option<String> {
    for key in keys {
        match obj.get(*key) {
            Some(Value::String(s)) => {
                let trimmed = s.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_owned());
                }
            }
            Some(Value::Number(n)) => return Some(n.to_string()),
            _ => {}
        }
    }
    None
}

fn first_value<'a>(obj: &'a Map<String, Value>, keys: &[&str]) -> Option<&'a Value> {
    for key in keys {
        if let Some(value) = obj.get(*key).filter(|v| !v.is_null()) {
            return Some(value);
        }
    }
    None
}
