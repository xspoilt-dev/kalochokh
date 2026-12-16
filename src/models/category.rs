use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Article, User};

#[model]
pub struct Category {
    pub id: u64,
    pub name_bn: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub color: String,
    #[default]
    pub sort_order: i32,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub articles: HasMany<Article>,
}

pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn manage(user: &User) -> bool {
        user.can_publish()
    }
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        let slug = fake.unique().slug();
        create!(Category {
            name_bn: format!("বিভাগ {slug}"),
            slug,
            color: "#E10600",
            sort_order: 0,
            is_active: true,
        })
    }
}
