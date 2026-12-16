use laravel::auth::Auth;
use laravel::db;
use laravel::head::{self, Head, OgImage, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Article, ArticleStatus, User};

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

    let mut meta = Head::new()
        .title(seo_title)
        .description(seo_desc)
        .og_type(OgType::Article)
        .og_image(OgImage::new(og_image_url).alt(&article.title).size(1200, 630));

    if let Some(tags) = &article.tags
        && !tags.trim().is_empty()
    {
        meta = meta.meta("keywords", tags.trim());
    }

    if !is_published {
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
            relatedArticles => related,
            isPreview => !is_published,
        },
    ))
}
