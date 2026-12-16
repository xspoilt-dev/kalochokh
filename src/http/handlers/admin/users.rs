use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{User, UserPolicy};

#[laravel::input]
#[validate(authenticated)]
pub struct CreateStaffInput {
    #[validate(required, max_length(120))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, min_length(8))]
    pub password: Password,
    #[validate(required, one_of("admin", "editor", "reporter", "reader"))]
    pub role: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateStaffInput {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, one_of("admin", "editor", "reporter", "reader"))]
    pub role: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::manage, ()).await?;
    head::merge(Head::new().title("Editorial team").hidden_from_robots());

    let users = User::query().order_by(User::id.asc()).get().await?;

    Ok(inertia::render("Cp/Users", props! { users }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CreateStaffInput>,
) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage, ()).await?;

    let role = normalize_role(&input.role);
    create!(User {
        name: input.name,
        email: input.email,
        email_verified_at: laravel::now(),
        password: input.password,
        role,
    })
    .await?;

    inertia::flash("toast", "Team member added.")?;
    Ok(redirect!(index))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut target: User,
    Valid(input): Valid<UpdateStaffInput>,
) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage, ()).await?;

    if target.id == user.id && input.role != "admin" {
        inertia::flash("toast", "You cannot change your own admin role.")?;
        return Ok(redirect!(index));
    }
    let role = normalize_role(&input.role);
    update!(target { name: input.name, role }).await?;

    inertia::flash("toast", "Team member updated.")?;
    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, target: User) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage, ()).await?;

    if target.id == user.id {
        inertia::flash("toast", "You cannot delete your own account.")?;
        return Ok(redirect!(index));
    }

    target.delete().await?;
    inertia::flash("toast", "Team member removed.")?;
    Ok(redirect!(index))
}

fn normalize_role(raw: &str) -> &'static str {
    match raw {
        "admin" => "admin",
        "reporter" => "reporter",
        "reader" => "reader",
        _ => "editor",
    }
}
