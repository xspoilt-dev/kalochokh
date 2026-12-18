use crate::models::{Article, ArticlePolicy, MediaAsset, User};
use crate::services::article_drafting::source_story;
use crate::services::source_download::download;
use laravel::{model::create, prelude::*, storage};
use serde_json::{Value, json};

const MAX_BYTES: usize = 5 * 1024 * 1024;

pub async fn store(Authenticated(user): Authenticated<User>, article: Article) -> laravel::Result<Json<Value>> {
    user.authorize(ArticlePolicy::update, &article).await?;
    if article.source_url.is_none() {
        return Ok(Json(json!({"error":"This article has no news source."})));
    }
    let image = match &article.cover_image_url {
        Some(url) => Some(url.clone()),
        None => source_story(&article).await.ok().and_then(|story| story.image),
    };
    let Some(url) = image else {
        return Ok(Json(json!({"error":"No source image found."})));
    };
    let bytes = match download(&url, MAX_BYTES).await {
        Ok((_, bytes)) => bytes,
        _ => {
            return Ok(Json(
                json!({"error":"Could not copy the image. Upload a JPG, PNG or WebP up to 5 MB."}),
            ));
        }
    };
    let Some(kind) = infer::get(&bytes).filter(|k| matches!(k.mime_type(), "image/jpeg" | "image/png" | "image/webp"))
    else {
        return Ok(Json(
            json!({"error":"The source did not return a JPG, PNG or WebP image."}),
        ));
    };
    let filename = format!("{}.{}", uuid::Uuid::new_v4(), kind.extension());
    let path = format!("covers/{filename}");
    let disk = storage::disk("public")?;
    let size_bytes = bytes.len() as i64;
    disk.put(&path, bytes).await?;
    let url = disk.url(&path).await?;
    let asset = create!(MediaAsset {
        uploaded_by: Some(user.id),
        filename,
        url: &url,
        caption: article.cover_caption,
        mime_type: kind.mime_type(),
        size_bytes
    })
    .await?;
    Ok(Json(json!({"url":asset.url,"id":asset.id})))
}
