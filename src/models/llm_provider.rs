use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct LlmProvider {
    pub id: u64,
    pub name: String,
    pub base_url: String,
    #[serde(skip)]
    pub api_key: String,
    pub model: String,
    #[default]
    pub reasoning_enabled: bool,
    #[default]
    pub reasoning_effort: String,
    #[default]
    pub json_mode: bool,
    #[default]
    pub max_tokens: i64,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct LlmProviderPolicy;

#[policy]
impl LlmProviderPolicy {
    pub fn manage(user: &User) -> bool {
        user.is_chief_admin()
    }
}
