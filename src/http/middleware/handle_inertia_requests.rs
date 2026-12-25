use laravel::inertia::{self, Props, RootPage, props};
use laravel::prelude::*;
use laravel::view::{Html, ViewData};

use crate::actions::catalog::{load_category_tree, load_last_fx_sync};
use crate::actions::exchange_rates::load_shared_rate_map;
use crate::actions::localization::{ResolvedPreferences, resolve_from_request};
use crate::actions::site_settings;
use crate::config::picapare::Picapare;
use crate::models::Locale;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let prefs = request.extension::<ResolvedPreferences>().copied().unwrap_or_else(|| {
            let app_config = laravel::config();
            let config = app_config.section::<Picapare>();
            resolve_from_request(request, config)
        });
        let exchange_rates = load_shared_rate_map().await?;
        let last_fx_sync = load_last_fx_sync().await?;
        let categories = load_category_tree(prefs.locale).await?;
        let tracking = if request
            .path()
            .split('/')
            .nth(1)
            .and_then(Locale::from_str_opt)
            .is_some()
        {
            Some(site_settings::load().await?.tracking())
        } else {
            None
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            locale => prefs.locale.as_str(),
            dir => prefs.dir,
            currency => prefs.currency.as_str(),
            exchangeRates => exchange_rates,
            lastFxSync => last_fx_sync,
            categories => categories,
            tracking => tracking,
        })
    }

    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        let locale = page
            .view_data()
            .get("locale")
            .or_else(|| page.page().props.get("locale"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("en");

        let dir = page
            .view_data()
            .get("dir")
            .or_else(|| page.page().props.get("dir"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or_else(|| Locale::from_str_opt(locale).map_or("ltr", |resolved| resolved.dir()));

        let mut data = ViewData::new();
        for (key, value) in page.view_data() {
            data.insert(key.as_str(), value);
        }
        data.insert("page", page.page());
        data.insert("locale", locale);
        data.insert("dir", dir);

        laravel::view::view("app", data)
            .with_html("inertia", page.body())
            .with_html("inertia_head", page.head())
            .render()
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
