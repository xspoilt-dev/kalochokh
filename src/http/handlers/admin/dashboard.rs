use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Article, ArticlePolicy, ArticleStatus, User};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ArticlePolicy::manage, ()).await?;
    head::merge(Head::new().title("Newsroom").hidden_from_robots());

    if !user.can_publish() {
        let articles = Article::query()
            .with(Article::category)
            .filter(Article::author_id.eq(user.id))
            .order_by(Article::updated_at.desc())
            .order_by(Article::id.desc())
            .limit(12)
            .get()
            .await?;
        return Ok(inertia::render("Cp/Dashboard", props! {recentArticles => articles}));
    }

    let scheduled = Article::query()
        .with(Article::category)
        .filter(Article::status.eq(ArticleStatus::Scheduled))
        .order_by(Article::scheduled_at.asc())
        .order_by(Article::id.asc())
        .limit(6)
        .get()
        .await?;
    let top_stories = Article::query()
        .with(Article::category)
        .filter(Article::status.eq(ArticleStatus::Published) & Article::publish_web.eq(true))
        .order_by(Article::views_count.desc())
        .order_by(Article::id.desc())
        .limit(5)
        .get()
        .await?;

    let pending_count = Article::query()
        .filter(Article::status.eq(ArticleStatus::PendingReview))
        .count()
        .await?;
    let published_count = Article::query()
        .filter(Article::status.eq(ArticleStatus::Published))
        .count()
        .await?;
    let scheduled_count = Article::query()
        .filter(Article::status.eq(ArticleStatus::Scheduled))
        .count()
        .await?;
    let draft_count = Article::query()
        .filter(Article::status.eq(ArticleStatus::Draft))
        .count()
        .await?;
    let total_views: i64 = Article::query()
        .sum(Article::views_count)
        .await
        .ok()
        .flatten()
        .unwrap_or(0);

    let review_queue = Article::query()
        .with(Article::category)
        .filter(Article::status.eq(ArticleStatus::PendingReview))
        .order_by(Article::created_at.desc())
        .order_by(Article::id.desc())
        .limit(8)
        .get()
        .await?;

    let recent_articles = Article::query()
        .with(Article::category)
        .order_by(Article::updated_at.desc())
        .order_by(Article::id.desc())
        .limit(8)
        .get()
        .await?;

    Ok(inertia::render(
        "Cp/Dashboard",
        props! {
            stats => serde_json::json!({
                "pendingCount": pending_count,
                "publishedCount": published_count,
                "scheduledCount": scheduled_count,
                "draftCount": draft_count,
                "totalViews": total_views,
            }),
            scheduled,
            topStories => top_stories,
            reviewQueue => review_queue,
            recentArticles => recent_articles,
        },
    ))
}
