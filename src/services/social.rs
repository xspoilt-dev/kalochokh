use laravel::http::client;
use laravel::model::create;
use serde_json::json;

use crate::config::services::Automation;
use crate::models::{Article, DispatchStatus, SocialDispatch, SocialPlatform};

pub async fn dispatch_to_platform(article: &Article, platform: SocialPlatform) -> laravel::Result<SocialDispatch> {
    let config = laravel::config();
    let cfg = config.section::<Automation>();
    let base_url = config.app.url.trim_end_matches('/');
    let article_url = format!("{base_url}/news/{}/{}", article.id, article.slug);
    let caption = article
        .social_caption
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(&article.summary);

    let preview = format!("📰 {}\n\n{}\n\n🔗 {}", article.title, caption, article_url);

    let result: Result<(Option<String>, Option<String>), (DispatchStatus, String)> = match platform {
        SocialPlatform::Telegram => send_telegram(cfg, article, &preview, &article_url).await,
        SocialPlatform::Facebook => send_facebook(cfg, &preview, &article_url).await,
        SocialPlatform::Instagram => send_instagram(cfg, article, &preview).await,
        SocialPlatform::X => send_x(cfg, article, &article_url).await,
    };

    match result {
        Ok((external_post_id, permalink)) => {
            create!(SocialDispatch {
                article_id: article.id,
                platform,
                status: DispatchStatus::Sent,
                external_post_id,
                permalink,
                payload_preview: Some(preview),
                dispatched_at: Some(laravel::now()),
            })
            .await
        }
        Err((status, reason)) => {
            create!(SocialDispatch {
                article_id: article.id,
                platform,
                status,
                payload_preview: Some(preview),
                error_message: Some(reason),
                dispatched_at: Some(laravel::now()),
            })
            .await
        }
    }
}

async fn send_telegram(
    cfg: &Automation,
    article: &Article,
    preview: &str,
    article_url: &str,
) -> Result<(Option<String>, Option<String>), (DispatchStatus, String)> {
    let Some(token) = cfg.telegram_bot_token.as_deref().filter(|s| !s.trim().is_empty()) else {
        return Err((
            DispatchStatus::Skipped,
            "TELEGRAM_BOT_TOKEN is not configured.".to_string(),
        ));
    };
    let Some(chat_id) = cfg.telegram_channel_id.as_deref().filter(|s| !s.trim().is_empty()) else {
        return Err((
            DispatchStatus::Skipped,
            "TELEGRAM_CHANNEL_ID is not configured.".to_string(),
        ));
    };

    let endpoint = format!("https://api.telegram.org/bot{token}/sendMessage");
    let response = client::post(&endpoint)
        .json(json!({
            "chat_id": chat_id,
            "text": format!("<b>{}</b>\n\n{}\n\n👉 <a href=\"{}\">বিস্তারিত পড়ুন</a>", article.title, article.summary, article_url),
            "parse_mode": "HTML",
            "reply_markup": {
                "inline_keyboard": [[{ "text": "বিস্তারিত পড়ুন ↗", "url": article_url }]]
            }
        }))
        .await
        .map_err(|err| (DispatchStatus::Failed, err.to_string()))?;

    if !response.successful() {
        return Err((
            DispatchStatus::Failed,
            format!("Telegram HTTP {}: {}", response.status(), response.text()),
        ));
    }

    let body: serde_json::Value = response.json().unwrap_or_default();
    let msg_id = body["result"]["message_id"].as_i64().map(|id| id.to_string());
    let _ = preview;

    Ok((msg_id, None))
}

