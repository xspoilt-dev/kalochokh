use laravel::model::{create, update};
use laravel::queue::{Queueable, job};

use crate::actions::publish_article;
use crate::models::{Article, ArticleStatus, AutomationMode, Category, NewsSource};
use crate::services::{ai_writer, rss};
use crate::support::slug::make_slug;

#[derive(Queueable)]
pub struct IngestSource {
    pub source_id: u64,
}

#[job]
impl IngestSource {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(mut source) = NewsSource::find(self.source_id).await? else {
            return Ok(());
        };

        if !source.is_active {
            return Ok(());
        }

        let entries = match rss::fetch_rss_entries(&source.feed_url, 5).await {
            Ok(items) => items,
            Err(err) => {
                update!(source {
                    last_fetched_at: Some(laravel::now()),
                    last_error: Some(err.to_string()),
                })
                .await?;
                return Ok(());
            }
        };

        let category_id = match source.default_category_id {
            Some(id) => id,
            None => Category::query()
                .order_by(Category::sort_order.asc())
                .first()
                .await?
                .map(|c| c.id)
                .unwrap_or(1),
        };

        for entry in entries {
            let exists = Article::query()
                .filter(Article::source_url.eq(&entry.link))
                .exists()
                .await?;

            if exists {
                continue;
            }

            let drafted =
                ai_writer::draft_bangla_article(&source.name, &entry.title, &entry.summary, &entry.link).await;

            let mut slug = make_slug(&drafted.title);
            if Article::query().filter(Article::slug.eq(&slug)).exists().await? {
                slug = format!("{slug}-{}", laravel::now().timestamp().as_second());
            }

            let tldr_json = serde_json::to_string(&drafted.tldr_points).unwrap_or_default();
            let article = create!(Article {
                category_id,
                source_id: Some(source.id),
                title: drafted.title,
                subtitle: drafted.subtitle,
                slug,
                summary: drafted.summary,
                tldr_points: Some(tldr_json),
                body: drafted.body,
                cover_image_url: entry.image_url,
                source_name: Some(source.name.clone()),
                source_url: Some(entry.link),
                status: ArticleStatus::PendingReview,
                is_ai_assisted: true,
                publish_web: true,
                publish_telegram: true,
                social_caption: Some(drafted.social_caption),
            })
            .await?;

            if source.automation_mode == AutomationMode::AutoPublish {
                publish_article(article).await?;
            }
        }

        update!(source {
            last_fetched_at: Some(laravel::now()),
            last_error: None::<String>,
        })
        .await?;

        Ok(())
    }
}
