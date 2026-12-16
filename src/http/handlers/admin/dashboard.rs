use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::config::services::Automation;
use crate::models::{
    Article, ArticlePolicy, ArticleStatus, Category, DispatchStatus, NewsSource, SocialDispatch, User,
};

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
    let active_sources_count = NewsSource::query()
        .filter(NewsSource::is_active.eq(true))
        .count()
        .await?;
    let categories_count = Category::query().filter(Category::is_active.eq(true)).count().await?;
    let dispatches_sent = SocialDispatch::query()
        .filter(SocialDispatch::status.eq(DispatchStatus::Sent))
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

    let recent_dispatches = SocialDispatch::query()
        .with(SocialDispatch::article)
        .order_by(SocialDispatch::created_at.desc())
        .order_by(SocialDispatch::id.desc())
        .limit(10)
        .get()
        .await?;

    let config = laravel::config();
    let cfg = config.section::<Automation>();
    let has_key = |v: &Option<String>| v.as_deref().is_some_and(|s| !s.trim().is_empty());

    Ok(inertia::render(
        "Cp/Dashboard",
        props! {
            stats => serde_json::json!({
                "pendingCount": pending_count,
                "publishedCount": published_count,
                "scheduledCount": scheduled_count,
                "draftCount": draft_count,
                "activeSourcesCount": active_sources_count,
                "categoriesCount": categories_count,
                "dispatchesSent": dispatches_sent,
                "totalViews": total_views,
            }),
            integrations => serde_json::json!({
                "ai": has_key(&cfg.openai_api_key) || has_key(&cfg.gemini_api_key),
                "telegram": has_key(&cfg.telegram_bot_token) && has_key(&cfg.telegram_channel_id),
                "facebook": has_key(&cfg.meta_page_id) && has_key(&cfg.meta_page_access_token),
                "instagram": has_key(&cfg.instagram_account_id) && has_key(&cfg.meta_page_access_token),
                "x": has_key(&cfg.x_access_token),
            }),
            scheduled,
            topStories => top_stories,
            reviewQueue => review_queue,
            recentArticles => recent_articles,
            recentDispatches => recent_dispatches,
        },
    ))
}
