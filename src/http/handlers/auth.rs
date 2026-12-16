use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use crate::http::handlers::admin;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct LoginForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    head::merge(Head::new().title("Newsroom sign in").hidden_from_robots());

    inertia::render("Cp/Login", ())
}

pub async fn login(auth: Auth<User>, form: ValidRequest<LoginForm>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(10);
    let key = format!("cp-login:{}|{}", form.email, form.request().ip());
    rate_limit::check(&key, limit).await??;

    if let Err(err) = auth.attempt(&form.email, &form.password).remember(form.remember).await {
        rate_limit::hit(&key, limit).await?;
        return Err(err);
    }

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(admin::dashboard::show, ()))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/"))
}
