use laravel::{crypt, http::client};
use serde_json::{Value, json};

use crate::models::LlmProvider;

pub fn valid_base_url(value: &str) -> bool {
    let Ok(url) = url::Url::parse(value) else { return false };
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    (url.scheme() == "https" || (url.scheme() == "http" && local))
        && url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
}

pub fn completion_body(provider: &LlmProvider, messages: Value) -> Value {
    let mut body = json!({
        "model": provider.model,
        "messages": messages
    });
    if provider.reasoning_enabled {
        body["reasoning_effort"] = json!(provider.reasoning_effort);
        body["max_completion_tokens"] = json!(provider.max_tokens);
    } else {
        body["max_tokens"] = json!(provider.max_tokens);
    }
    if provider.json_mode {
        body["response_format"] = json!({"type": "json_object"});
    }
    body
}

pub async fn complete(provider: &LlmProvider, messages: Value) -> Result<String, String> {
    if !provider.is_active || !valid_base_url(&provider.base_url) {
        return Err("Provider is disabled or has an invalid base URL.".into());
    }
    let key = crypt::decrypt_string(&provider.api_key).map_err(|_| "Could not decrypt the API key.")?;
    let endpoint = format!("{}/chat/completions", provider.base_url.trim_end_matches('/'));
    let response = client::post(&endpoint)
        .token(&key)
        .redact_url()
        .json(completion_body(provider, messages))
        .await
        .map_err(|_| "Could not connect to the provider.")?;
    if !response.successful() {
        return Err(format!("Provider returned HTTP {}.", response.status()));
    }
    let data: Value = response.json().map_err(|_| "Provider returned invalid JSON.")?;
    data["choices"][0]["message"]["content"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| "Provider returned no message content.".into())
}
