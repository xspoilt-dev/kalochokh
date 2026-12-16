use laravel::queue::{Queueable, job};

use crate::models::{Article, ArticleStatus, SocialPlatform};
use crate::services::social;

#[derive(Queueable)]
pub struct DistributeArticleToSocial {
    pub article_id: u64,
    pub platform: SocialPlatform,
}

#[job]
impl DistributeArticleToSocial {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(article) = Article::find(self.article_id).await? else {
            return Ok(());
        };

        if article.status != ArticleStatus::Published {
            return Ok(());
        }

        social::dispatch_to_platform(&article, self.platform).await?;

        Ok(())
    }
}
