use laravel::queue::{Queueable, job};

use crate::actions::ingestion::run_connector;
use crate::actions::media::HttpClient;
use crate::config::picapare::Picapare;
use crate::models::SyncStatus;
use crate::services::ingestion::build_connector;

#[derive(Clone, Debug, Queueable)]
pub struct RunSourceConnectorJob {
    pub connector: String,
}

#[job]
impl RunSourceConnectorJob {
    pub async fn handle(self) -> laravel::Result<()> {
        let connector = build_connector(&self.connector)?;
        let app_config = laravel::config();
        let disk = &app_config.section::<Picapare>().media_disk;
        let run = run_connector(connector.as_ref(), &HttpClient::new(), disk).await?;

        if run.status == SyncStatus::Failed {
            let summary = run.error_summary.unwrap_or_else(|| "connector sync failed".to_owned());
            return Err(laravel::Error::msg(format!(
                "sync connector `{}` failed: {summary}",
                self.connector
            )));
        }

        Ok(())
    }
}
