use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Category, CategoryPolicy, User};
use crate::support::slug::make_slug;

#[laravel::input]
#[validate(authenticated)]
pub struct CategoryInput {
    #[validate(required, max_length(100))]
    pub name_bn: String,
    #[validate(max_length(100))]
    pub slug: Option<String>,
    #[validate(max_length(255))]
    pub description: Option<String>,
    #[validate(max_length(20))]
    pub color: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(CategoryPolicy::manage, ()).await?;
    head::merge(Head::new().title("Categories").hidden_from_robots());

    let categories = Category::query()
        .with_count(Category::articles)
        .order_by(Category::sort_order.asc())
        .order_by(Category::id.asc())
        .get()
        .await?;

    Ok(inertia::render("Cp/Categories", props! { categories }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CategoryInput>,
) -> laravel::Result<Redirect> {
    user.authorize(CategoryPolicy::manage, ()).await?;

    let slug = input
        .slug
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(make_slug)
        .unwrap_or_else(|| make_slug(&input.name_bn));

    create!(Category {
        name_bn: input.name_bn,
        slug,
        description: input.description,
        color: input.color.unwrap_or_else(|| "#E10600".to_string()),
        sort_order: input.sort_order,
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "Category added.")?;
    Ok(redirect!(index))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut category: Category,
    Valid(input): Valid<CategoryInput>,
) -> laravel::Result<Redirect> {
    user.authorize(CategoryPolicy::manage, ()).await?;

    let slug = input
        .slug
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(make_slug)
        .unwrap_or_else(|| category.slug.clone());

    update!(category {
        name_bn: input.name_bn,
        slug,
        description: input.description,
        color: input.color.unwrap_or_else(|| "#E10600".to_string()),
        sort_order: input.sort_order,
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "Category updated.")?;
    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, category: Category) -> laravel::Result<Redirect> {
    user.authorize(CategoryPolicy::manage, ()).await?;
    category.delete().await?;

    inertia::flash("toast", "Category deleted.")?;
    Ok(redirect!(index))
}
