use super::feeds::article_url;
use laravel::auth::Auth;
use laravel::db;
use laravel::head::{self, Head, ImagePreview, OgImage, OgType, Robots, schema::Thing};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Article, ArticleStatus, SiteSetting, User};

pub async fn show(auth: Auth<User>, Params(id): Params<u64>, request: Request) -> laravel::Result<Page> {
    render_article(request, auth, id).await
}

pub async fn show_with_slug(
    auth: Auth<User>,
    Params((id, _slug)): Params<(u64, String)>,
    request: Request,
) -> laravel::Result<Page> {
    render_article(request, auth, id).await
}

async fn render_article(request: Request, auth: Auth<User>, id: u64) -> laravel::Result<Page> {
    let mut article = Article::query()
        .with((Article::category, Article::author))
        .find(id)
        .await?
        .or_abort(404)?;

    let is_published = article.status == ArticleStatus::Published && article.publish_web;
    if !is_published {
        let can_preview = auth
            .user()
            .await?
            .is_some_and(|user| user.can_publish() || (user.role == "reporter" && article.author_id == Some(user.id)));
        if !can_preview {
            return Err(laravel::abort(404));
        }
    } else if !request.prefetch() {
        db::table("articles")
            .filter(Article::id.eq(id))
            .increment("views_count", 1)
            .await?;
        article.views_count += 1;
    }

    let seo_title = article
        .meta_title
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(&article.title);
    let seo_desc = article
        .meta_description
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(&article.summary);

    let og_image_url = article
        .cover_image_url
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("/images/kalochokh-og.jpg");

    let config = laravel::config();
    let base = config.app.url.trim_end_matches('/');
    let canonical = article_url(base, article.id, &article.slug);
    let mut meta = Head::new()
        .canonical_url(&canonical)
        .title(seo_title)
        .description(seo_desc)
        .og_type(OgType::Article)
        .og_image(OgImage::new(og_image_url).alt(&article.title));

    if is_published {
        let settings = SiteSetting::all_map().await;
        let publisher = json!({
            "@type": "Organization", "name": settings["portal_name"],
            "url":base,"logo":format!("{base}/images/kalochokh-logo-full.png")
        });
        let mut story = Thing::new("NewsArticle")
            .set("headline", &article.title)
            .set("description", seo_desc)
            .set("articleSection", &article.category.name_bn)
            .set("mainEntityOfPage", &canonical)
            .set("inLanguage", "bn")
            .set("dateModified", article.updated_at.to_string())
            .set("publisher", publisher);
        if let Some(date) = article.published_at {
            story = story.set("datePublished", date.to_string());
        }
        if let Some(byline) = article.source_name.as_deref().filter(|s| !s.trim().is_empty()) {
            story = story.set("author", json!({"@type":"Organization","name":byline}));
        } else if let Some(author) = article.author.as_ref() {
            story = story.set("author", json!({"@type":"Person","name":author.name}));
        }
        if let Some(tags) = article.tags.as_deref().filter(|s| !s.trim().is_empty()) {
            story = story.set("keywords", tags);
        }
        if let Some(cover) = article.cover_image_url.as_deref().filter(|s| !s.trim().is_empty())
            && let Ok(image) = url::Url::parse(base).and_then(|url| url.join(cover))
            && matches!(image.scheme(), "https" | "http")
        {
            story = story.set("image", image.as_str());
        }
        meta = meta.robots(Robots::MaxImagePreview(ImagePreview::Large)).schema(story);
    } else {
        meta = meta.hidden_from_robots();
    }

    head::merge(meta);

    let related = Article::query()
        .with(Article::category)
        .filter(
            Article::category_id.eq(article.category_id)
                & Article::status.eq(ArticleStatus::Published)
                & Article::publish_web.eq(true)
                & Article::id.ne(article.id),
        )
        .order_by(Article::published_at.desc())
        .order_by(Article::id.desc())
        .limit(4)
        .get()
        .await?;

    Ok(inertia::render(
        "Public/ArticleShow",
        props! {
            article,
            canonicalUrl => canonical,
            relatedArticles => related,
            isPreview => !is_published,
        },
    ))
}
