use laravel::db::Builder;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::{Timestamp, civil::DateTime};
use laravel::validation::invalid;

use crate::actions::publish_article;
use crate::models::{
    Article, ArticlePolicy, ArticleStatus, Category, LlmProvider, MediaAsset, NewsSource, SocialDispatch, User,
};
use crate::support::html::sanitize_article_html;
use crate::support::slug::make_slug;

#[laravel::query]
pub struct ArticleFilters {
    pub status: Option<String>,
    pub category_id: Option<u64>,
    pub q: Option<String>,
    pub author_id: Option<u64>,
    pub placement: Option<String>,
    pub source_id: Option<u64>,
    pub generation: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveArticleInput {
    #[validate(required, exists(Category::id))]
    pub category_id: u64,
    #[validate(exists(User::id))]
    pub author_id: Option<u64>,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub subtitle: Option<String>,
    #[validate(max_length(255))]
    pub slug: Option<String>,
    #[validate(required)]
    pub summary: String,
    pub tldr_points: Option<String>,
    #[validate(required)]
    pub body: String,
    #[validate(max_length(500))]
    pub cover_image_url: Option<String>,
    #[validate(max_length(255))]
    pub cover_caption: Option<String>,
    #[validate(max_length(120))]
    pub source_name: Option<String>,
    pub tags: Option<String>,
    #[validate(max_length(255))]
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    #[validate(required)]
    pub status: ArticleStatus,
    pub scheduled_at: Option<String>,
    #[serde(default)]
    pub is_breaking: bool,
    #[serde(default)]
    pub is_featured: bool,
    #[serde(default)]
    pub is_ai_assisted: bool,
    #[serde(default)]
    pub publish_web: bool,
    #[serde(default)]
    pub publish_telegram: bool,
    #[serde(default)]
    pub publish_facebook: bool,
    #[serde(default)]
    pub publish_instagram: bool,
    #[serde(default)]
    pub publish_x: bool,
    pub social_caption: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ArticleFilters>,
) -> laravel::Result<Page> {
    user.authorize(ArticlePolicy::manage, ()).await?;
    head::merge(Head::new().title("Articles").hidden_from_robots());

    let status_filter = filters.status.as_deref().and_then(parse_status);
    let q = filters.q.as_deref().unwrap_or_default().trim().to_string();
    let author_id = if user.can_publish() {
        filters.author_id
    } else {
        Some(user.id)
    };
    let mut query = filtered_articles(&filters, &user).with((Article::category, Article::author));
    if status_filter == Some(ArticleStatus::Scheduled) {
        query = query.order_by(Article::scheduled_at.asc());
    } else {
        query = match filters.sort.as_deref() {
            Some("oldest") => query.order_by(Article::updated_at.asc()),
            Some("views") => query.order_by(Article::views_count.desc()),
            Some("newest") => query.order_by(Article::created_at.desc()),
            _ => query.order_by(Article::updated_at.desc()),
        };
    }
    let articles = query
        .order_by(Article::id.desc())
        .paginate(15)
        .await?
        .with_query_string();

    let categories = Category::query().order_by(Category::sort_order.asc()).get().await?;

    let authors = staff(&user).await?;
    let sources: Vec<_> = if user.can_publish() {
        NewsSource::query()
            .order_by(NewsSource::name.asc())
            .get()
            .await?
            .into_iter()
            .map(|source| serde_json::json!({"id": source.id, "name": source.name}))
            .collect()
    } else {
        Vec::new()
    };
    let mut pending = Article::query();
    if !user.can_publish() {
        pending = pending.filter(Article::author_id.eq(user.id));
    }
    let pending_count = pending
        .filter(Article::status.eq(ArticleStatus::PendingReview))
        .count()
        .await?;

    Ok(inertia::render(
        "Cp/Articles/Index",
        props! {
            articles,
            categories,
            authors,
            sources,
            pendingCount => pending_count,
            filters => serde_json::json!({
                "status": filters.status.unwrap_or_else(|| "all".to_string()),
                "category_id": filters.category_id,
                "q": q,
                "author_id": author_id,
                "placement": filters.placement,
                "source_id": filters.source_id,
                "generation": filters.generation,
                "from": filters.from,
                "to": filters.to,
                "sort": filters.sort,
            }),
        },
    ))
}

pub(crate) fn filtered_articles(filters: &ArticleFilters, user: &User) -> Builder<Article> {
    let mut query = Article::query();
    let author_id = if user.can_publish() {
        filters.author_id
    } else {
        Some(user.id)
    };
    if let Some(id) = author_id {
        query = query.filter(Article::author_id.eq(id));
    }
    if let Some(status) = filters.status.as_deref().and_then(parse_status) {
        query = query.filter(Article::status.eq(status));
    }
    if let Some(id) = filters.category_id {
        query = query.filter(Article::category_id.eq(id));
    }
    if let Some(id) = filters.source_id {
        query = query.filter(Article::source_id.eq(id));
    }
    match filters.placement.as_deref() {
        Some("breaking") => query = query.filter(Article::is_breaking.eq(true)),
        Some("featured") => query = query.filter(Article::is_featured.eq(true)),
        _ => {}
    }
    match filters.generation.as_deref() {
        Some("ai") => query = query.filter(Article::is_ai_assisted.eq(true)),
        Some("manual") => query = query.filter(Article::is_ai_assisted.eq(false)),
        Some("queued") => query = query.filter(Article::draft_generation_status.eq("queued")),
        Some("failed") => query = query.filter(Article::draft_generation_status.eq("failed")),
        _ => {}
    }
    if let Some(date) = filters
        .from
        .as_deref()
        .and_then(|date| parse_scheduled_at(Some(&format!("{date}T00:00:00"))))
    {
        query = query.filter(Article::created_at.ge(date));
    }
    if let Some(date) = filters
        .to
        .as_deref()
        .and_then(|date| parse_scheduled_at(Some(&format!("{date}T23:59:59.999999999"))))
    {
        query = query.filter(Article::created_at.le(date));
    }
    let q = filters.q.as_deref().unwrap_or_default().trim();
    if !q.is_empty() {
        query = query.filter(Article::title.contains(q) | Article::summary.contains(q) | Article::tags.contains(q));
    }
    query
}

async fn active_providers(user: &User) -> laravel::Result<Vec<serde_json::Value>> {
    let providers = if user.can_publish() {
        LlmProvider::query()
            .filter(LlmProvider::is_active.eq(true))
            .get()
            .await?
            .into_iter()
            .map(|provider| serde_json::json!({"id": provider.id, "name": provider.name, "max_tokens": provider.max_tokens}))
            .collect()
    } else {
        Vec::<serde_json::Value>::new()
    };

    Ok(providers)
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ArticlePolicy::manage, ()).await?;
    head::merge(Head::new().title("New article").hidden_from_robots());

