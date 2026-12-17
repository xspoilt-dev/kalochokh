use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::admin::articles::{ArticleFilters, filtered_articles};
use crate::models::{Article, ArticlePolicy, User};

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ArticleFilters>,
) -> laravel::Result<Json<Value>> {
    user.authorize(ArticlePolicy::publish, ()).await?;
    let ids = filtered_articles(&filters, &user)
        .limit(1001)
        .pluck(Article::id)
        .await?;
    if ids.len() > 1000 {
        return Ok(Json(
            json!({"error": "More than 1,000 articles match. Narrow the filters or select individual pages."}),
        ));
    }
    Ok(Json(json!({"ids": ids})))
}
