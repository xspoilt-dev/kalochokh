use laravel::model::{create, update};
use serde::Serialize;

use crate::jobs::write_article::WriteArticle;
use crate::models::{Article, ArticleStatus, Category, NewsSource, SourceType};
use crate::services::rss::{self, FeedEntry};
use crate::support::slug::make_slug;

pub const DISCOVERY_LIMIT: usize = 100;
const LEAD_SUMMARY: &str = "Source lead — verify facts and write an original report before publishing.";

#[derive(Serialize)]
pub struct ScrapEntry {
    pub image_url: Option<String>,
    pub title: String,
    pub link: String,
    pub article_id: Option<u64>,
    pub imported: bool,
    pub can_generate: bool,
}

pub async fn discover(source: &NewsSource, limit: usize) -> laravel::Result<Vec<FeedEntry>> {
    if !source.is_active {
        return Err(std::io::Error::other("This source is paused.").into());
    }
    let entries = match source.source_type {
        SourceType::Rss => rss::fetch_rss_entries(&source.feed_url, limit).await?,
        SourceType::Api => rss::fetch_api_entries(&source.feed_url, limit).await?,
        SourceType::Web => rss::fetch_web_entries(&source.feed_url, limit).await?,
        SourceType::Manual => return Err(std::io::Error::other("Manual sources cannot be scanned.").into()),
    };
    let mut seen = std::collections::HashSet::new();
    Ok(entries
        .into_iter()
        .map(|mut item| {
            item.image_url = item
                .image_url
                .as_deref()
                .and_then(|src| rss::image_link(&item.link, src));
            item
        })
        .filter(|entry| {
            rss::is_web_url(&entry.link) && !entry.title.trim().is_empty() && seen.insert(entry.link.clone())
        })
        .collect())
}

pub async fn preview(entries: &[FeedEntry]) -> laravel::Result<Vec<ScrapEntry>> {
    let mut result = Vec::new();
    for entry in entries {
        let existing = Article::query()
            .filter(Article::source_url.eq(&entry.link))
            .first()
            .await?;
        result.push(ScrapEntry {
            image_url: entry.image_url.clone(),
            title: entry.title.clone(),
            link: entry.link.clone(),
            article_id: existing.as_ref().map(|a| a.id),
            imported: existing.is_some(),
            can_generate: existing.as_ref().is_some_and(|article| {
                article.status == ArticleStatus::PendingReview
                    && is_source_lead(article)
                    && article.draft_generation_status.as_deref() != Some("queued")
            }),
        });
    }
    Ok(result)
}

pub async fn import(
    source: &mut NewsSource,
    entries: Vec<FeedEntry>,
    provider_id: Option<u64>,
) -> laravel::Result<usize> {
    let category_id = match source.default_category_id {
        Some(id) => id,
        None => {
            Category::query()
                .filter(Category::is_active.eq(true))
                .order_by(Category::sort_order.asc())
                .first()
                .await?
                .ok_or_else(|| std::io::Error::other("Create an active category before importing."))?
                .id
        }
    };
    let mut count = 0;
    for entry in entries {
        if !rss::is_web_url(&entry.link) {
            continue;
        }
        if let Some(mut existing) = Article::query()
            .filter(Article::source_url.eq(&entry.link))
            .first()
            .await?
        {
            if let Some(provider_id) = provider_id
                && existing.status == ArticleStatus::PendingReview
                && is_source_lead(&existing)
                && existing.draft_generation_status.as_deref() != Some("queued")
            {
                update!(existing {
                    draft_generation_status: Some("queued"),
                    draft_generation_error: None::<String>
                })
                .await?;
                WriteArticle {
                    article_id: existing.id,
                    provider_id,
                }
                .dispatch()
                .await?;
                count += 1;
            }
            continue;
        }
        let title: String = entry.title.chars().take(255).collect();
        let base = make_slug(&title);
        let mut slug = base.clone();
        let mut suffix = 1;
        while Article::query().filter(Article::slug.eq(&slug)).exists().await? {
            slug = format!("{base}-{suffix}");
            suffix += 1;
        }
        let article = create!(Article {
            category_id,
            source_id: Some(source.id),
            title,
            slug,
            summary: LEAD_SUMMARY,
            body: "",
            source_text: entry.full_text,
            cover_image_url: entry.image_url.filter(|u| u.starts_with("https://") && u.len() <= 500),
            source_name: Some(source.name.clone()),
            source_url: Some(entry.link),
            status: ArticleStatus::PendingReview,
            is_ai_assisted: false,
            draft_generation_status: provider_id.map(|_| "queued".to_string()),
            publish_web: false,
            publish_telegram: false,
        })
        .await?;
        if let Some(provider_id) = provider_id {
            WriteArticle {
                article_id: article.id,
                provider_id,
            }
            .dispatch()
            .await?;
        } else if article.source_text.is_none() {
            crate::jobs::fetch_source_text::FetchSourceText { article_id: article.id }
                .dispatch()
                .await?;
        }
        count += 1;
    }
    update!(source {
        last_fetched_at: Some(laravel::now()),
        last_error: None::<String>
    })
    .await?;
    Ok(count)
}

pub fn is_source_lead(article: &Article) -> bool {
    matches!(article.status, ArticleStatus::PendingReview | ArticleStatus::Draft) && untouched_source(article)
}

pub fn untouched_source(article: &Article) -> bool {
    !article.is_ai_assisted
        && article.summary == LEAD_SUMMARY
        && (article.body.is_empty() || article.body.starts_with("Source: "))
}

pub fn source_key(feed: &str) -> String {
    let normal = feed.trim().trim_end_matches('/');
    if normal == "https://news-api-v2.vercel.app" {
        return format!("{normal}/api/news");
    }
    normal.to_owned()
}
