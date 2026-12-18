use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Category, NewsSource, SocialDispatch, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ArticleStatus {
    Draft,
    PendingReview,
    Scheduled,
    Published,
    Archived,
}

#[model]
pub struct Article {
    pub id: u64,
    pub category_id: u64,
    pub author_id: Option<u64>,
    pub source_id: Option<u64>,
    pub title: String,
    pub subtitle: Option<String>,
    pub slug: String,
    pub summary: String,
    pub tldr_points: Option<String>,
    pub body: String,
    pub cover_image_url: Option<String>,
    pub cover_caption: Option<String>,
    pub source_name: Option<String>,
    #[serde(skip)]
    pub source_text: Option<String>,
    pub source_url: Option<String>,
    pub tags: Option<String>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    #[default]
    pub status: ArticleStatus,
    #[default]
    pub is_breaking: bool,
    #[default]
    pub is_featured: bool,
    #[default]
    pub is_ai_assisted: bool,
    pub draft_generation_status: Option<String>,
    pub draft_generation_error: Option<String>,
    #[default]
    pub publish_web: bool,
    #[default]
    pub publish_telegram: bool,
    #[default]
    pub publish_facebook: bool,
    #[default]
    pub publish_instagram: bool,
    #[default]
    pub publish_x: bool,
    pub social_caption: Option<String>,
    #[default]
    pub views_count: i64,
    pub scheduled_at: Option<Timestamp>,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[belongs_to]
    pub author: BelongsTo<Option<User>>,
    #[belongs_to]
    pub source: BelongsTo<Option<NewsSource>>,
    #[has_many]
    pub dispatches: HasMany<SocialDispatch>,
}

pub struct ArticlePolicy;

#[policy]
impl ArticlePolicy {
    pub fn manage(user: &User) -> bool {
        user.is_admin()
    }

    pub fn publish(user: &User) -> bool {
        user.can_publish()
    }

    pub fn update(user: &User, article: &Article) -> bool {
        user.can_publish()
            || (user.role == "reporter"
                && article.author_id == Some(user.id)
                && matches!(article.status, ArticleStatus::Draft | ArticleStatus::PendingReview))
    }

    pub fn delete(user: &User, _article: &Article) -> bool {
        user.can_publish()
    }
}

#[factory(Article)]
pub struct ArticleFactory;

impl ArticleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Article> {
        let slug = fake.unique().slug();
        create!(Article {
            category_id: 1,
            title: fake.sentence(),
            slug,
            summary: fake.paragraph(),
            body: fake.paragraphs(3),
            status: ArticleStatus::Published,
            published_at: laravel::now(),
        })
    }

    pub fn pending_review(self) -> Self {
        self.state(|article, _| {
            article
                .status(ArticleStatus::PendingReview)
                .is_ai_assisted(true)
                .published_at(None::<Timestamp>)
        })
    }

    pub fn draft(self) -> Self {
        self.state(|article, _| article.status(ArticleStatus::Draft).published_at(None::<Timestamp>))
    }
}
