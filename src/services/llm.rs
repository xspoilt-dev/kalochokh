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
    if url::Url::parse(&provider.base_url).is_ok_and(|url| url.host_str() == Some("openrouter.ai")) {
        body["max_tokens"] = json!(provider.max_tokens);
        body["reasoning"] = if provider.reasoning_enabled {
            json!({"effort":provider.reasoning_effort,"exclude":true})
        } else {
            json!({"enabled":false})
        };
    } else if provider.reasoning_enabled {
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
        .timeout(std::time::Duration::from_secs(85))
        .token(&key)
        .redact_url()
        .json(completion_body(provider, messages))
        .await
        .map_err(|_| "Could not connect to the provider.")?;
    if !response.successful() {
        return Err(match response.status().as_u16() {
            429 => "Provider rate limit reached. Wait before retrying or switch provider.".into(),
            402 => "Provider credit limit reached. Lower the output budget or check billing.".into(),
            401 | 403 => "Provider rejected access. Check the API key and model permissions.".into(),
            400 | 422 => {
                "Provider rejected the request. Check context length, output limit, JSON mode and reasoning support."
                    .into()
            }
            _ => format!("Provider returned HTTP {}.", response.status()),
        });
    }
    let data: Value = response.json().map_err(|_| "Provider returned invalid JSON.")?;
    let choice = &data["choices"][0];
    match choice["finish_reason"].as_str() {
        Some("length") => {
            return Err(format!(
                "Output stopped at the token limit ({} configured). Increase output tokens, disable reasoning or shorten the requested edit.",
                provider.max_tokens
            ));
        }
        Some("content_filter") => return Err("Model declined this request.".into()),
        _ => {}
    }
    choice["message"]["content"]
        .as_str()
        .filter(|text| !text.trim().is_empty())
        .map(str::to_owned)
        .ok_or_else(|| "Empty provider response. Check reasoning and output tokens.".into())
}
pub fn json_object(content: &str) -> &str {
    if let (Some(start), Some(end)) = (content.find('{'), content.rfind('}'))
        && start < end
    {
        &content[start..=end]
    } else {
        content.trim()
    }
}
