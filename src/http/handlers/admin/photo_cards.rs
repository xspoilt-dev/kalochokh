use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{MediaAsset, MediaAssetPolicy, User};

#[laravel::query]
pub struct CardImage {
    pub media_id: Option<u64>,
}

pub async fn index(Authenticated(user): Authenticated<User>, Query(image): Query<CardImage>) -> laravel::Result<Page> {
    user.authorize(MediaAssetPolicy::manage, ()).await?;
    head::merge(Head::new().title("Photo cards").hidden_from_robots());

    let assets = MediaAsset::query()
        .order_by(MediaAsset::id.desc())
        .limit(60)
        .get()
        .await?;
    let selected = match image.media_id {
        Some(id) => MediaAsset::find(id).await?,
        None => None,
    };

    Ok(inertia::render("Cp/PhotoCards", props! { assets, selected }))
}
