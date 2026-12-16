use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Automation {
    #[env("GEMINI_API_KEY")]
    pub gemini_api_key: Option<String>,
    #[env("OPENAI_API_KEY")]
    pub openai_api_key: Option<String>,
    #[env("TELEGRAM_BOT_TOKEN")]
    pub telegram_bot_token: Option<String>,
    #[env("TELEGRAM_CHANNEL_ID")]
    pub telegram_channel_id: Option<String>,
    #[env("TELEGRAM_ADMIN_CHAT_ID")]
    pub telegram_admin_chat_id: Option<String>,
    #[env("META_PAGE_ID")]
    pub meta_page_id: Option<String>,
    #[env("META_PAGE_ACCESS_TOKEN")]
    pub meta_page_access_token: Option<String>,
    #[env("INSTAGRAM_ACCOUNT_ID")]
    pub instagram_account_id: Option<String>,
    #[env("X_ACCESS_TOKEN")]
    pub x_access_token: Option<String>,
}
