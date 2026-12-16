use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Article, ArticleStatus, Category, SiteSetting, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let mut site_settings = SiteSetting::all_map().await;
        site_settings.remove("front_page");

        let nav_categories = Category::query()
            .filter(Category::is_active.eq(true))
            .order_by(Category::sort_order.asc())
            .order_by(Category::id.asc())
            .get()
            .await
            .unwrap_or_default();

        let ticker_enabled = site_settings
            .get("breaking_ticker_enabled")
            .map(|v| v != "false")
            .unwrap_or(true);

        let breaking_news = if ticker_enabled {
            Article::query()
                .with(Article::category)
                .filter(
                    Article::status.eq(ArticleStatus::Published)
                        & Article::publish_web.eq(true)
                        & Article::is_breaking.eq(true),
                )
                .order_by(Article::published_at.desc())
                .order_by(Article::id.desc())
                .limit(6)
                .get()
                .await
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        let auth_user = user.map(|u| {
            json!({
                "id": u.id,
                "name": u.name,
                "email": u.email,
                "role": u.role,
            })
        });

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => json!({ "user": auth_user }),
            navCategories => nav_categories,
            breakingNews => breaking_news,
            siteSettings => site_settings,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
