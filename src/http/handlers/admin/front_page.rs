use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Article, ArticlePolicy, ArticleStatus, SiteSetting, User};

#[laravel::query]
pub struct StorySearch {
    pub q: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct FrontPageInput {
    #[serde(default)]
    #[validate(max_items(3), distinct)]
    pub ids: Vec<u64>,
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    Query(search): Query<StorySearch>,
) -> laravel::Result<Page> {
    user.authorize(ArticlePolicy::publish, ()).await?;
    head::merge(Head::new().title("Homepage editor").hidden_from_robots());
    let q = search.q.unwrap_or_default();
    let mut query = Article::query()
        .with(Article::category)
        .filter(Article::status.eq(ArticleStatus::Published) & Article::publish_web.eq(true));
    if !q.trim().is_empty() {
        query = query.filter(Article::title.contains(q.trim()));
    }
    let articles = query
        .order_by(Article::published_at.desc())
        .order_by(Article::id.desc())
        .limit(30)
        .get()
        .await?;
    let selected = SiteSetting::front_page().await?;
    Ok(inertia::render("Cp/FrontPage", props! { articles, selected, q }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<FrontPageInput>,
) -> laravel::Result<Redirect> {
    user.authorize(ArticlePolicy::publish, ()).await?;
    let count = Article::query()
        .filter(
            Article::id.is_in(&input.ids)
                & Article::status.eq(ArticleStatus::Published)
                & Article::publish_web.eq(true),
        )
        .count()
        .await?;
    if count as usize != input.ids.len() {
        invalid!(ids => "Choose only articles published on the website.");
    }
    SiteSetting::set_value("front_page", &serde_json::json!(input.ids).to_string()).await?;
    inertia::flash("toast", "Homepage updated.")?;
    Ok(redirect!(edit))
}
