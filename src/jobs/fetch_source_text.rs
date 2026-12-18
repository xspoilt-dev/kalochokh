use crate::models::Article;
use crate::services::{article_drafting::source_story, news_scrap::is_source_lead};
use laravel::model::update;
use laravel::queue::{Queueable, job};

#[derive(Queueable)]
pub struct FetchSourceText {
    pub article_id: u64,
}

#[job]
impl FetchSourceText {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(article) = Article::find(self.article_id).await? else {
            return Ok(());
        };
        if article.source_text.is_some() || !is_source_lead(&article) || article.draft_generation_status.is_some() {
            return Ok(());
        }
        // The editor retries missing text on demand if the source was unavailable.
        if let Ok(story) = source_story(&article).await
            && let Some(mut current) = Article::find(self.article_id).await?
            && current.source_url == article.source_url
            && current.draft_generation_status.is_none()
            && current.source_text.is_none()
            && is_source_lead(&current)
        {
            update!(current {
                source_text: Some(story.text),
                cover_image_url: current.cover_image_url.clone().or(story.image)
            })
            .await?;
        }
        Ok(())
    }
}
