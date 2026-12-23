use app::models::{
    AdminApiToken, AdminPolicy, BlogCategory, BlogPost, BlogStatus, BlogTag, Brand, Category, Comparison, Currency,
    ExchangeRate, Locale, LocalizedText, Product, ProductBenchmark, ProductExternalRef, ProductImage, ProductReview,
    ProductStatus, ProductVariant, ReviewPlatform, SpecDataType, SpecDefinition, SpecGroup, SpecPolarity, SyncRun,
    SyncStatus, User, UserRole, VariantRegionalPrice,
};
use laravel::auth::Authorizable;
use laravel::testing::prelude::*;

#[test]
fn localized_text_resolves_with_deterministic_fallback() {
    let all_present = LocalizedText {
        id: Some("Halo".into()),
        en: Some("Hello".into()),
        ja: Some("こんにちは".into()),
        ar: Some("مرحبا".into()),
    };
    assert_eq!(all_present.resolve(Locale::Id), "Halo");
    assert_eq!(all_present.resolve(Locale::En), "Hello");
    assert_eq!(all_present.resolve(Locale::Ja), "こんにちは");
    assert_eq!(all_present.resolve(Locale::Ar), "مرحبا");

    // Requested `ar` missing -> `en`.
    let missing_ar = LocalizedText {
        id: Some("Bahasa".into()),
        en: Some("English".into()),
        ja: Some("日本語".into()),
        ar: None,
    };
    assert_eq!(missing_ar.resolve(Locale::Ar), "English");

    // Requested `ar` and `en` missing (or blank) -> `id`.
    let missing_en = LocalizedText {
        id: Some("Bahasa".into()),
        en: Some("   ".into()),
        ja: Some("日本語".into()),
        ar: None,
    };
    assert_eq!(missing_en.resolve(Locale::Ar), "Bahasa");

    // Requested `ar`, `en`, and `id` missing -> first non-empty (`ja`).
    let only_ja = LocalizedText {
        id: None,
        en: Some("".into()),
        ja: Some("日本語".into()),
        ar: None,
    };
    assert_eq!(only_ja.resolve(Locale::Ar), "日本語");

    // All empty -> empty string.
    assert_eq!(LocalizedText::default().resolve(Locale::En), "");
}

#[test]
fn currency_minor_decimals_and_locale_direction_match_spec() {
    assert_eq!(Locale::Id.as_str(), "id");
    assert_eq!(Locale::En.as_str(), "en");
    assert_eq!(Locale::Ja.as_str(), "ja");
    assert_eq!(Locale::Ar.as_str(), "ar");

    assert_eq!(Locale::Id.dir(), "ltr");
    assert_eq!(Locale::En.dir(), "ltr");
    assert_eq!(Locale::Ja.dir(), "ltr");
    assert_eq!(Locale::Ar.dir(), "rtl");

    assert_eq!(Locale::from_str_opt("ar"), Some(Locale::Ar));
    assert_eq!(Locale::from_str_opt("JA"), Some(Locale::Ja));
    assert_eq!(Locale::from_str_opt("fr"), None);

    assert_eq!(Currency::Idr.as_str(), "IDR");
    assert_eq!(Currency::Eur.as_str(), "EUR");
    assert_eq!(Currency::Usd.as_str(), "USD");
    assert_eq!(Currency::Jpy.as_str(), "JPY");
    assert_eq!(Currency::Sar.as_str(), "SAR");
    assert_eq!(Currency::Aed.as_str(), "AED");

    assert_eq!(Currency::Idr.minor_decimals(), 0);
    assert_eq!(Currency::Jpy.minor_decimals(), 0);
    assert_eq!(Currency::Usd.minor_decimals(), 2);
    assert_eq!(Currency::Eur.minor_decimals(), 2);
    assert_eq!(Currency::Sar.minor_decimals(), 2);
    assert_eq!(Currency::Aed.minor_decimals(), 2);

    assert_eq!(Currency::from_str_opt("idr"), Some(Currency::Idr));
    assert_eq!(Currency::from_str_opt("SAR"), Some(Currency::Sar));
    assert_eq!(Currency::from_str_opt("GBP"), None);
}

