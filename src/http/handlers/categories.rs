use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Article, ArticleStatus, Category};

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let category = Category::query()
        .filter(Category::slug.eq(&slug) & Category::is_active.eq(true))
        .first()
        .await?
        .or_abort(404)?;

    let articles = Article::query()
        .with(Article::category)
        .filter(
            Article::category_id.eq(category.id)
                & Article::status.eq(ArticleStatus::Published)
                & Article::publish_web.eq(true),
        )
        .order_by(Article::published_at.desc())
        .order_by(Article::id.desc())
        .paginate(12)
        .await?;

    let mut head_meta = Head::new().title(&category.name_bn).paginated(&articles);
    if let Some(desc) = &category.description {
        head_meta = head_meta.description(desc);
    }
    head::merge(head_meta);

    Ok(inertia::render(
        "Public/CategoryShow",
        props! {
            category,
            articles,
        },
    ))
}
