use laravel::model::{create, update};
use laravel::queue::{Queueable, job};

use crate::models::{Article, ArticleStatus, Category, NewsSource, SourceType};
use crate::services::rss;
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

        if source.source_type == SourceType::Manual {
            return Ok(());
        }
        let entries = match match source.source_type {
            SourceType::Rss => rss::fetch_rss_entries(&source.feed_url, 5).await,
            SourceType::Api => rss::fetch_api_entries(&source.feed_url, 5).await,
            SourceType::Web => rss::fetch_web_entries(&source.feed_url, 5).await,
            SourceType::Manual => unreachable!(),
        } {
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

            if !rss::is_web_url(&entry.link) {
                continue;
            }
            let mut slug = make_slug(&entry.title);
            if Article::query().filter(Article::slug.eq(&slug)).exists().await? {
                slug = format!("{slug}-{}", laravel::now().timestamp().as_second());
            }

            create!(Article {
                category_id,
                source_id: Some(source.id),
                title: entry.title,
                slug,
                summary: "Source lead — verify facts and write an original report before publishing.",
                body: format!("Source: {}\n{}", source.name, entry.link),
                source_name: Some(source.name.clone()),
                source_url: Some(entry.link),
                status: ArticleStatus::PendingReview,
                is_ai_assisted: false,
                publish_web: false,
            })
            .await?;
        }

        update!(source {
            last_fetched_at: Some(laravel::now()),
            last_error: None::<String>,
        })
        .await?;

        Ok(())
    }
}
