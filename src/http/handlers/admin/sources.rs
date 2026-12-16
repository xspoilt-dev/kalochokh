use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{AutomationMode, Category, NewsSource, NewsSourcePolicy, SourceType, User};

#[laravel::input]
#[validate(authenticated)]
pub struct SourceInput {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, url, max_length(500))]
    pub feed_url: String,
    pub source_type: SourceType,
    pub default_category_id: Option<u64>,
    pub automation_mode: AutomationMode,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(NewsSourcePolicy::manage, ()).await?;
    head::merge(Head::new().title("News feeds").hidden_from_robots());

    let sources = NewsSource::query()
        .with(NewsSource::category)
        .order_by(NewsSource::id.desc())
        .get()
        .await?;

    let categories = Category::query()
        .filter(Category::is_active.eq(true))
        .order_by(Category::sort_order.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Cp/Sources",
        props! {
            sources,
            categories,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SourceInput>,
) -> laravel::Result<Redirect> {
    user.authorize(NewsSourcePolicy::manage, ()).await?;

    create!(NewsSource {
        name: input.name,
        feed_url: input.feed_url,
        source_type: input.source_type,
        default_category_id: input.default_category_id,
        automation_mode: input.automation_mode,
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "Feed added.")?;
    Ok(redirect!(index))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut source: NewsSource,
    Valid(input): Valid<SourceInput>,
) -> laravel::Result<Redirect> {
    user.authorize(NewsSourcePolicy::manage, ()).await?;

    update!(source {
        name: input.name,
        feed_url: input.feed_url,
        source_type: input.source_type,
        default_category_id: input.default_category_id,
        automation_mode: input.automation_mode,
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "Feed updated.")?;
    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, source: NewsSource) -> laravel::Result<Redirect> {
    user.authorize(NewsSourcePolicy::manage, ()).await?;
    source.delete().await?;

    inertia::flash("toast", "Feed deleted.")?;
    Ok(redirect!(index))
}
