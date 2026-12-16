use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Article;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SocialPlatform {
    Telegram,
    Facebook,
    Instagram,
    X,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DispatchStatus {
    Queued,
    Sent,
    Failed,
    Skipped,
}

#[model]
pub struct SocialDispatch {
    pub id: u64,
    pub article_id: u64,
    pub platform: SocialPlatform,
    #[default]
    pub status: DispatchStatus,
    pub external_post_id: Option<String>,
    pub permalink: Option<String>,
    pub payload_preview: Option<String>,
    pub error_message: Option<String>,
    pub dispatched_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub article: BelongsTo<Article>,
}
