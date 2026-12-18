use laravel::http::client;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::config::services::Automation;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DraftedNews {
    pub title: String,
    pub subtitle: Option<String>,
    pub summary: String,
    pub tldr_points: Vec<String>,
    pub body: String,
    pub social_caption: String,
    pub is_ai_rewritten: bool,
}

pub async fn draft_bangla_article(
    source_name: &str,
    raw_title: &str,
    raw_summary: &str,
    source_url: &str,
) -> DraftedNews {
    let config = laravel::config();
    let cfg = config.section::<Automation>();

    if let Some(api_key) = cfg.openai_api_key.as_deref().filter(|k| !k.trim().is_empty())
        && let Ok(draft) = call_openai(api_key, raw_title, raw_summary, source_name).await
    {
        return draft;
    }

    if let Some(api_key) = cfg.gemini_api_key.as_deref().filter(|k| !k.trim().is_empty())
        && let Ok(draft) = call_gemini(api_key, raw_title, raw_summary, source_name).await
    {
        return draft;
    }

    fallback_draft(source_name, raw_title, raw_summary, source_url)
}

async fn call_openai(
    api_key: &str,
    raw_title: &str,
    raw_summary: &str,
    source_name: &str,
) -> laravel::Result<DraftedNews> {
    let prompt = build_editorial_prompt(raw_title, raw_summary, source_name);
    let response = client::post("https://api.openai.com/v1/chat/completions")
        .header("authorization", format!("Bearer {api_key}"))
        .json(json!({
            "model": "gpt-4o-mini",
            "response_format": { "type": "json_object" },
            "messages": [
                { "role": "system", "content": "You are a senior Bangla newsroom editor for Kalochokh (কালোচোখ). Always respond with valid JSON only." },
                { "role": "user", "content": prompt }
            ]
        }))
        .await?;

    if !response.successful() {
        return Err(std::io::Error::other(format!("OpenAI API returned {}", response.status())).into());
    }

    let body: serde_json::Value = response.json()?;
    let content = body["choices"][0]["message"]["content"].as_str().unwrap_or_default();

    parse_ai_json(content)
}

async fn call_gemini(
    api_key: &str,
    raw_title: &str,
    raw_summary: &str,
    source_name: &str,
) -> laravel::Result<DraftedNews> {
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent?key={api_key}"
    );
    let prompt = build_editorial_prompt(raw_title, raw_summary, source_name);

    let response = client::post(&url)
        .json(json!({
            "contents": [{ "parts": [{ "text": prompt }] }],
            "generationConfig": { "responseMimeType": "application/json" }
        }))
        .await?;

    if !response.successful() {
        return Err(std::io::Error::other(format!("Gemini API returned {}", response.status())).into());
    }

    let body: serde_json::Value = response.json()?;
    let content = body["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .unwrap_or_default();

    parse_ai_json(content)
}

fn build_editorial_prompt(raw_title: &str, raw_summary: &str, source_name: &str) -> String {
    format!(
        "Rewrite and synthesize the following news item into simple everyday Bangla with short sentences and familiar words for Kalochokh (কালোচোখ). Do NOT invent facts.\n\
         Source: {source_name}\nTitle: {raw_title}\nSummary: {raw_summary}\n\n\
         Return strict JSON with keys: title (string), subtitle (string|null), summary (string, 1-2 sentences), tldr_points (array of 2-3 short strings), body (string, 2-3 clear paragraphs separated by \\n\\n), social_caption (string with 2 hashtags)."
    )
}

fn parse_ai_json(raw: &str) -> laravel::Result<DraftedNews> {
    #[derive(Deserialize)]
    struct AiPayload {
        title: String,
        subtitle: Option<String>,
        summary: String,
        #[serde(default)]
        tldr_points: Vec<String>,
        body: String,
        #[serde(default)]
        social_caption: String,
    }

    let parsed: AiPayload = serde_json::from_str(raw.trim())?;
    Ok(DraftedNews {
        title: parsed.title,
        subtitle: parsed.subtitle,
        summary: parsed.summary.clone(),
        tldr_points: parsed.tldr_points,
        body: parsed.body,
        social_caption: if parsed.social_caption.is_empty() {
            parsed.summary
        } else {
            parsed.social_caption
        },
        is_ai_rewritten: true,
    })
}

fn fallback_draft(source_name: &str, raw_title: &str, raw_summary: &str, source_url: &str) -> DraftedNews {
    let clean_summary = if raw_summary.trim().is_empty() {
        format!("{raw_title} — বিস্তারিত জানতে মূল সূত্র দেখুন।")
    } else {
        raw_summary.trim().to_string()
    };

    DraftedNews {
        title: format!("[খসড়া] {raw_title}"),
        subtitle: Some(format!("{source_name} থেকে সংগৃহীত")),
        summary: clean_summary.clone(),
        tldr_points: vec![
            format!("উৎস: {source_name}"),
            "প্রকাশের আগে সম্পাদকের চূড়ান্ত যাচাই প্রয়োজন".to_string(),
        ],
        body: format!(
            "{clean_summary}\n\nমূল সূত্র: {source_url}\n\n(নোট: এআই এপিআই কী যুক্ত করলে স্বয়ংক্রিয়ভাবে পূর্ণাঙ্গ বাংলা প্রতিবেদন তৈরি হবে; বর্তমানে সম্পাদকের চূড়ান্ত সম্পাদনার জন্য প্রস্তুত।)"
        ),
        social_caption: format!("{raw_title}\n\n#কালোচোখ #বাংলাদেশ"),
        is_ai_rewritten: false,
    }
}
