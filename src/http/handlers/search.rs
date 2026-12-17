use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Article, ArticleStatus};

#[laravel::query]
pub struct SearchQuery {
    pub q: Option<String>,
    pub category_id: Option<u64>,
    pub sort: Option<String>,
}

pub async fn index(Query(filters): Query<SearchQuery>) -> laravel::Result<Page> {
    let q = filters.q.unwrap_or_default().trim().to_string();
    let popular = filters.sort.as_deref() == Some("popular");
    head::merge(
        Head::new()
            .robots([Robots::NoIndex, Robots::Follow])
            .title(if q.is_empty() {
                "সংবাদ আর্কাইভ".to_string()
            } else {
                format!("খুঁজুন: {q}")
            }),
    );

    let mut query = Article::query()
        .with(Article::category)
        .filter(Article::status.eq(ArticleStatus::Published) & Article::publish_web.eq(true));
    if !q.is_empty() {
        query = query.filter(
            Article::title.contains(&q)
                | Article::summary.contains(&q)
                | Article::body.contains(&q)
                | Article::tags.contains(&q),
        );
    }
    if let Some(id) = filters.category_id {
        query = query.filter(Article::category_id.eq(id));
    }
    if popular {
        query = query.order_by(Article::views_count.desc());
    }
    let articles = query
        .order_by(Article::published_at.desc())
        .order_by(Article::id.desc())
        .paginate(12)
        .await?
        .with_query_string();
    Ok(inertia::render(
        "Public/Search",
        props! {
            query => q, articles, categoryId => filters.category_id, popular,
        },
    ))
}