    let categories = Category::query()
        .filter(Category::is_active.eq(true))
        .order_by(Category::sort_order.asc())
        .order_by(Category::id.asc())
        .get()
        .await?;

    let authors = staff(&user).await?;
    let media_assets = MediaAsset::query()
        .order_by(MediaAsset::id.desc())
        .limit(24)
        .get()
        .await?;

    let providers = active_providers(&user).await?;
    Ok(inertia::render(
        "Cp/Articles/Form",
        props! {
            categories,
            authors,
            mediaAssets => media_assets,
            article => Option::<Article>::None,
            dispatches => Vec::<SocialDispatch>::new(),
            providers,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(mut input): Valid<SaveArticleInput>,
) -> laravel::Result<Redirect> {
    user.authorize(ArticlePolicy::manage, ()).await?;

    let base_slug = input
        .slug
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(make_slug)
        .unwrap_or_else(|| make_slug(&input.title));
    let slug = unique_slug(&base_slug, None).await?;
    let scheduled_ts = input.prepare(&user)?;

    let initial_status = if input.status == ArticleStatus::Published {
        ArticleStatus::Draft
    } else {
        input.status
    };

    let article = create!(Article {
        category_id: input.category_id,
        author_id: Some(input.author_id.unwrap_or(user.id)),
        title: input.title,
        subtitle: input.subtitle,
        slug,
        summary: input.summary,
        tldr_points: input.tldr_points,
        body: input.body,
        cover_image_url: input.cover_image_url,
        cover_caption: input.cover_caption,
        source_name: input.source_name.or_else(|| Some("কালোচোখ ডেস্ক".to_string())),
        tags: input.tags,
        meta_title: input.meta_title,
        meta_description: input.meta_description,
        status: initial_status,
        scheduled_at: scheduled_ts,
        is_breaking: input.is_breaking,
        is_featured: input.is_featured,
        is_ai_assisted: user.can_publish() && input.is_ai_assisted,
        publish_web: input.publish_web,
        publish_telegram: input.publish_telegram,
        publish_facebook: input.publish_facebook,
        publish_instagram: input.publish_instagram,
        publish_x: input.publish_x,
        social_caption: input.social_caption,
    })
    .await?;

    let saved = if input.status == ArticleStatus::Published {
        publish_article(article).await?
    } else {
        article
    };

    inertia::flash("toast", "Article saved.")?;
    Ok(redirect!(edit, saved.id))
}

pub async fn edit(Authenticated(user): Authenticated<User>, mut article: Article) -> laravel::Result<Page> {
    user.authorize(ArticlePolicy::update, &article).await?;
    head::merge(Head::new().title("Edit article").hidden_from_robots());

    if crate::services::news_scrap::is_source_lead(&article) {
        use crate::services::article_drafting::{formatted_body, source_story};
        article.summary.clear();
        article.body.clear();
        match source_story(&article).await {
            Ok(story) => {
                article.body = formatted_body(&story.text);
                article.cover_image_url = article.cover_image_url.or(story.image);
            }
            Err(message) => article.draft_generation_error = Some(message),
        }
    }
    article.load((Article::category, Article::author)).await?;

    let categories = Category::query()
        .filter(Category::is_active.eq(true))
        .order_by(Category::sort_order.asc())
        .order_by(Category::id.asc())
        .get()
        .await?;

    let authors = staff(&user).await?;
    let media_assets = MediaAsset::query()
        .order_by(MediaAsset::id.desc())
        .limit(24)
        .get()
        .await?;

    let dispatches = SocialDispatch::query()
        .filter(SocialDispatch::article_id.eq(article.id))
        .order_by(SocialDispatch::created_at.desc())
        .order_by(SocialDispatch::id.desc())
        .get()
        .await?;

    let providers = active_providers(&user).await?;
    Ok(inertia::render(
        "Cp/Articles/Form",
        props! {
            categories,
            authors,
            mediaAssets => media_assets,
            article => Some(article),
            dispatches,
            providers,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut article: Article,
    Valid(mut input): Valid<SaveArticleInput>,
) -> laravel::Result<Redirect> {
    user.authorize(ArticlePolicy::update, &article).await?;

    let base_slug = input
        .slug
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(make_slug)
        .unwrap_or_else(|| make_slug(&input.title));
    let slug = unique_slug(&base_slug, Some(article.id)).await?;
    let scheduled_ts = input.prepare(&user)?;

    let target_status = input.status;
    let should_publish = target_status == ArticleStatus::Published;
    let next_status = if should_publish && article.status != ArticleStatus::Published {
        article.status
    } else {
        target_status
    };
    let is_ai_assisted = article.is_ai_assisted || (user.can_publish() && input.is_ai_assisted);

    update!(article {
        is_ai_assisted,
        draft_generation_status: None::<String>,
        draft_generation_error: None::<String>,
        category_id: input.category_id,
        author_id: input.author_id.or(article.author_id),
        title: input.title,
        subtitle: input.subtitle,
        slug,
        summary: input.summary,
        tldr_points: input.tldr_points,
        body: input.body,
        cover_image_url: input.cover_image_url,
        cover_caption: input.cover_caption,
        source_name: input.source_name,
        tags: input.tags,
        meta_title: input.meta_title,
        meta_description: input.meta_description,
        status: next_status,
        scheduled_at: scheduled_ts,
        is_breaking: input.is_breaking,
        is_featured: input.is_featured,
        publish_web: input.publish_web,
        publish_telegram: input.publish_telegram,
        publish_facebook: input.publish_facebook,
        publish_instagram: input.publish_instagram,
        publish_x: input.publish_x,
        social_caption: input.social_caption,
    })
    .await?;

    if should_publish {
        publish_article(article.clone()).await?;
    }

    inertia::flash("toast", "Article updated.")?;
    Ok(redirect!(edit, article.id))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, article: Article) -> laravel::Result<Redirect> {
    user.authorize(ArticlePolicy::delete, &article).await?;
    article.delete().await?;

    inertia::flash("toast", "Article deleted.")?;
    Ok(redirect!(index))
}

async fn staff(user: &User) -> laravel::Result<Vec<User>> {
    if !user.can_publish() {
        return Ok(vec![user.clone()]);
    }
    User::query()
        .filter(User::role.ne("reader"))
        .order_by(User::name.asc())
        .get()
        .await
}

impl SaveArticleInput {
    fn prepare(&mut self, user: &User) -> laravel::Result<Option<Timestamp>> {
        if let Some(tags) = self.tags.take() {
            let mut seen = std::collections::HashSet::new();
            let clean = tags
                .split([',', '،', '，'])
                .map(|tag| tag.trim().trim_start_matches('#').trim())
                .filter(|tag| !tag.is_empty() && seen.insert(tag.to_lowercase()))
                .collect::<Vec<_>>()
                .join(", ");
            self.tags = (!clean.is_empty()).then_some(clean);
        }
        self.body = sanitize_article_html(&self.body);
        if self.body.trim() == "<p></p>" || self.body.trim().is_empty() {
            invalid!(body => "Enter the article body.");
        }
        if !user.can_publish() {
            if !matches!(self.status, ArticleStatus::Draft | ArticleStatus::PendingReview) {
                return Err(laravel::abort(403));
            }
            self.author_id = Some(user.id);
            self.is_breaking = false;
            self.is_featured = false;
            self.publish_web = true;
            self.publish_telegram = false;
            self.publish_facebook = false;
            self.publish_instagram = false;
            self.publish_x = false;
        }
        if self.status != ArticleStatus::Scheduled {
            return Ok(None);
        }
        let ts = parse_scheduled_at(self.scheduled_at.as_deref());
        if ts.is_none_or(|time| time <= laravel::now().timestamp()) {
            invalid!(scheduled_at => "Select a future publication time.");
        }
        Ok(ts)
    }
}

fn parse_status(raw: &str) -> Option<ArticleStatus> {
    match raw {
        "draft" => Some(ArticleStatus::Draft),
        "pending_review" => Some(ArticleStatus::PendingReview),
        "scheduled" => Some(ArticleStatus::Scheduled),
        "published" => Some(ArticleStatus::Published),
        "archived" => Some(ArticleStatus::Archived),
        _ => None,
    }
}

fn parse_scheduled_at(raw: Option<&str>) -> Option<Timestamp> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(ts) = trimmed.parse::<Timestamp>() {
        return Some(ts);
    }
    if let Ok(dt) = trimmed.parse::<DateTime>()
        && let Ok(zoned) = dt.in_tz("Asia/Dhaka")
    {
        return Some(zoned.timestamp());
    }
    None
}

async fn unique_slug(base: &str, ignore_id: Option<u64>) -> laravel::Result<String> {
    let mut candidate = base.to_string();
    for suffix in 2..=50 {
        let mut query = Article::query().filter(Article::slug.eq(&candidate));
        if let Some(id) = ignore_id {
            query = query.filter(Article::id.ne(id));
        }
        let taken = query.exists().await?;

        if !taken {
            return Ok(candidate);
        }
        candidate = format!("{base}-{suffix}");
    }
    Ok(format!("{base}-{}", laravel::now().timestamp().as_second()))
}
