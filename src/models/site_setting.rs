use std::collections::HashMap;

use laravel::auth::policy;
use laravel::model::{create, model, update};
use laravel::time::Timestamp;

use crate::models::{Article, ArticleStatus, User};

#[model]
pub struct SiteSetting {
    pub id: u64,
    pub key: String,
    pub value: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl SiteSetting {
    pub async fn front_page() -> laravel::Result<Vec<Article>> {
        let Some(setting) = Self::query().filter(Self::key.eq("front_page")).first().await? else {
            return Ok(Vec::new());
        };
        let ids: Vec<u64> = serde_json::from_str(&setting.value).unwrap_or_default();
        let mut articles = Article::query()
            .with(Article::category)
            .filter(
                Article::id.is_in(&ids) & Article::status.eq(ArticleStatus::Published) & Article::publish_web.eq(true),
            )
            .get()
            .await?;
        articles.sort_by_key(|article| ids.iter().position(|id| *id == article.id));
        Ok(articles)
    }

    pub async fn all_map() -> HashMap<String, String> {
        let mut map = Self::defaults();
        if let Ok(rows) = Self::query().get().await {
            for row in rows {
                map.insert(row.key, row.value);
            }
        }
        map
    }

    pub async fn set_value(key: &str, value: &str) -> laravel::Result<()> {
        if let Some(mut existing) = Self::query().filter(Self::key.eq(key)).first().await? {
            update!(existing { value: value }).await?;
        } else {
            create!(SiteSetting { key, value }).await?;
        }
        Ok(())
    }

    pub fn defaults() -> HashMap<String, String> {
        HashMap::from([
            ("contact_email".to_string(), String::new()),
            ("contact_phone".to_string(), String::new()),
            ("office_address".to_string(), String::new()),
            ("copyright_notice".to_string(), String::new()),
            ("footer_links".to_string(), "[]".to_string()),
            ("portal_name".to_string(), "কালোচোখ".to_string()),
            ("portal_tagline".to_string(), "সত্যের পাশে, সবসময়".to_string()),
            ("breaking_ticker_enabled".to_string(), "true".to_string()),
            ("facebook_url".to_string(), "https://facebook.com".to_string()),
            ("instagram_url".to_string(), "https://instagram.com".to_string()),
            ("x_url".to_string(), "https://x.com".to_string()),
            ("telegram_url".to_string(), "https://t.me".to_string()),
            (
                "footer_about".to_string(),
                "কালোচোখ একটি শতভাগ ডিজিটাল বাংলা সংবাদ পোর্টাল। ওয়েবসাইট, ফেসবুক, ইনস্টাগ্রাম, এক্স ও টেলিগ্রামে ২৪ ঘণ্টা বস্তুনিষ্ঠ সংবাদ পরিবেশনা।".to_string(),
            ),
            ("default_hashtags".to_string(), "#কালোচোখ #বাংলাদেশ".to_string()),
        ])
    }
}

pub struct SiteSettingPolicy;

#[policy]
impl SiteSettingPolicy {
    pub fn manage(user: &User) -> bool {
        user.is_chief_admin()
    }
}
