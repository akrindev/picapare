use app::actions::review_search::{ReviewSearchQuery, search_reviews};
use app::config::picapare::Picapare;
use app::models::{Brand, Category, LocalizedText, Product, ReviewPlatform, User};
use laravel::config::Env;
use laravel::http::Method;
use laravel::http::client::{self, Request};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn app_with_missing_key() -> Application {
    app::testing::configure()
        .with_envs([
            ("PICAPARE_REVIEW_SEARCH_PROVIDER", "serper"),
            ("PICAPARE_REVIEW_SEARCH_API_KEY", ""),
        ])
        .create()
}

fn app_with_serper() -> Application {
    app::testing::configure()
        .with_envs([
            ("PICAPARE_REVIEW_SEARCH_PROVIDER", "serper"),
            ("PICAPARE_REVIEW_SEARCH_API_KEY", "test-serper-key"),
            ("PICAPARE_REVIEW_SEARCH_CACHE_HOURS", "24"),
        ])
        .create()
}

async fn seed_product() -> laravel::Result<Product> {
    let category = create!(Category {
        slug: "smartphones",
        name: (LocalizedText {
            en: Some("Smartphones".to_owned()),
            ..Default::default()
        }),
        is_comparable: true,
        scoring_presets: json!([]),
        sort_order: 1,
    })
    .await?;

    let brand = Brand::factory().create().await?;

    create!(Product {
        category_id: category.id,
        brand_id: brand.id,
        name: "Galaxy S25 Ultra",
        canonical_key: "samsung:galaxy-s25-ultra",
        slug: "galaxy-s25-ultra",
        model_code: "SM-S938B",
        base_specs: json!({}),
        spec_provenance: json!({}),
    })
    .await
}

#[laravel::test]
async fn guest_and_non_admin_are_blocked_from_review_search(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let product = seed_product().await?;
    let url = format!("/admin/products/{}/reviews/search?q=galaxy", product.id);

    app.get(&url).await.assert_redirect_to("/admin/login");
    app.get(&url)
        .header("accept", "application/json")
        .await
        .assert_unauthorized();

    app.get(&url).acting_as(&member).await.assert_forbidden();

    Ok(())
}

#[laravel::test(app = app_with_missing_key)]
async fn review_search_returns_422_when_api_key_missing(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let product = seed_product().await?;
    let url = format!("/admin/products/{}/reviews/search?q=galaxy", product.id);

    let response = app
        .get(&url)
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;

    response.assert_unprocessable();
    let body: Value = response.json();
    let message = body["message"].as_str().unwrap_or_default().to_ascii_lowercase();
    assert!(
        message.contains("api key") || message.contains("picapare_review_search_api_key"),
        "expected missing API key message, got: {body}"
    );

    Ok(())
}

