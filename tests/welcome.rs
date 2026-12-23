use laravel::testing::prelude::*;

#[laravel::test]
async fn root_redirects_to_default_locale_and_renders_welcome_page(app: Application) {
    app.get("/").await.assert_redirect_to("/en");
    app.get("/en").await.assert_ok();
}
