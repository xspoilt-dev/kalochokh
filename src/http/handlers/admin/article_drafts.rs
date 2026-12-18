use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Article, ArticlePolicy, ArticleStatus, LlmProvider, User};
use crate::services::article_drafting;

#[laravel::input]
#[validate(authenticated)]
pub struct DraftInput {
    #[validate(required)]
    pub provider_id: u64,
    #[validate(max_length(100000))]
    pub notes: Option<String>,
    #[validate(max_length(255))]
    pub title: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    article: Article,
    Valid(input): Valid<DraftInput>,
) -> laravel::Result<Json<Value>> {
    user.authorize(ArticlePolicy::publish, ()).await?;
    user.authorize(ArticlePolicy::update, &article).await?;
    if !matches!(article.status, ArticleStatus::Draft | ArticleStatus::PendingReview) {
        return Ok(Json(
            json!({"error": "Move the article to draft or review before generating text."}),
        ));
    }
    generate(input, Some(&article)).await
}

pub async fn preview(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<DraftInput>,
) -> laravel::Result<Json<Value>> {
    user.authorize(ArticlePolicy::publish, ()).await?;
    generate(input, None).await
}

async fn generate(input: DraftInput, article: Option<&Article>) -> laravel::Result<Json<Value>> {
    let Some(provider) = LlmProvider::find(input.provider_id).await? else {
        return Ok(Json(json!({"error": "Provider not found."})));
    };
    let facts = match (input.notes.filter(|notes| !notes.trim().is_empty()), article) {
        (Some(notes), _) => notes,
        (None, None) => return Ok(Json(json!({"error":"Add reporting notes first."}))),
        (None, Some(article)) => match article_drafting::source_facts(article).await {
            Ok(facts) => facts,
            Err(error) => return Ok(Json(json!({"error": error}))),
        },
    };
    match article_drafting::write(
        &provider,
        input
            .title
            .as_deref()
            .or_else(|| article.map(|a| a.title.as_str()))
            .unwrap_or_default(),
        article
            .and_then(|a| a.source_name.as_deref())
            .unwrap_or("Editorial notes"),
        &facts,
    )
    .await
    {
        Ok(draft) => Ok(Json(json!({"draft": draft}))),
        Err(error) => Ok(Json(json!({"error": error}))),
    }
}
