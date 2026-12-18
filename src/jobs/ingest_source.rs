use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::models::{NewsSource, SourceType};
use crate::services::news_scrap;

#[derive(Queueable)]
pub struct IngestSource {
    pub source_id: u64,
}

#[job]
impl IngestSource {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(mut source) = NewsSource::find(self.source_id).await? else {
            return Ok(());
        };

        if !source.is_active {
            return Ok(());
        }

        if source.source_type == SourceType::Manual {
            return Ok(());
        }
        let entries = match news_scrap::discover(&source, 5).await {
            Ok(items) => items,
            Err(err) => {
                update!(source {
                    last_fetched_at: Some(laravel::now()),
                    last_error: Some(err.to_string()),
                })
                .await?;
                return Ok(());
            }
        };

        news_scrap::import(&mut source, entries, None).await?;
        Ok(())
    }
}
