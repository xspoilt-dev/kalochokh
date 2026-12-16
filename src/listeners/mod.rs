use laravel::event::{Event, listener};

use crate::events::ArticlePublished;
use crate::jobs::distribute_social::DistributeArticleToSocial;
use crate::models::{Article, SocialPlatform};

#[listener]
pub async fn dispatch_social_on_publish(event: Event<ArticlePublished>) -> laravel::Result<()> {
    let Some(article) = Article::find(event.article_id).await? else {
        return Ok(());
    };

    let targets = [
        (article.publish_telegram, SocialPlatform::Telegram),
        (article.publish_facebook, SocialPlatform::Facebook),
        (article.publish_instagram, SocialPlatform::Instagram),
        (article.publish_x, SocialPlatform::X),
    ];

    for (enabled, platform) in targets {
        if enabled {
            DistributeArticleToSocial {
                article_id: article.id,
                platform,
            }
            .dispatch()
            .await?;
        }
    }

    Ok(())
}
