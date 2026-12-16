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
            route.post("/articles/bulk", admin::article_bulk_actions::store);
            route.get("/articles/{article}/edit", admin::articles::edit);
            route.put("/articles/{article}", admin::articles::update);
            route.delete("/articles/{article}", admin::articles::destroy);

            route.post("/articles/{article}/publish", admin::published_articles::store);
            route.delete("/articles/{article}/publish", admin::published_articles::destroy);
            route.post("/articles/{article}/dispatch", admin::article_dispatches::store);

            route.get("/categories", admin::categories::index);
            route.post("/categories", admin::categories::store);
            route.put("/categories/{category}", admin::categories::update);
            route.delete("/categories/{category}", admin::categories::destroy);

            route.get("/sources", admin::sources::index);
            route.post("/sources", admin::sources::store);
            route.put("/sources/{news_source}", admin::sources::update);
            route.delete("/sources/{news_source}", admin::sources::destroy);
            route.post("/sources/{news_source}/run", admin::source_runs::store);

            route.get("/media", admin::media::index);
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