async fn send_facebook(
    cfg: &Automation,
    preview: &str,
    article_url: &str,
) -> Result<(Option<String>, Option<String>), (DispatchStatus, String)> {
    let (Some(page_id), Some(token)) = (
        cfg.meta_page_id.as_deref().filter(|s| !s.trim().is_empty()),
        cfg.meta_page_access_token.as_deref().filter(|s| !s.trim().is_empty()),
    ) else {
        return Err((
            DispatchStatus::Skipped,
            "META_PAGE_ID or META_PAGE_ACCESS_TOKEN is not configured.".to_string(),
        ));
    };

    let endpoint = format!("https://graph.facebook.com/v21.0/{page_id}/feed");
    let response = client::post(&endpoint)
        .json(json!({
            "message": preview,
            "link": article_url,
            "access_token": token,
        }))
        .await
        .map_err(|err| (DispatchStatus::Failed, err.to_string()))?;

    if !response.successful() {
        return Err((
            DispatchStatus::Failed,
            format!("Facebook HTTP {}: {}", response.status(), response.text()),
        ));
    }

    let body: serde_json::Value = response.json().unwrap_or_default();
    let post_id = body["id"].as_str().map(str::to_string);
    Ok((post_id, None))
}

async fn send_instagram(
    cfg: &Automation,
    article: &Article,
    preview: &str,
) -> Result<(Option<String>, Option<String>), (DispatchStatus, String)> {
    let (Some(ig_id), Some(token)) = (
        cfg.instagram_account_id.as_deref().filter(|s| !s.trim().is_empty()),
        cfg.meta_page_access_token.as_deref().filter(|s| !s.trim().is_empty()),
    ) else {
        return Err((
            DispatchStatus::Skipped,
            "INSTAGRAM_ACCOUNT_ID or META_PAGE_ACCESS_TOKEN is not configured.".to_string(),
        ));
    };

    let Some(image_url) = article.cover_image_url.as_deref().filter(|s| s.starts_with("https://")) else {
        return Err((
            DispatchStatus::Skipped,
            "Instagram requires a publicly accessible HTTPS cover image.".to_string(),
        ));
    };

    let create_url = format!("https://graph.facebook.com/v21.0/{ig_id}/media");
    let container = client::post(&create_url)
        .json(json!({
            "image_url": image_url,
            "caption": preview,
            "access_token": token,
        }))
        .await
        .map_err(|err| (DispatchStatus::Failed, err.to_string()))?;

    if !container.successful() {
        return Err((
            DispatchStatus::Failed,
            format!("Instagram container HTTP {}", container.status()),
        ));
    }

    let container_json: serde_json::Value = container.json().unwrap_or_default();
    let Some(creation_id) = container_json["id"].as_str() else {
        return Err((
            DispatchStatus::Failed,
            "Instagram did not return a creation ID.".to_string(),
        ));
    };

    let publish_url = format!("https://graph.facebook.com/v21.0/{ig_id}/media_publish");
    let published = client::post(&publish_url)
        .json(json!({
            "creation_id": creation_id,
            "access_token": token,
        }))
        .await
        .map_err(|err| (DispatchStatus::Failed, err.to_string()))?;

    if !published.successful() {
        return Err((
            DispatchStatus::Failed,
            format!("Instagram publish HTTP {}", published.status()),
        ));
    }

    let pub_json: serde_json::Value = published.json().unwrap_or_default();
    Ok((pub_json["id"].as_str().map(str::to_string), None))
}

async fn send_x(
    cfg: &Automation,
    article: &Article,
    article_url: &str,
) -> Result<(Option<String>, Option<String>), (DispatchStatus, String)> {
    let Some(token) = cfg.x_access_token.as_deref().filter(|s| !s.trim().is_empty()) else {
        return Err((DispatchStatus::Skipped, "X_ACCESS_TOKEN is not configured.".to_string()));
    };

    let text = format!("{}\n\n{}\n#কালোচোখ", article.title, article_url);
    let response = client::post("https://api.x.com/2/tweets")
        .header("authorization", format!("Bearer {token}"))
        .json(json!({ "text": text }))
        .await
        .map_err(|err| (DispatchStatus::Failed, err.to_string()))?;

    if !response.successful() {
        return Err((
            DispatchStatus::Failed,
            format!("X API HTTP {}: {}", response.status(), response.text()),
        ));
    }

    let body: serde_json::Value = response.json().unwrap_or_default();
    let id = body["data"]["id"].as_str().map(str::to_string);
    Ok((id, None))
}
