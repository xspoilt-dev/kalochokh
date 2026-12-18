use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::models::{Article, ArticleStatus, LlmProvider};
use crate::services::article_drafting::{self, ArticleDraft};

#[derive(Queueable)]
pub struct WriteArticle {
    pub article_id: u64,
    pub provider_id: u64,
}

#[job]
impl WriteArticle {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(article) = Article::find(self.article_id).await? else {
            return Ok(());
        };
        if article.status != ArticleStatus::PendingReview
            || article.is_ai_assisted
            || article.draft_generation_status.as_deref() != Some("queued")
        {
            return Ok(());
        }
        let result = generate(&article, self.provider_id).await;
        let Some(mut current) = Article::find(article.id).await? else {
            return Ok(());
        };
        if current.status != ArticleStatus::PendingReview
            || current.draft_generation_status.as_deref() != Some("queued")
            || current.updated_at != article.updated_at
        {
            return Ok(());
        }
        match result {
            Ok((draft, image)) => {
                update!(current {
                    cover_image_url: current.cover_image_url.clone().or(image),
                    title: draft.title,
                    summary: draft.summary,
                    body: draft.body,
                    tags: Some(draft.tags),
                    meta_title: Some(draft.meta_title),
                    meta_description: Some(draft.meta_description),
                    social_caption: Some(draft.social_caption),
                    is_ai_assisted: true,
                    draft_generation_status: Some("complete"),
                    draft_generation_error: None::<String>,
                })
                .await?;
            }
            Err(error) => {
                update!(current {
                    draft_generation_status: Some("failed"),
                    draft_generation_error: Some(error),
                })
                .await?;
            }
        }
        Ok(())
    }
}

async fn generate(article: &Article, provider_id: u64) -> Result<(ArticleDraft, Option<String>), String> {
    let provider = LlmProvider::find(provider_id)
        .await
        .map_err(|_| "Could not load provider.")?
        .ok_or("Selected provider no longer exists.")?;
    let facts = article_drafting::source_story(article).await?;
    article_drafting::write(
        &provider,
        &article.title,
        article.source_name.as_deref().unwrap_or("Source"),
        &facts.text,
    )
    .await
    .map(|draft| (draft, facts.image))
}
