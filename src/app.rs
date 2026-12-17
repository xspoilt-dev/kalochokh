use laravel::foundation::ApplicationBuilder;
use laravel::head::{Feed, Head, Icon, OgImage, OgType, Robots, TwitterCard};
use laravel::{Application, inertia, model};

use crate::config::proxy::Proxy;
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_errors(|errors, _| {
            errors.dont_flash(["api_key"]);
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_head(|head, _| {
            head.defaults(
                Head::new()
                    .title_template("%s | কালোচোখ")
                    .description("কালোচোখ (Kalochokh) — সত্যের পাশে, সবসময়।")
                    .canonical()
                    .og_type(OgType::Website)
                    .og_site_name("কালোচোখ")
                    .og_image(
                        OgImage::new("/images/kalochokh-og.jpg")
                            .alt("কালোচোখ — সত্যের পাশে, সবসময়")
                            .size(1200, 630),
                    )
                    .twitter_card(TwitterCard::SummaryLargeImage)
                    .icon(Icon::new("/images/kalochokh-mark.png"))
                    .feed(Feed::rss("/rss.xml").title("কালোচোখ RSS")),
            );
            head.errors(Head::new().robots([Robots::NoIndex, Robots::Follow]));
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            if let Some(ip) = config.get::<Proxy>().and_then(Proxy::trusted_ip) {
                middleware.trust_proxies([ip.to_string()]);
            }
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
