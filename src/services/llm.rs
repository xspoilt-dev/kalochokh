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

fn openrouter(provider: &LlmProvider) -> bool {
    url::Url::parse(&provider.base_url).is_ok_and(|url| url.host_str() == Some("openrouter.ai"))
}

fn endpoint(provider: &LlmProvider) -> String {
    let base = provider.base_url.trim().trim_end_matches('/');
    let base = base.strip_suffix("/chat/completions").unwrap_or(base);
    if openrouter(provider)
        && url::Url::parse(base).is_ok_and(|url| matches!(url.path(), "/" | "/api" | "/v1" | "/api/v1"))
    {
        return "https://openrouter.ai/api/v1/chat/completions".into();
    }
    format!("{base}/chat/completions")
}

pub fn completion_body(provider: &LlmProvider, messages: Value) -> Value {
    let mut body = json!({
        "model": provider.model.trim(),
        "messages": messages
    });
    if openrouter(provider) {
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
    let endpoint = endpoint(provider);
    let mut body = completion_body(provider, messages);
    let mut retried = false;
    let data = loop {
        let response = client::post(&endpoint)
            .timeout(std::time::Duration::from_secs(85))
            .token(&key)
            .redact_url()
            .json(&body)
            .await
            .map_err(|_| "Could not connect to the provider.")?;
        let status = response.status().as_u16();
        let data = response.json::<Value>().unwrap_or(Value::Null);
        let error = if !data["error"].is_null() {
            &data["error"]
        } else {
            &data["choices"][0]["error"]
        };
        if response.successful() && error.is_null() {
            if data.is_null() {
                return Err("Provider returned invalid JSON. Check the API base URL.".into());
            }
            break data;
        }
        if openrouter(provider) {
            let detail = router_error(error, &key);
            // Only retry an explicit parameter rejection, never a generation or billing failure.
            if !retried && matches!(status, 400 | 422) && remove_incompatible_options(&mut body, &detail) {
                retried = true;
                continue;
            }
            let code = error["code"].as_i64().unwrap_or(i64::from(status));
            return Err(format!("OpenRouter ({code}): {detail}"));
        }
        return Err(match status {
            429 => "Provider rate limit reached. Wait before retrying or switch provider.".into(),
            402 => "Provider credit limit reached. Lower the output budget or check billing.".into(),
            401 | 403 => "Provider rejected access. Check the API key and model permissions.".into(),
            400 | 422 => "Provider rejected the request. Check model and token settings.".into(),
            _ => format!("Provider error (HTTP {status})."),
        });
    };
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

fn router_error(error: &Value, key: &str) -> String {
    let message = error["message"]
        .as_str()
        .or_else(|| error.as_str())
        .unwrap_or("Request failed.");
    let raw = &error["metadata"]["raw"];
    let parsed = raw.as_str().and_then(|s| serde_json::from_str::<Value>(s).ok());
    let nested = parsed.as_ref().unwrap_or(raw);
    let reason = nested["error"]["message"]
        .as_str()
        .or_else(|| nested["message"].as_str());
    let detail = match reason {
        Some(reason) if reason != message => format!("{message} {reason}"),
        _ => message.to_owned(),
    };
    detail
        .replace(key, "[redacted]")
        .split_whitespace()
        .map(|word| if word.contains("sk-") { "[redacted]" } else { word })
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(480)
        .collect()
}

fn remove_incompatible_options(body: &mut Value, detail: &str) -> bool {
    let reason = detail.to_ascii_lowercase();
    if ![
        "unsupported",
        "not supported",
        "does not support",
        "required",
        "mandatory",
        "cannot be disabled",
        "must be enabled",
        "not allowed",
        "invalid parameter",
        "unrecognized",
    ]
    .iter()
    .any(|s| reason.contains(s))
    {
        return false;
    }
    let Some(fields) = body.as_object_mut() else {
        return false;
    };
    let reasoning =
        (reason.contains("reasoning") || reason.contains("thinking")) && fields.remove("reasoning").is_some();
    let format = (reason.contains("response_format") || reason.contains("json mode") || reason.contains("json_object"))
        && fields.remove("response_format").is_some();
    reasoning || format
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
