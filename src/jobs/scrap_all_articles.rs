use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::models::NewsSource;
use crate::services::news_scrap;

#[derive(Queueable)]
pub struct ScrapAllArticles {
    pub source_id: u64,
    #[serde(default)]
    pub provider_id: Option<u64>,
}

#[job]
impl ScrapAllArticles {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(mut source) = NewsSource::find(self.source_id).await? else {
            return Ok(());
        };
        if !source.is_active {
            return Ok(());
        }
        match news_scrap::discover(&source, usize::MAX).await {
            Ok(entries) => {
                news_scrap::import(&mut source, entries, self.provider_id).await?;
            }
            Err(_) => {
                update!(source {
                    last_fetched_at: Some(laravel::now()),
                    last_error: Some("Full source scan failed. Check the source configuration."),
                })
                .await?;
            }
        }
        Ok(())
    }
}
