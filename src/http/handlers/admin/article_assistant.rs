use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::models::{ArticlePolicy, LlmProvider, User};
use crate::services::{article_drafting::NEWSROOM_RULES, llm};

#[laravel::input]
#[validate(authenticated)]
pub struct AssistantInput {
    #[validate(required)]
    pub provider_id: u64,
    #[validate(required, max_length(2000))]
    pub instruction: String,
    #[validate(required, max_length(32))]
    pub field: String,
    #[validate(max_length(20000))]
    pub text: Option<String>,
    #[validate(max_length(12000))]
    pub context: Option<String>,
    #[validate(max_length(22000))]
    pub previous: Option<String>,
}

#[derive(Deserialize)]
struct Suggestion {
    #[serde(default)]
    reply: String,
    replacement: Option<String>,
}

const EDIT_RULES: &str = r#"Help an editor improve one requested field. Follow the editor's instruction within the newsroom rules. Answer questions in the language of the instruction. Write replacement copy in Bangla unless explicitly asked otherwise. Preserve meaning, attribution and any direct quotes. Never invent missing details. Ask for clarification if a change needs more reporting. A previous proposal is not a verified source. Do not claim to have saved, published, browsed or verified anything.
Return only JSON with a short reply string explaining your advice or changes, and replacement containing the complete revised value of the requested field only. For a question, missing evidence or no change use null for replacement. No markup, labels or code fences. Separate body paragraphs with blank lines. Use comma-separated tags. Keep headline, subtitle, cover caption and SEO title under 255 characters."#;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<AssistantInput>,
) -> laravel::Result<Json<Value>> {
    user.authorize(ArticlePolicy::publish, ()).await?;
    let limit = match input.field.as_str() {
        "title" | "subtitle" | "cover_caption" | "meta_title" => 255,
        "summary" | "body" | "selection" | "tags" | "meta_description" | "social_caption" => 20000,
        _ => return Ok(Json(json!({"error":"Choose an editable article field."}))),
    };
    let Some(provider) = LlmProvider::find(input.provider_id).await? else {
        return Ok(Json(json!({"error":"Provider not found."})));
    };
    let messages = json!([
        {"role":"system","content":format!("{NEWSROOM_RULES}\n{EDIT_RULES}")},
        {"role":"user","content":json!({
            "instruction":input.instruction, "field":input.field, "current_text":input.text,
            "article_context":input.context, "previous_exchange":input.previous
        }).to_string()}
    ]);
    let content = match llm::complete(&provider, messages).await {
        Ok(content) => content,
        Err(error) => return Ok(Json(json!({"error":error}))),
    };
    let raw = llm::json_object(&content);
    let mut suggestion = match serde_json::from_str::<Suggestion>(raw) {
        Ok(value) => value,
        Err(_) if !raw.starts_with(['{', '[']) => Suggestion {
            reply: content.trim().to_owned(),
            replacement: None,
        },
        Err(_) => {
            return Ok(Json(
                json!({"error":"Incomplete JSON response. Check the output token limit or enable JSON mode for a supported model."}),
            ));
        }
    };
    if suggestion.reply.trim().is_empty() && suggestion.replacement.is_some() {
        suggestion.reply = "Review the suggested change.".into();
    }
    let replacement = suggestion
        .replacement
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if suggestion.reply.trim().is_empty()
        || suggestion.reply.chars().count() > 20000
        || replacement.is_some_and(|s| s.chars().count() > limit)
    {
        return Ok(Json(
            json!({"error":"The response is empty or too long. Ask for a shorter edit."}),
        ));
    }
    Ok(Json(json!({"reply":suggestion.reply.trim(),"replacement":replacement})))
}
