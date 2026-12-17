use std::io::{self, Read};

use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::User;

/// Create the first production administrator from credentials supplied on stdin.
#[command("newsroom:provision-admin")]
async fn provision_admin(console: &mut Console) -> laravel::Result<()> {
    let mut credentials = String::new();
    io::stdin().take(1024).read_to_string(&mut credentials)?;
    let (email, password) = credentials
        .split_once('\n')
        .ok_or_else(|| io::Error::other("Expected an email and password on separate lines."))?;
    let password = password.trim_end_matches(['\r', '\n']);
    if !email.contains('@') || password.len() < 12 || password.contains(['\r', '\n']) {
        return Err(io::Error::other("Invalid administrator email or password.").into());
    }

    if let Some(user) = User::query().filter(User::email.eq(email)).first().await? {
        if !user.is_chief_admin() {
            return Err(io::Error::other("The requested email is already used by a non-admin account.").into());
        }
        console.line("Production administrator already exists.");
        return Ok(());
    }

    create!(User {
        name: "Newsroom Administrator",
        email,
        email_verified_at: laravel::now(),
        password,
        role: "admin",
    })
    .await?;
    console.line("Production administrator created.");
    Ok(())
}
