use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::catalog::load_last_fx_sync;
use crate::actions::exchange_rates::sync_with_run;
use crate::actions::ingestion::run_connector;
use crate::actions::media::HttpClient;
use crate::config::picapare::Picapare;
use crate::http::handlers::admin::error_on_field;
use crate::jobs::{RunSourceConnectorJob, SyncExchangeRatesJob};
use crate::models::{AdminPolicy, ExchangeRate, SyncRun};
use crate::services::ingestion::build_connector;

fn default_sync_mode() -> String {
    "sync".to_owned()
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage))]
pub struct TriggerSyncInput {
    #[validate(required, one_of(["exchange_rates", "eprel", "structured_feed"]))]
    pub connector: String,
    #[serde(default = "default_sync_mode")]
    #[validate(required, one_of(["sync", "queue"]))]
    pub mode: String,
}

pub async fn index() -> laravel::Result<Page> {
    let app_config = laravel::config();
    let config = app_config.section::<Picapare>();

    let sync_runs: Vec<_> = SyncRun::query()
        .order_by(SyncRun::started_at.desc())
        .order_by(SyncRun::id.desc())
        .limit(50)
        .get()
        .await?
        .into_iter()
        .map(|run| {
            json!({
                "id": run.id,
                "connector": run.connector,
                "status": run.status,
                "startedAt": run.started_at.to_string(),
                "finishedAt": run.finished_at.map(|ts| ts.to_string()),
                "itemsProcessed": run.items_processed,
                "itemsCreated": run.items_created,
                "itemsUpdated": run.items_updated,
                "itemsSkipped": run.items_skipped,
                "errorSummary": run.error_summary,
            })
        })
        .collect();

    let exchange_rates: Vec<_> = ExchangeRate::query()
        .order_by(ExchangeRate::target_currency.asc())
        .get()
        .await?
        .into_iter()
        .map(|row| {
            json!({
                "baseCurrency": row.base_currency,
                "targetCurrency": row.target_currency,
                "rate": row.rate.normalized().to_string(),
                "source": row.source,
                "fetchedAt": row.fetched_at.to_string(),
            })
        })
        .collect();

    let last_fx_sync = load_last_fx_sync().await?;
    let connectors = json!([
        {
            "key": "exchange_rates",
            "label": "Exchange Rates (FX)",
            "enrichOnly": false,
            "configuredSource": config.fx_api_url,
        },
        {
            "key": "eprel",
            "label": "EU EPREL (Smart TV & Refrigerators)",
            "enrichOnly": true,
            "configuredSource": config.eprel_api_base,
        },
        {
            "key": "structured_feed",
            "label": "Structured Feed",
            "enrichOnly": false,
            "configuredSource": config.feed_source,
        },
    ]);

    Ok(inertia::render(
        "Admin/Sync/Index",
        props! {
            syncRuns => sync_runs,
            exchangeRates => exchange_rates,
            lastFxSync => last_fx_sync,
            connectors => connectors,
        },
    ))
}

pub async fn store(Valid(form): Valid<TriggerSyncInput>) -> laravel::Result<Redirect> {
    if form.mode == "queue" {
        if form.connector == "exchange_rates" {
            SyncExchangeRatesJob.dispatch().await?;
        } else {
            (RunSourceConnectorJob {
                connector: form.connector.clone(),
            })
            .dispatch()
            .await?;
        }
        inertia::flash("toast", format!("Queued `{}` sync job.", form.connector))?;
        return Ok(redirect!(index));
    }

    let client = HttpClient::new();
    let app_config = laravel::config();
    let config = app_config.section::<Picapare>();

    let run = if form.connector == "exchange_rates" {
        sync_with_run(&client, config).await?
    } else {
        let source = build_connector(&form.connector).map_err(|err| error_on_field("connector", err))?;
        run_connector(source.as_ref(), &client, &config.media_disk).await?
    };

    inertia::flash(
        "toast",
        format!(
            "Sync `{}` finished ({:?}): {} created, {} updated, {} skipped.",
            run.connector, run.status, run.items_created, run.items_updated, run.items_skipped
        ),
    )?;

    Ok(redirect!(index))
}
