mod admin_create;
mod inspire;
mod mcp_serve;
mod sync_run;
mod token_create;

use laravel::schedule::{self, Schedule};

use crate::jobs::{RunSourceConnectorJob, SyncExchangeRatesJob};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.job(SyncExchangeRatesJob).daily();
    schedule
        .job(RunSourceConnectorJob {
            connector: "structured_feed".to_owned(),
        })
        .daily();
    schedule
        .job(RunSourceConnectorJob {
            connector: "eprel".to_owned(),
        })
        .weekly();
}
