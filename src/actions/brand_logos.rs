use crate::models::Brand;

pub const BUNDLED_LOGO_SLUGS: &[&str] = &[
    "8849",
    "acer",
    "agm",
    "ai",
    "alcatel",
    "alienware",
    "allview",
    "amana",
    "amazon",
    "amd",
    "amoi",
    "aorus",
    "apple",
    "archos",
    "arctic-king",
    "asko",
    "asus",
    "at-t",
    "avallon",
    "avanti",
    "beko",
    "benco",
    "benefon",
    "benq",
    "benq-siemens",
    "bertazzoni",
    "bevoi",
    "bird",
    "black-decker",
    "blackberry",
    "blackview",
    "blaze",
    "blomberg",
    "blu",
    "blue-star",
    "bosch",
    "bq",
    "bud-light",
    "budweiser",
    "ca-lefort",
    "casio",
    "cat",
    "celkon",
    "char-broil",
    "chuwi",
    "cmf",
    "colorful",
    "comfee",
    "conserv",
    "conservator",
    "contoure",
    "coolpad",
    "cosmo",
    "crosley",
    "cubot",
    "cuisinart",
    "dacor",
    "danby",
    "dcs",
    "deep-gaming",
    "dell",
    "denver",
    "dometic",
    "doogee",
    "dynabook",
    "edgestar",
    "electrolux",
    "element",
    "elica",
    "emerson",
    "emporia",
    "energizer",
    "equator",
    "ericsson",
    "eten",
    "euhomy",
    "fairphone",
    "farberware",
    "fdv",
    "fhiaba",
    "finlux",
    "fisher-paykel",
    "forno",
    "forza",
    "framework",
    "freeyond",
    "fridgemaster",
    "frigidaire",
    "fujitsu",
    "fujitsu-siemens",
    "fulgor-milano",
    "funiki",
    "gaggenau",
    "galanz",
    "garmin-asus",
    "gasland",
    "ge",
    "genuine-comfort",
    "geo",
    "gigabyte",
    "gionee",
    "gladiator",
    "google",
    "gorenje",
    "haier",
    "hamilton-beach",
    "helio",
    "hisense",
    "hmd",
    "honeywell",
    "honor",
    "hotpoint",
    "hp",
    "htc",
    "huawei",
    "i-mate",
    "i-mobile",
    "icemobile",
    "icepure",
    "igloo",
    "ikall",
    "ikea",
    "ilve",
    "infinix",
    "inq",
    "insignia",
    "intel",
    "intex",
    "iqoo",
    "itel",
    "jenn-air",
    "jio",
    "jolla",
    "kalamazoo-outdoor-gourmet",
    "karbonn",
    "kegco",
    "kenmore",
    "keystone",
    "kitchenaid",
    "koolatron",
    "koolmore",
    "kostch",
    "kucht",
    "kyocera",
    "lava",
    "leeco",
    "lenovo",
    "letv",
    "lg",
    "liebherr",
    "loewe",
    "lyf",
    "lynx",
    "mabe",
    "magic-chef",
    "mainstays",
    "marathon",
    "marvel",
    "maxwest",
    "maytag",
    "mechrevo",
    "medion",
    "meizu",
    "microchill",
    "microfridge",
    "micromax",
    "microsoft",
    "midea",
    "miele",
    "minimal",
    "mitac",
    "mitsubishi",
    "monogram",
    "montgomery-ward",
    "mora",
    "motorola",
    "mountain-dew",
    "msi",
    "nec",
    "neonode",
    "newage-products",
    "newair",
    "nokia",
    "nothing",
    "nubia",
    "nvidia",
    "o2",
    "oneplus",
    "oppo",
    "orange",
    "oscal",
    "oukitel",
    "palm",
    "panasonic",
    "pantech",
    "pepsi",
    "perlick",
    "philips",
    "poco",
    "porter-charles",
    "premium-levella",
    "prestigio",
    "primebook",
    "prixton",
    "proton",
    "qmobile",
    "qtek",
    "razer",
    "rca",
    "realme",
    "redmagic",
    "redmi",
    "roomwell",
    "royole",
    "sagem",
    "samsung",
    "sansui",
    "sapphire",
    "sceptre",
    "sendo",
    "sharp",
    "siemens",
    "silhouette",
    "sks",
    "smad",
    "smeg",
    "sonim",
    "sony",
    "sony-ericsson",
    "stirling",
    "sub-zero",
    "summit",
    "sunbeam",
    "symphony",
    "t-mobile",
    "tcl",
    "tecno",
    "telit",
    "thermador",
    "thomson",
    "thor-kitchen",
    "thunderobot",
    "thuraya",
    "toshiba",
    "true-refrigeration",
    "tuxedo",
    "tytus",
    "u-line",
    "ulefone",
    "umidigi",
    "unique",
    "upstreman",
    "urban-bonfire",
    "vaio",
    "vant",
    "verona",
    "vertu",
    "verykool",
    "viking",
    "vitara",
    "vivo",
    "vk-mobile",
    "vodafone",
    "walton",
    "west-bend",
    "whirlpool",
    "wiko",
    "xiaomi",
    "xo",
    "xolo",
    "yeego",
    "yezz",
    "yota",
    "yu",
    "zephyr",
    "zline",
    "zte",
];

