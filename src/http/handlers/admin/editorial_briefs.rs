use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Article, ArticlePolicy, LlmProvider, NewsSourcePolicy, User};
use crate::services::llm;

#[laravel::input]
#[validate(authenticated)]
pub struct BriefInput {
    #[validate(required)]
    pub provider_id: u64,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    article: Article,
    Valid(input): Valid<BriefInput>,
) -> laravel::Result<Json<Value>> {
    user.authorize(NewsSourcePolicy::manage, ()).await?;
    user.authorize(ArticlePolicy::update, &article).await?;
    let Some(provider) = LlmProvider::find(input.provider_id).await? else {
        return Ok(Json(json!({"error": "Provider not found."})));
    };
    let messages = json!([
        {"role": "system", "content": "You are a newsroom research assistant. Suggest concise reporting questions and verification steps in simple, everyday Bangla. Use short sentences and familiar words. Do not invent facts. Return a JSON object with a brief field containing plain text."},
        {"role": "user", "content": format!("Headline for investigation: {}", article.title)}
    ]);
    match llm::complete(&provider, messages).await {
        Ok(brief) => Ok(Json(json!({"brief": brief}))),
        Err(error) => Ok(Json(json!({"error": error}))),
    }
}
