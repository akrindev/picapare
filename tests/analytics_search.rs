use app::models::User;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn settings() -> Value {
    json!({
        "ga_enabled": true, "ga_id": "G-A123456789",
        "pixel_enabled": false, "pixel_id": "123456789012345",
        "verification": "abc_DEF-123",
        "description": {"en": "Compare & choose", "id": "Bandingkan produk"},
        "structured_data": true
    })
}

#[laravel::test]
async fn settings_require_admin(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    app.get("/admin/settings").await.assert_redirect_to("/admin/login");
    app.put("/admin/settings").json(settings()).await.assert_unauthorized();
    app.get("/admin/settings").acting_as(&member).await.assert_forbidden();
    app.put("/admin/settings")
        .acting_as(&member)
        .json(settings())
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn saves_settings_without_publishing_disabled_ids(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let page = app
        .get("/admin/settings")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    page.component("Admin/Settings");
    let defaults = page.prop("settings").unwrap();
    assert_eq!(defaults["ga_enabled"], false);
    assert_eq!(defaults["pixel_enabled"], false);
    app.put("/admin/settings")
        .acting_as(&admin)
        .json(settings())
        .await
        .assert_redirect_to("/admin/settings");
    let page = app
        .get("/admin/settings")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    assert_eq!(page.prop("settings"), Some(&settings()));
    let home = app.get("/en").await.assert_ok().assert_inertia();
    assert_eq!(
        home.prop("tracking"),
        Some(&json!({"ga": "G-A123456789", "pixel": null}))
    );
    assert!(page.prop("tracking").is_none_or(Value::is_null));
    Ok(())
}

#[laravel::test]
async fn rejects_invalid_settings_without_overwriting(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    app.put("/admin/settings")
        .acting_as(&admin)
        .json(settings())
        .await
        .assert_redirect();
    for (field, value) in [
        ("ga_id", Value::Null),
        ("ga_id", json!("G-<script>")),
        ("pixel_id", json!("not-an-id")),
        ("verification", json!("<meta name='google-site-verification'>")),
        ("description", json!({"ja": "a".repeat(321)})),
    ] {
        let mut payload = settings();
        payload[field] = value;
        app.put("/admin/settings")
            .acting_as(&admin)
            .json(payload)
            .await
            .assert_invalid(&[field]);
    }
    let page = app.get("/admin/settings").acting_as(&admin).await.assert_inertia();
    assert_eq!(page.prop("settings"), Some(&settings()));
    Ok(())
}
