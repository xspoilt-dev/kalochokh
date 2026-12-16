use laravel::model::update;

use crate::events::ArticlePublished;
use crate::models::{Article, ArticleStatus};

pub async fn publish_article(article: Article) -> laravel::Result<Article> {
    let published_at = article.published_at.unwrap_or_else(|| laravel::now().timestamp());
    let was_already_published = article.status == ArticleStatus::Published;

    let mut article = article;
    update!(article {
        status: ArticleStatus::Published,
        scheduled_at: None::<laravel::time::Timestamp>,
        published_at: Some(published_at),
    })
    .await?;

    if !was_already_published {
        ArticlePublished { article_id: article.id }.dispatch().await?;
    }

    Ok(article)
}
