use laravel::auth::policy;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct MediaAsset {
    pub id: u64,
    pub uploaded_by: Option<u64>,
    pub filename: String,
    pub url: String,
    pub caption: Option<String>,
    #[default]
    pub mime_type: String,
    #[default]
    pub size_bytes: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "uploaded_by")]
    pub uploader: BelongsTo<Option<User>>,
}

pub struct MediaAssetPolicy;

#[policy]
impl MediaAssetPolicy {
    pub fn update(user: &User, asset: &MediaAsset) -> bool {
        user.can_publish() || (user.role == "reporter" && asset.uploaded_by == Some(user.id))
    }
    pub fn manage(user: &User) -> bool {
        user.is_admin()
    }
}
