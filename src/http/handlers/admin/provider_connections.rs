use laravel::inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{LlmProvider, LlmProviderPolicy, User};
use crate::services::llm;

pub async fn store(Authenticated(user): Authenticated<User>, provider: LlmProvider) -> laravel::Result<Redirect> {
    user.authorize(LlmProviderPolicy::manage, ()).await?;
    let result = llm::complete(
        &provider,
        json!([
            {"role": "user", "content": "Return a JSON object with an ok field set to true."}
        ]),
    )
    .await;
    let message = match result {
        Ok(_) => "Connection successful.".to_string(),
        Err(error) => format!("Connection failed. {error}"),
    };
    inertia::flash("toast", message)?;
    Ok(Redirect::to("/cp/llm-providers"))
}
