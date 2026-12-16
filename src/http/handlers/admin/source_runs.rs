use laravel::inertia;
use laravel::prelude::*;

use crate::jobs::ingest_source::IngestSource;
use crate::models::{NewsSource, NewsSourcePolicy, User};

pub async fn store(Authenticated(user): Authenticated<User>, source: NewsSource) -> laravel::Result<Redirect> {
    user.authorize(NewsSourcePolicy::manage, ()).await?;

    IngestSource { source_id: source.id }.dispatch().await?;

    inertia::flash("toast", "Feed import queued.")?;
    Ok(Redirect::back())
}