#[laravel::test(app = app_with_serper)]
async fn review_search_parses_serper_youtube_and_tavily_dedups_and_caches_24h(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let product = seed_product().await?;

    let http = client::fake()
        .with(
            "google.serper.dev/videos*",
            json!({
                "videos": [
                    {
                        "title": "Galaxy S25 Ultra Long-Term Review",
                        "link": "https://youtu.be/abc123XYZ00?si=sharetoken",
                        "channel": "MKBHD",
                        "imageUrl": "https://cdn.example.com/s25.jpg"
                    },
                    {
                        "title": "Galaxy S25 Ultra Duplicate",
                        "link": "https://www.youtube.com/watch?v=abc123XYZ00&utm_source=search",
                        "channel": "MKBHD"
                    },
                    {
                        "title": "Quick Camera Test",
                        "link": "https://www.tiktok.com/@techlab/video/7400000000000000001?is_from_webapp=1",
                        "source": "TechLab"
                    },
                    {
                        "title": "Bad Scheme Ignored",
                        "link": "javascript:alert(1)"
                    }
                ]
            }),
        )
        .with(
            "www.googleapis.com/youtube/v3/search*",
            json!({
                "items": [
                    {
                        "id": { "videoId": "ytVid000001" },
                        "snippet": {
                            "title": "YT Review 1",
                            "channelTitle": "Dave2D",
                            "thumbnails": {
                                "high": { "url": "https://i.ytimg.com/vi/ytVid000001/hqdefault.jpg" }
                            }
                        }
                    },
                    {
                        "id": { "videoId": "ytVid000001" },
                        "snippet": {
                            "title": "YT Duplicate",
                            "channelTitle": "Dave2D"
                        }
                    }
                ]
            }),
        )
        .with(
            "api.tavily.com/search*",
            json!({
                "results": [
                    {
                        "title": "Written Verdict",
                        "url": "https://example.com/reviews/s25?utm_source=newsletter&page=2",
                        "author": "Jane Reviewer"
                    },
                    {
                        "title": "Written Verdict Dup",
                        "url": "https://example.com/reviews/s25?page=2&fbclid=xyz"
                    },
                    {
                        "title": "IG Reel Check",
                        "url": "https://www.instagram.com/reels/C8AbCdEf123/?igsh=abc"
                    }
                ]
            }),
        )
        .prevent_stray_requests();

    // Blank q defaults to "{product.name} review"
    let url = format!("/admin/products/{}/reviews/search?q=&platform=&locale=", product.id);

    let first = app
        .get(&url)
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;
    first.assert_ok();
    first.assert_json(json!({
        "provider": "serper",
        "query": "Galaxy S25 Ultra review",
        "cached": false,
        "ttlHours": 24,
        "results": [
            {
                "platform": "youtube",
                "url": "https://youtu.be/abc123XYZ00?si=sharetoken",
                "canonicalUrl": "https://www.youtube.com/watch?v=abc123XYZ00",
                "embedId": "abc123XYZ00",
                "title": "Galaxy S25 Ultra Long-Term Review",
                "creatorName": "MKBHD",
                "thumbnailUrl": "https://cdn.example.com/s25.jpg"
            },
            {
                "platform": "tiktok",
                "url": "https://www.tiktok.com/@techlab/video/7400000000000000001?is_from_webapp=1",
                "canonicalUrl": "https://www.tiktok.com/@techlab/video/7400000000000000001",
                "embedId": "7400000000000000001",
                "title": "Quick Camera Test",
                "creatorName": "TechLab",
                "thumbnailUrl": null
            }
        ]
    }));
    first.assert_json_count_at("results", 2);
    http.assert_sent_count(1);
    http.assert_sent(|req: &Request| {
        req.method() == Method::POST
            && req.url() == "https://google.serper.dev/videos"
            && req.has_header("x-api-key", "test-serper-key")
            && req.data()["q"] == "Galaxy S25 Ultra review"
    });

    // Second call hits 24-hour cache with zero extra outbound HTTP calls
    let second = app
        .get(&url)
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;
    second.assert_ok();
    second.assert_json_path("cached", true);
    second.assert_json_path("ttlHours", 24);
    second.assert_json_count_at("results", 2);
    http.assert_sent_count(1);

    // After 25 hours, cache expires and outbound provider is called again
    app.travel(25.hours());
    let third = app
        .get(&url)
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;
    third.assert_ok();
    third.assert_json_path("cached", false);
    third.assert_json_count_at("results", 2);
    http.assert_sent_count(2);

    // Verify YouTube provider parsing + dedup + cache
    let client = client::Client::new();
    let youtube_config = Picapare::from_env(&Env::from_iter([
        ("PICAPARE_REVIEW_SEARCH_PROVIDER", "youtube"),
        ("PICAPARE_REVIEW_SEARCH_API_KEY", "test-yt-key"),
    ]));
    let yt_first = search_reviews(
        ReviewSearchQuery {
            query: "Galaxy S25 Ultra review".to_owned(),
            platform: Some(ReviewPlatform::Youtube),
            locale: Some("en".to_owned()),
            limit: 5,
        },
        &client,
        &youtube_config,
    )
    .await?;
    assert_eq!(yt_first.provider, "youtube");
    assert!(!yt_first.cached);
    assert_eq!(yt_first.ttl_hours, 24);
    assert_eq!(yt_first.results.len(), 1);
    assert_eq!(yt_first.results[0].platform, ReviewPlatform::Youtube);
    assert_eq!(
        yt_first.results[0].canonical_url,
        "https://www.youtube.com/watch?v=ytVid000001"
    );
    assert_eq!(yt_first.results[0].embed_id.as_deref(), Some("ytVid000001"));
    assert_eq!(yt_first.results[0].creator_name.as_deref(), Some("Dave2D"));
    http.assert_sent_count(3);
    http.assert_sent(|req: &Request| {
        req.method() == Method::GET
            && req.url().contains("www.googleapis.com/youtube/v3/search")
            && req.url().contains("key=test-yt-key")
            && req.url().contains("relevanceLanguage=en")
    });

    let yt_second = search_reviews(
        ReviewSearchQuery {
            query: "  galaxy   s25 ultra REVIEW ".to_owned(),
            platform: Some(ReviewPlatform::Youtube),
            locale: Some("EN".to_owned()),
            limit: 5,
        },
        &client,
        &youtube_config,
    )
    .await?;
    assert!(yt_second.cached);
    assert_eq!(yt_second.results.len(), 1);
    http.assert_sent_count(3);

    // Verify Tavily provider parsing + dedup + cache
    let tavily_config = Picapare::from_env(&Env::from_iter([
        ("PICAPARE_REVIEW_SEARCH_PROVIDER", "tavily"),
        ("PICAPARE_REVIEW_SEARCH_API_KEY", "test-tavily-key"),
    ]));
    let tavily_first = search_reviews(
        ReviewSearchQuery {
            query: "Galaxy S25 Ultra review".to_owned(),
            platform: None,
            locale: None,
            limit: 10,
        },
        &client,
        &tavily_config,
    )
    .await?;
    assert_eq!(tavily_first.provider, "tavily");
    assert!(!tavily_first.cached);
    assert_eq!(tavily_first.results.len(), 2);
    assert_eq!(tavily_first.results[0].platform, ReviewPlatform::Article);
    assert_eq!(
        tavily_first.results[0].canonical_url,
        "https://example.com/reviews/s25?page=2"
    );
    assert_eq!(tavily_first.results[0].creator_name.as_deref(), Some("Jane Reviewer"));
    assert_eq!(tavily_first.results[1].platform, ReviewPlatform::Instagram);
    assert_eq!(
        tavily_first.results[1].canonical_url,
        "https://www.instagram.com/reel/C8AbCdEf123/"
    );
    assert_eq!(tavily_first.results[1].embed_id.as_deref(), Some("C8AbCdEf123"));
    http.assert_sent_count(4);
    http.assert_sent(|req: &Request| {
        req.method() == Method::POST
            && req.url() == "https://api.tavily.com/search"
            && req.has_header("authorization", "Bearer test-tavily-key")
    });

    Ok(())
}

#[laravel::test(app = app_with_serper)]
async fn review_search_does_not_cache_provider_errors(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let product = seed_product().await?;

    let http = client::fake()
        .with(
            "google.serper.dev/videos*",
            client::sequence().push(503).push(json!({
                "videos": [
                    {
                        "title": "Recovered Review",
                        "link": "https://www.youtube.com/watch?v=recover1234",
                        "channel": "Tech Channel"
                    }
                ]
            })),
        )
        .prevent_stray_requests();

    let url = format!("/admin/products/{}/reviews/search?q=galaxy+review", product.id);

    app.get(&url)
        .acting_as(&admin)
        .header("accept", "application/json")
        .await
        .assert_internal_server_error();
    http.assert_sent_count(1);

    let retry = app
        .get(&url)
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;
    retry.assert_ok();
    retry.assert_json_path("cached", false);
    retry.assert_json_count_at("results", 1);
    http.assert_sent_count(2);

    Ok(())
}
