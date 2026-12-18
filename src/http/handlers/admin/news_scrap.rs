use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::jobs::scrap_all_articles::ScrapAllArticles;
use crate::models::{LlmProvider, NewsSource, NewsSourcePolicy, User};
use crate::services::news_scrap;

#[laravel::query]
pub struct ScrapFilters {
    pub source_id: Option<u64>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ScrapMode {
    Single,
    Bulk,
    All,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ScrapInput {
    #[validate(required)]
    pub source_id: u64,
    pub mode: ScrapMode,
    pub links: Option<Vec<String>>,
    pub provider_id: Option<u64>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ScrapFilters>,
) -> laravel::Result<Page> {
    user.authorize(NewsSourcePolicy::manage, ()).await?;
    head::merge(Head::new().title("News Scrap").hidden_from_robots());
    let mut sources = NewsSource::query()
        .filter(NewsSource::is_active.eq(true))
        .order_by(NewsSource::name.asc())
        .get()
        .await?;
    let mut seen = std::collections::HashSet::new();
    sources.sort_by_key(|s| (Some(s.id) != filters.source_id, s.name.clone(), s.id));
    sources.retain(|s| seen.insert(news_scrap::source_key(&s.feed_url)));
    let mut entries = Vec::new();
    let mut error = None;
    if let Some(id) = filters.source_id {
        if let Some(source) = sources.iter().find(|source| source.id == id) {
            match news_scrap::discover(source, news_scrap::DISCOVERY_LIMIT).await {
                Ok(items) => entries = news_scrap::preview(&items).await?,
                Err(_) => error = Some("Could not scan this source. Check its URL and feed type in News feeds."),
            }
        } else {
            error = Some("Source is unavailable.");
        }
    }
    let providers: Vec<_> = LlmProvider::query()
        .filter(LlmProvider::is_active.eq(true))
        .get()
        .await?
        .into_iter()
        .map(|provider| serde_json::json!({"id": provider.id, "name": provider.name}))
        .collect();
    Ok(inertia::render(
        "Cp/NewsScrap",
        props! { sources, entries, error, providers, source_id => filters.source_id },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ScrapInput>,
) -> laravel::Result<Redirect> {
    user.authorize(NewsSourcePolicy::manage, ()).await?;
    if let Some(id) = input.provider_id
        && !LlmProvider::query()
            .filter(LlmProvider::id.eq(id) & LlmProvider::is_active.eq(true))
            .exists()
            .await?
    {
        invalid!(provider_id => "Select an enabled LLM provider.");
    }
    let Some(mut source) = NewsSource::find(input.source_id).await? else {
        invalid!(source_id => "Select an available source.");
    };
    if matches!(input.mode, ScrapMode::All) {
        if !source.is_active || matches!(source.source_type, crate::models::SourceType::Manual) {
            invalid!(source_id => "Select an active feed or website.");
        }
        ScrapAllArticles {
            source_id: source.id,
            provider_id: input.provider_id,
        }
        .dispatch()
        .await?;
        inertia::flash(
            "toast",
            "Full source import queued. Check the review queue after it finishes.",
        )?;
        return Ok(Redirect::to("/cp/news-scrap"));
    }
    let items = match news_scrap::discover(&source, news_scrap::DISCOVERY_LIMIT).await {
        Ok(items) => items,
        Err(_) => invalid!(source_id => "The source could not be scanned. Check its configuration."),
    };
    let links = input.links.unwrap_or_default();
    match input.mode {
        ScrapMode::Single if links.len() != 1 => invalid!(links => "Select one article."),
        ScrapMode::Bulk if links.is_empty() => invalid!(links => "Select at least one article."),
        _ => {}
    }
    if !matches!(input.mode, ScrapMode::All) && links.iter().any(|link| !items.iter().any(|item| &item.link == link)) {
        invalid!(links => "The source changed. Scan it again and select articles.");
    }
    let selected = items
        .into_iter()
        .filter(|item| matches!(input.mode, ScrapMode::All) || links.contains(&item.link))
        .collect();
    let count = match news_scrap::import(&mut source, selected, input.provider_id).await {
        Ok(count) => count,
        Err(_) => invalid!(source_id => "Import failed. Check the source and make sure an active category exists."),
    };
    if matches!(input.mode, ScrapMode::Single)
        && input.provider_id.is_none()
        && let Some(article) = crate::models::Article::query()
            .filter(crate::models::Article::source_url.eq(&links[0]))
            .first()
            .await?
    {
        return Ok(Redirect::to(format!("/cp/articles/{}/edit", article.id)));
    }
    let message = if input.provider_id.is_some() {
        format!("{count} articles queued for AI writing.")
    } else {
        format!("{count} articles added to the review queue.")
    };
    inertia::flash("toast", message)?;
    Ok(Redirect::to("/cp/articles?status=pending_review"))
}