pub fn canonical_logo_slug(slug: &str) -> Option<&'static str> {
    let normalized = slug.trim().to_ascii_lowercase();
    let aliased = match normalized.as_str() {
        "bertazzonii" => "bertazzoni",
        "cellara-by-element" => "element",
        "crosley-professional" => "crosley",
        "danby-designer"
        | "danby-diplomat"
        | "danby-one-plug"
        | "danby-or-danby-designer"
        | "danby-or-danby-designer-or-danby-premiere-or-danby-diplomat" => "danby",
        "dynabook-toshiba" => "dynabook",
        "frigiaire" | "frigidaire-gallery" => "frigidaire",
        "ge-profile" => "ge",
        "hamilton-beach-commercial" => "hamilton-beach",
        "jennair" => "jenn-air",
        "kitchen-aid" => "kitchenaid",
        "lg-signature" => "lg",
        "microfridge-safe-plug-or-microfridge-safe-plug-by-danby-or-micro-fridge-with-safe-plug-by-danby-or-m" => {
            "microfridge"
        }
        "newage" | "newage-products-inc" => "newage-products",
        "samaung" => "samsung",
        "signature-kitchen-suite" => "sks",
        "silhouette-professional" => "silhouette",
        "smeg-spa" => "smeg",
        "thorkitchen" => "thor-kitchen",
        "true-manufacturing-company-inc" => "true-refrigeration",
        "viking-range-llc" => "viking",
        "westbend" => "west-bend",
        other => other,
    };

    BUNDLED_LOGO_SLUGS
        .binary_search(&aliased)
        .ok()
        .map(|idx| BUNDLED_LOGO_SLUGS[idx])
}

pub fn bundled_logo_url(slug: &str) -> Option<String> {
    canonical_logo_slug(slug).map(|canonical| format!("/images/brands/{canonical}.webp"))
}

pub fn resolve_logo_url(brand: &Brand) -> Option<String> {
    resolve_logo_url_for(&brand.slug, brand.logo_url.as_deref())
}

fn resolve_logo_url_for(slug: &str, logo_url: Option<&str>) -> Option<String> {
    if let Some(url) = logo_url.map(str::trim).filter(|url| !url.is_empty()) {
        return Some(url.to_owned());
    }

    bundled_logo_url(slug)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    use super::*;

    #[test]
    fn bundled_logo_slugs_are_sorted_unique_and_match_public_assets() {
        for pair in BUNDLED_LOGO_SLUGS.windows(2) {
            assert!(
                pair[0] < pair[1],
                "BUNDLED_LOGO_SLUGS must be strictly sorted and unique: {} >= {}",
                pair[0],
                pair[1]
            );
        }

        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("public/images/brands");
        for slug in BUNDLED_LOGO_SLUGS {
            let expected_url = format!("/images/brands/{slug}.webp");
            assert_eq!(bundled_logo_url(slug).as_deref(), Some(expected_url.as_str()));
            assert!(
                dir.join(format!("{slug}.webp")).is_file(),
                "missing logo file for {slug}"
            );
        }

        let listed: BTreeSet<&str> = BUNDLED_LOGO_SLUGS.iter().copied().collect();
        for entry in fs::read_dir(&dir).expect("read public/images/brands") {
            let path = entry.expect("dir entry").path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("webp") {
                let stem = path.file_stem().and_then(|s| s.to_str()).expect("utf-8 stem");
                assert!(listed.contains(stem), "orphan logo asset not listed: {stem}.webp");
            }
        }
    }

    #[test]
    fn aliases_unknown_slugs_and_explicit_logo_url_override_behave_as_expected() {
        assert_eq!(
            bundled_logo_url("samaung").as_deref(),
            Some("/images/brands/samsung.webp")
        );
        assert_eq!(
            bundled_logo_url("lg-signature").as_deref(),
            Some("/images/brands/lg.webp")
        );
        assert_eq!(
            bundled_logo_url("frigidaire-gallery").as_deref(),
            Some("/images/brands/frigidaire.webp")
        );
        assert_eq!(
            bundled_logo_url("signature-kitchen-suite").as_deref(),
            Some("/images/brands/sks.webp")
        );
        assert_eq!(bundled_logo_url("acme"), None);

        assert_eq!(
            resolve_logo_url_for("apple", Some("  /custom/apple.webp  ")).as_deref(),
            Some("/custom/apple.webp")
        );
        assert_eq!(
            resolve_logo_url_for("apple", Some("   ")).as_deref(),
            Some("/images/brands/apple.webp")
        );
        assert_eq!(
            resolve_logo_url_for("apple", None).as_deref(),
            Some("/images/brands/apple.webp")
        );
    }
}