#[laravel::test]
async fn factories_create_connected_product_graph_in_db(app: Application) -> laravel::Result<()> {
    let regular = User::factory().create().await?;
    assert_eq!(regular.role, UserRole::User);
    assert!(!regular.is_admin());
    assert!(!regular.can(AdminPolicy::access, ()).await?);

    let admin = User::factory().admin().create().await?;
    assert_eq!(admin.role, UserRole::Admin);
    assert!(admin.is_admin());
    assert!(admin.can(AdminPolicy::access, ()).await?);

    let user_json = serde_json::to_value(&admin)?;
    assert!(user_json.get("password").is_none());
    assert!(user_json.get("remember_token").is_none());

    let token = AdminApiToken::factory()
        .for_(AdminApiToken::user, &admin)
        .create()
        .await?;
    let token_json = serde_json::to_value(&token)?;
    assert!(token_json.get("token_hash").is_none());
    app.assert_model_exists(&token).await;

    let rate = ExchangeRate::factory().create().await?;
    assert_eq!(rate.base_currency, Currency::Usd);
    app.assert_model_exists(&rate).await;

    let category = Category::factory()
        .state(|category, _| {
            category.name(LocalizedText {
                id: Some("Ponsel".into()),
                en: Some("Smartphones".into()),
                ja: None,
                ar: None,
            })
        })
        .create()
        .await?;
    let brand = Brand::factory().create().await?;

    let spec_group = SpecGroup::factory()
        .for_(SpecGroup::category, &category)
        .create()
        .await?;
    let spec_def = SpecDefinition::factory()
        .for_(SpecDefinition::category, &category)
        .for_(SpecDefinition::spec_group, &spec_group)
        .state(|def, _| def.data_type(SpecDataType::Number).polarity(SpecPolarity::HigherBetter))
        .create()
        .await?;

    let product = Product::factory()
        .for_(Product::category, &category)
        .for_(Product::brand, &brand)
        .create()
        .await?;
    assert_eq!(product.status, ProductStatus::Draft);

    let variant = ProductVariant::factory()
        .for_(ProductVariant::product, &product)
        .default_variant()
        .create()
        .await?;
    assert!(variant.is_default);

    let regional_price = VariantRegionalPrice::factory()
        .for_(VariantRegionalPrice::variant, &variant)
        .state(|price, _| price.currency(Currency::Idr).amount_minor(15_999_000))
        .create()
        .await?;
    assert_eq!(regional_price.currency, Currency::Idr);

    let image = ProductImage::factory()
        .for_(ProductImage::product, &product)
        .primary()
        .create()
        .await?;
    assert!(image.is_primary);
    assert!(image.variant_id.is_none());

    let review = ProductReview::factory()
        .for_(ProductReview::product, &product)
        .state(|review, _| review.platform(ReviewPlatform::Youtube))
        .create()
        .await?;
    assert_eq!(review.platform, ReviewPlatform::Youtube);

    let benchmark = ProductBenchmark::factory()
        .for_(ProductBenchmark::product, &product)
        .for_(ProductBenchmark::variant, &variant)
        .create()
        .await?;
    app.assert_model_exists(&benchmark).await;

    let ext_ref = ProductExternalRef::factory()
        .for_(ProductExternalRef::product, &product)
        .create()
        .await?;
    app.assert_model_exists(&ext_ref).await;

    let sync_run = SyncRun::factory().create().await?;
    assert_eq!(sync_run.status, SyncStatus::Running);

    let comparison = Comparison::factory()
        .for_(Comparison::category, &category)
        .create()
        .await?;
    app.assert_model_exists(&comparison).await;

    let blog_category = BlogCategory::factory().create().await?;
    let blog_tag = BlogTag::factory().create().await?;
    let blog_post = BlogPost::factory()
        .for_(BlogPost::blog_category, &blog_category)
        .for_(BlogPost::author, &admin)
        .has(BlogPost::tags, [&blog_tag])
        .create()
        .await?;
    assert_eq!(blog_post.status, BlogStatus::Draft);
    assert!(blog_post.cover_image_url.is_none());
    assert_eq!(blog_post.tags.len(), 1);

    let loaded_product = Product::query()
        .with((
            Product::category,
            Product::brand,
            Product::variants.with(ProductVariant::regional_prices),
            Product::images,
            Product::reviews,
            Product::benchmarks,
            Product::external_refs,
        ))
        .find_or_fail(product.id)
        .await?;

    assert_eq!(loaded_product.category.name.resolve(Locale::Id), "Ponsel");
    assert_eq!(loaded_product.category.name.resolve(Locale::Ar), "Smartphones");
    assert_eq!(loaded_product.brand.id, brand.id);
    assert_eq!(loaded_product.variants.len(), 1);
    assert_eq!(loaded_product.variants[0].regional_prices.len(), 1);
    assert_eq!(loaded_product.images.len(), 1);
    assert_eq!(loaded_product.reviews.len(), 1);
    assert_eq!(loaded_product.benchmarks.len(), 1);
    assert_eq!(loaded_product.external_refs.len(), 1);
    assert_eq!(spec_def.spec_group_id, spec_group.id);

    Ok(())
}
