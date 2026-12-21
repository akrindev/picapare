use laravel::console::{Console, clap, command};

use crate::actions::exchange_rates::{HttpClient, sync_from_provider};
use crate::actions::ingestion::run_connector;
use crate::config::picapare::Picapare;
use crate::models::SyncStatus;
use crate::services::ingestion::build_connector;

#[derive(Clone, Copy, Debug, Eq, PartialEq, clap::ValueEnum)]
pub enum SyncConnectorArg {
    #[value(name = "exchange_rates")]
    ExchangeRates,
    #[value(name = "eprel")]
    Eprel,
    #[value(name = "structured_feed")]
    StructuredFeed,
}

/// Run an ingestion or exchange-rate sync connector manually.
#[command("picapare:sync")]
pub async fn sync_run(
    /// Connector to run (`exchange_rates`, `eprel`, or `structured_feed`).
    #[arg(value_enum)]
    connector: SyncConnectorArg,
    console: &mut Console,
) -> laravel::Result<u8> {
    let app_config = laravel::config();
    let config = app_config.section::<Picapare>();
    let client = HttpClient::new();

    match connector {
        SyncConnectorArg::ExchangeRates => {
            let count = sync_from_provider(&client, config).await?;
            console.success(format!("Synced {count} exchange rates."));
            Ok(0)
        }
        SyncConnectorArg::Eprel | SyncConnectorArg::StructuredFeed => {
            let name = match connector {
                SyncConnectorArg::Eprel => "eprel",
                SyncConnectorArg::StructuredFeed => "structured_feed",
                SyncConnectorArg::ExchangeRates => unreachable!(),
            };
            let source = build_connector(name)?;
            let run = run_connector(source.as_ref(), &client, &config.media_disk).await?;
            console.line(format!(
                "sync_run={} connector={} status={:?} processed={} created={} updated={} skipped={}",
                run.id,
                run.connector,
                run.status,
                run.items_processed,
                run.items_created,
                run.items_updated,
                run.items_skipped
            ));

            if let Some(summary) = &run.error_summary {
                console.warn(summary);
            }

            if run.status == SyncStatus::Failed { Ok(1) } else { Ok(0) }
        }
    }
}
