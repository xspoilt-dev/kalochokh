use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{SiteSetting, SiteSettingPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSettingsInput {
    #[validate(required, max_length(120))]
    pub portal_name: String,
    #[validate(required, max_length(180))]
    pub portal_tagline: String,
    #[validate(max_length(150))]
    pub homepage_title: Option<String>,
    #[validate(max_length(350))]
    pub homepage_description: Option<String>,
    #[serde(default)]
    pub breaking_ticker_enabled: bool,
    #[validate(max_length(300))]
    pub facebook_url: Option<String>,
    #[validate(max_length(300))]
    pub instagram_url: Option<String>,
    #[validate(max_length(300))]
    pub x_url: Option<String>,
    #[validate(max_length(300))]
    pub telegram_url: Option<String>,
    pub footer_about: Option<String>,
    #[validate(email, max_length(254))]
    pub contact_email: Option<String>,
    #[validate(max_length(80))]
    pub contact_phone: Option<String>,
    #[validate(max_length(500))]
    pub office_address: Option<String>,
    #[validate(max_length(300))]
    pub copyright_notice: Option<String>,
    #[validate(max_length(4000))]
    pub footer_links: Option<String>,
    pub default_hashtags: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SiteSettingPolicy::manage, ()).await?;
    head::merge(Head::new().title("Site settings").hidden_from_robots());

    let settings = SiteSetting::all_map().await;

    Ok(inertia::render("Cp/Settings", props! { settings }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<UpdateSettingsInput>,
) -> laravel::Result<Redirect> {
    user.authorize(SiteSettingPolicy::manage, ()).await?;

    let links: Vec<serde_json::Value> =
        serde_json::from_str(input.footer_links.as_deref().unwrap_or("[]")).unwrap_or_default();
    if links.len() > 8
        || links.iter().any(|link| {
            let label = link["label"].as_str().unwrap_or_default().trim();
            let url = link["url"].as_str().unwrap_or_default();
            label.is_empty()
                || label.len() > 120
                || !(url.starts_with("https://") || (url.starts_with('/') && !url.starts_with("//")))
                || url.contains('\\')
        })
    {
        laravel::validation::invalid!(footer_links => "Enter valid labels and HTTPS or local URLs.");
    }
    for (key, value) in [
        ("homepage_title", input.homepage_title.as_deref()),
        ("homepage_description", input.homepage_description.as_deref()),
        ("contact_email", input.contact_email.as_deref()),
        ("contact_phone", input.contact_phone.as_deref()),
        ("office_address", input.office_address.as_deref()),
        ("copyright_notice", input.copyright_notice.as_deref()),
        ("footer_links", input.footer_links.as_deref()),
    ] {
        SiteSetting::set_value(key, value.unwrap_or_default().trim()).await?;
    }
    SiteSetting::set_value("portal_name", input.portal_name.trim()).await?;
    SiteSetting::set_value("portal_tagline", input.portal_tagline.trim()).await?;
    SiteSetting::set_value(
        "breaking_ticker_enabled",
        if input.breaking_ticker_enabled { "true" } else { "false" },
    )
    .await?;
    SiteSetting::set_value(
        "facebook_url",
        input.facebook_url.as_deref().unwrap_or("https://facebook.com").trim(),
    )
    .await?;
    SiteSetting::set_value(
        "instagram_url",
        input.instagram_url.as_deref().unwrap_or("https://instagram.com").trim(),
    )
    .await?;
    SiteSetting::set_value("x_url", input.x_url.as_deref().unwrap_or("https://x.com").trim()).await?;
    SiteSetting::set_value(
        "telegram_url",
        input.telegram_url.as_deref().unwrap_or("https://t.me").trim(),
    )
    .await?;
    SiteSetting::set_value("footer_about", input.footer_about.as_deref().unwrap_or_default().trim()).await?;
    SiteSetting::set_value(
        "default_hashtags",
        input.default_hashtags.as_deref().unwrap_or("#কালোচোখ").trim(),
    )
    .await?;

    inertia::flash("toast", "Settings saved.")?;
    Ok(redirect!(index))
}
