use laravel::inertia;
use laravel::prelude::*;

use crate::jobs::distribute_social::DistributeArticleToSocial;
use crate::models::{Article, ArticlePolicy, ArticleStatus, SocialPlatform, User};

#[laravel::input]
#[validate(authenticated)]
pub struct DispatchSocialInput {
    pub platform: Option<SocialPlatform>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    article: Article,
    Valid(input): Valid<DispatchSocialInput>,
) -> laravel::Result<Redirect> {
    user.authorize(ArticlePolicy::publish, ()).await?;

    if article.status != ArticleStatus::Published {
        inertia::flash("toast", "Publish the article before sharing it on social media.")?;
        return Ok(Redirect::back());
    }

    if let Some(platform) = input.platform {
        DistributeArticleToSocial {
            article_id: article.id,
            platform,
        }
        .dispatch()
        .await?;
    } else {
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
    }

    inertia::flash("toast", "Social posts queued.")?;
    Ok(Redirect::back())
}
