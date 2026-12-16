use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage;
use serde_json::json;

use crate::models::{ArticlePolicy, MediaAsset, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UploadCoverInput {
    #[validate(required, image, max_kilobytes(5120))]
    pub image: UploadedFile,
    pub caption: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<UploadCoverInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(ArticlePolicy::manage, ()).await?;

    let mime_type = input
        .image
        .content_type()
        .map(str::to_string)
        .unwrap_or_else(|| "image/jpeg".to_string());
    let size_bytes = input.image.size() as i64;

    let path = input.image.store("covers").disk("public").await?;
    let filename = path.rsplit('/').next().unwrap_or("upload.jpg").to_string();
    let url = storage::disk("public")?.url(&path).await?;

    let asset = create!(MediaAsset {
        uploaded_by: Some(user.id),
        filename,
        url: &url,
        caption: input.caption,
        mime_type,
        size_bytes,
    })
    .await?;

    Ok(Json(json!({ "id": asset.id, "url": url, "path": path })))
}
