mod inspire;
mod provision_admin;

use laravel::schedule::{self, Schedule};

use crate::actions::publish_article;
use crate::jobs::ingest_source::IngestSource;
use crate::models::{Article, ArticleStatus, NewsSource};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(ingest_active_sources).cron("*/15 * * * *");
    schedule.call(publish_due_scheduled_articles).every_minute();
}

pub async fn ingest_active_sources() -> laravel::Result<()> {
    let sources = NewsSource::query().filter(NewsSource::is_active.eq(true)).get().await?;

    let mut seen = std::collections::HashSet::new();
    for source in sources {
        if !seen.insert(crate::services::news_scrap::source_key(&source.feed_url)) {
            continue;
        }
        IngestSource { source_id: source.id }.dispatch().await?;
    }

    Ok(())
}

pub async fn publish_due_scheduled_articles() -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    let due_articles = Article::query()
        .filter(
            Article::status.eq(ArticleStatus::Scheduled)
                & Article::scheduled_at.is_not_null()
                & Article::scheduled_at.le(now),
        )
        .get()
        .await?;

    for article in due_articles {
        publish_article(article).await?;
    }

    Ok(())
}
