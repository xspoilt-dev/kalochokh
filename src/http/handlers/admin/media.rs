use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{MediaAsset, MediaAssetPolicy, User};

#[laravel::query]
pub struct MediaSearch {
    pub q: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Caption {
    #[validate(max_length(255))]
    pub caption: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(search): Query<MediaSearch>,
) -> laravel::Result<Page> {
    user.authorize(MediaAssetPolicy::manage, ()).await?;
    head::merge(Head::new().title("Media library").hidden_from_robots());

    let q = search.q.unwrap_or_default().trim().to_string();
    let mut query = MediaAsset::query();
    if !q.is_empty() {
        query = query.filter(MediaAsset::filename.contains(&q) | MediaAsset::caption.contains(&q));
    }
    let assets = query
        .with(MediaAsset::uploader)
        .order_by(MediaAsset::id.desc())
        .paginate(24)
        .await?
        .with_query_string();

    Ok(inertia::render("Cp/Media", props! { assets, q }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut asset: MediaAsset,
    Valid(input): Valid<Caption>,
) -> laravel::Result<Redirect> {
    user.authorize(MediaAssetPolicy::update, &asset).await?;
    update!(asset { caption: input.caption }).await?;
    inertia::flash("toast", "Caption saved.")?;
    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, asset: MediaAsset) -> laravel::Result<Redirect> {
    user.authorize(MediaAssetPolicy::update, &asset).await?;
    asset.delete().await?;

    inertia::flash("toast", "Image removed from the library.")?;
    Ok(redirect!(index))
}
