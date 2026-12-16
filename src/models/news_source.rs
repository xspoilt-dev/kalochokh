use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Category, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SourceType {
    Rss,
    Api,
    Web,
    Manual,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AutomationMode {
    ReviewRequired,
    AutoPublish,
}

#[model]
pub struct NewsSource {
    pub id: u64,
    pub name: String,
    pub feed_url: String,
    #[default]
    pub source_type: SourceType,
    pub default_category_id: Option<u64>,
    #[default]
    pub automation_mode: AutomationMode,
    #[default]
    pub is_active: bool,
    pub last_fetched_at: Option<Timestamp>,
    pub last_error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "default_category_id")]
    pub category: BelongsTo<Option<Category>>,
}

pub struct NewsSourcePolicy;

#[policy]
impl NewsSourcePolicy {
    pub fn manage(user: &User) -> bool {
        user.can_publish()
    }
}

#[factory(NewsSource)]
pub struct NewsSourceFactory;

impl NewsSourceFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<NewsSource> {
        create!(NewsSource {
            name: fake.company(),
            feed_url: format!("https://example.com/{}.xml", fake.unique().slug()),
            source_type: SourceType::Rss,
            automation_mode: AutomationMode::ReviewRequired,
            is_active: true,
        })
    }
}
