use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::publish_article;
use crate::models::{Article, ArticlePolicy, ArticleStatus, User};

pub async fn store(Authenticated(user): Authenticated<User>, article: Article) -> laravel::Result<Redirect> {
    user.authorize(ArticlePolicy::publish, ()).await?;

    if article.body.trim().is_empty() || crate::services::news_scrap::untouched_source(&article) {
        inertia::flash(
            "toast",
            "Open the editor and save a report before publishing this import.",
        )?;
        return Ok(Redirect::to(format!("/cp/articles/{}/edit", article.id)));
    }
    publish_article(article).await?;
    inertia::flash("toast", "Article published.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut article: Article) -> laravel::Result<Redirect> {
    user.authorize(ArticlePolicy::publish, ()).await?;

    update!(article {
        status: ArticleStatus::Draft,
        scheduled_at: None::<laravel::time::Timestamp>,
    })
    .await?;

    inertia::flash("toast", "Article unpublished and moved to drafts.")?;

    Ok(Redirect::back())
}
