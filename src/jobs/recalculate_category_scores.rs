use laravel::queue::{Queueable, job};

use crate::actions::scoring::recompute_category_scores;

#[derive(Clone, Copy, Debug, Queueable)]
pub struct RecalculateCategoryScoresJob {
    pub category_id: u64,
}

#[job]
impl RecalculateCategoryScoresJob {
    pub async fn handle(self) -> laravel::Result<()> {
        recompute_category_scores(self.category_id).await?;

        Ok(())
    }
}
