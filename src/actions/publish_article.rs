use laravel::model::update;

use crate::events::ArticlePublished;
use crate::models::{Article, ArticleStatus};

pub async fn publish_to_web(article: Article) -> laravel::Result<Article> {
    publish(article, true).await
}

pub async fn publish_article(article: Article) -> laravel::Result<Article> {
    let web = article.publish_web
        || (article.status != ArticleStatus::Published
            && !article.publish_telegram
            && !article.publish_facebook
            && !article.publish_instagram
            && !article.publish_x);
    publish(article, web).await
}

async fn publish(article: Article, publish_web: bool) -> laravel::Result<Article> {
    let published_at = article.published_at.unwrap_or_else(|| laravel::now().timestamp());
    let was_already_published = article.status == ArticleStatus::Published;

    let mut article = article;
    update!(article {
        status: ArticleStatus::Published,
        publish_web,
        scheduled_at: None::<laravel::time::Timestamp>,
        published_at: Some(published_at),
    })
    .await?;

    if !was_already_published {
        ArticlePublished { article_id: article.id }.dispatch().await?;
    }

    Ok(article)
}
