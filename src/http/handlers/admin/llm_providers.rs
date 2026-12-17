use laravel::crypt;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{LlmProvider, LlmProviderPolicy, User};
use crate::services::llm;

#[laravel::input]
#[validate(authenticated)]
pub struct ProviderInput {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, max_length(500))]
    pub base_url: String,
    #[validate(max_length(4096))]
    pub api_key: Option<String>,
    #[validate(required, max_length(200))]
    pub model: String,
    #[serde(default)]
    pub reasoning_enabled: bool,
    #[validate(required, one_of("low", "medium", "high"))]
    pub reasoning_effort: String,
    #[serde(default)]
    pub json_mode: bool,
    #[validate(min_value(1), max_value(32768))]
    pub max_tokens: i64,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(LlmProviderPolicy::manage, ()).await?;
    head::merge(Head::new().title("LLM Providers").hidden_from_robots());
    let providers = LlmProvider::query().order_by(LlmProvider::id.desc()).get().await?;
    Ok(inertia::render("Cp/LlmProviders", props! { providers }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ProviderInput>,
) -> laravel::Result<Redirect> {
    user.authorize(LlmProviderPolicy::manage, ()).await?;
    validate_url(&input)?;
    let Some(key) = input.api_key.as_deref().filter(|key| !key.trim().is_empty()) else {
        invalid!(api_key => "Enter an API key.");
    };
    let encrypted = crypt::encrypt_string(key.trim())?;
    create!(LlmProvider {
        name: input.name,
        base_url: input.base_url.trim_end_matches('/'),
        api_key: encrypted,
        model: input.model,
        reasoning_enabled: input.reasoning_enabled,
        reasoning_effort: input.reasoning_effort,
        json_mode: input.json_mode,
        max_tokens: input.max_tokens,
        is_active: input.is_active,
    })
    .await?;
    inertia::flash("toast", "Provider added.")?;
    Ok(redirect!(index))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut provider: LlmProvider,
    Valid(input): Valid<ProviderInput>,
) -> laravel::Result<Redirect> {
    user.authorize(LlmProviderPolicy::manage, ()).await?;
    validate_url(&input)?;
    let key = match input.api_key.as_deref().filter(|key| !key.trim().is_empty()) {
        Some(key) => crypt::encrypt_string(key.trim())?,
        None if provider.base_url != input.base_url.trim_end_matches('/') => {
            invalid!(api_key => "Enter the API key again when changing the endpoint.");
        }
        None => provider.api_key.clone(),
    };
    update!(provider {
        name: input.name,
        base_url: input.base_url.trim_end_matches('/'),
        api_key: key,
        model: input.model,
        reasoning_enabled: input.reasoning_enabled,
        reasoning_effort: input.reasoning_effort,
        json_mode: input.json_mode,
        max_tokens: input.max_tokens,
        is_active: input.is_active,
    })
    .await?;
    inertia::flash("toast", "Provider updated.")?;
    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, provider: LlmProvider) -> laravel::Result<Redirect> {
    user.authorize(LlmProviderPolicy::manage, ()).await?;
    provider.delete().await?;
    inertia::flash("toast", "Provider deleted.")?;
    Ok(redirect!(index))
}

fn validate_url(input: &ProviderInput) -> laravel::Result<()> {
    if !llm::valid_base_url(&input.base_url) {
        invalid!(base_url => "Use an HTTPS base URL or an HTTP localhost URL without query parameters.");
    }
    Ok(())
}
