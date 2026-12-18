use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{admin, articles, auth, categories, feeds, home, search};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/category/{slug}", categories::show);
    route.get("/news/{id}", articles::show);
    route.get("/news/{id}/{slug}", articles::show_with_slug);
    route.get("/search", search::index);
    route.get("/rss.xml", feeds::rss);
    route.get("/sitemap.xml", feeds::sitemap);
    route.get("/news-sitemap.xml", feeds::news_sitemap);
    route.get("/robots.txt", feeds::robots);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/cp/login", auth::show_login);
        route.post("/cp/login", auth::login);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/cp/logout", auth::logout);

        route.prefix("/cp").group(|route| {
            route.get("/", admin::dashboard::show);

            route.get("/front-page", admin::front_page::edit);
            route.put("/front-page", admin::front_page::update);

            route.get("/articles", admin::articles::index);
            route.get("/articles/create", admin::articles::create);
            route.post("/articles", admin::articles::store);
            route.post("/article-draft", admin::article_drafts::preview);
            route.post("/article-assistant", admin::article_assistant::store);
            route.post("/articles/bulk", admin::article_bulk_actions::store);
            route.get("/article-selections", admin::article_selections::index);
            route.get("/articles/{article}/edit", admin::articles::edit);
            route.put("/articles/{article}", admin::articles::update);
            route.delete("/articles/{article}", admin::articles::destroy);

            route.post("/articles/{article}/publish", admin::published_articles::store);
            route.delete("/articles/{article}/publish", admin::published_articles::destroy);
            route.post("/articles/{article}/dispatch", admin::article_dispatches::store);
            route.post("/articles/{article}/editorial-brief", admin::editorial_briefs::store);
            route.post("/articles/{article}/source-image", admin::source_images::store);
            route.post("/articles/{article}/draft", admin::article_drafts::store);

            route.get("/categories", admin::categories::index);
            route.post("/categories", admin::categories::store);
            route.put("/categories/{category}", admin::categories::update);
            route.delete("/categories/{category}", admin::categories::destroy);

            route.get("/sources", admin::sources::index);
            route.get("/news-scrap", admin::news_scrap::index);
            route.post("/news-scrap", admin::news_scrap::store);
            route.get("/llm-providers", admin::llm_providers::index);
            route.post("/llm-providers", admin::llm_providers::store);
            route.put("/llm-providers/{llm_provider}", admin::llm_providers::update);
            route.delete("/llm-providers/{llm_provider}", admin::llm_providers::destroy);
            route.post("/llm-providers/{llm_provider}/test", admin::provider_connections::store);
            route.post("/sources", admin::sources::store);
            route.put("/sources/{news_source}", admin::sources::update);
            route.delete("/sources/{news_source}", admin::sources::destroy);
            route.post("/sources/{news_source}/run", admin::source_runs::store);

            route.get("/media", admin::media::index);
            route.get("/photo-cards", admin::photo_cards::index);
            route.put("/media/{media_asset}", admin::media::update);
            route.delete("/media/{media_asset}", admin::media::destroy);
            route.post("/uploads", admin::uploads::store);

            route.get("/users", admin::users::index);
            route.post("/users", admin::users::store);
            route.put("/users/{user}", admin::users::update);
            route.delete("/users/{user}", admin::users::destroy);

            route.get("/settings", admin::settings::index);
            route.put("/settings", admin::settings::update);
        });
    });

    route.fallback(async || laravel::abort(404));
}
