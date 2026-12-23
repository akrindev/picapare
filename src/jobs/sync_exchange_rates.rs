use laravel::queue::{Queueable, job};

use crate::actions::exchange_rates::{HttpClient, sync_from_provider};
use crate::config::picapare::Picapare;

#[derive(Clone, Copy, Debug, Default, Queueable)]
pub struct SyncExchangeRatesJob;

#[job]
impl SyncExchangeRatesJob {
    pub async fn handle(self) -> laravel::Result<()> {
        let app_config = laravel::config();
        let config = app_config.section::<Picapare>();
        sync_from_provider(&HttpClient::new(), config).await?;

        Ok(())
    }
}
