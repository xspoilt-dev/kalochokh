use app::jobs::ingest_source::IngestSource;
use app::models::{
    Article, ArticleStatus, AutomationMode, Category, NewsSource, SiteSetting, SocialDispatch, SourceType, User,
};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

fn app_behind_traefik() -> Application {
    app::testing::configure()
        .with_env("APP_URL", "https://kalochokh.test")
        .with_env("KALOCHOKH_TRUSTED_PROXY", "192.0.2.10")
        .create()
}

#[laravel::test(app = app_behind_traefik)]
async fn sources_redirects_keep_https_behind_traefik(app: Application) -> laravel::Result<()> {
    app.get("/cp/sources")
        .with_ip([192, 0, 2, 10])
        .header("host", "kalochokh.test")
        .header("x-forwarded-proto", "https")
        .await
        .assert_header("location", "https://kalochokh.test/cp/login");

    let admin = User::factory().admin().create().await?;
    app.post("/cp/sources")
        .acting_as(&admin)
        .with_ip([192, 0, 2, 10])
        .header("host", "kalochokh.test")
        .header("x-forwarded-proto", "https")
        .form([
            ("name", "BBC Bangla"),
            ("feed_url", "https://news-api-v2.vercel.app/api/news"),
            ("source_type", "api"),
            ("automation_mode", "review_required"),
            ("is_active", "1"),
        ])
        .await
        .assert_header("location", "https://kalochokh.test/cp/sources");
    app.assert_database_has("news_sources", json!({ "name": "BBC Bangla", "is_active": true }))
        .await;

    Ok(())
}

#[laravel::test]
async fn public_readers_see_published_news_and_feeds(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    app.get("/category/national")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Public/CategoryShow")
        .has("articles.data");

    app.get("/search?q=ডিজিটাল")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Public/Search")
        .has("articles.data");

    app.get("/rss.xml")
        .await
        .assert_ok()
        .assert_see("<rss version=\"2.0\">")
        .assert_see("কালোচোখ");

    app.get("/sitemap.xml").await.assert_ok().assert_see("<urlset");

    let pending = Article::query()
        .filter(Article::status.eq(ArticleStatus::PendingReview))
        .first()
        .await?
        .expect("seeded pending review article");

    app.get(format!("/news/{}", pending.id)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn guests_and_non_admins_cannot_access_cp_panel(app: Application) -> laravel::Result<()> {
    app.get("/cp").await.assert_redirect_to("/cp/login");
    app.get("/admin").await.assert_not_found();

    let regular_user = create!(User {
        name: "পাঠক",
        email: "reader@kalochokh.com",
        password: "password",
        role: "reader",
    })
    .await?;

    app.get("/cp").acting_as(&regular_user).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn cp_admin_can_write_sanitize_html_publish_and_dispatch(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let category = create!(Category {
        name_bn: "জাতীয়",
        slug: "national",
    })
    .await?;

    app.post("/cp/articles")
        .acting_as(&admin)
        .json(json!({
            "category_id": category.id,
            "title": "ঢাকায় নতুন প্রযুক্তি হাব উদ্বোধন",
            "subtitle": "উদ্যোগ",
            "summary": "তরুণ উদ্যোক্তাদের জন্য নতুন প্রযুক্তি কেন্দ্র চালু হয়েছে।",
            "body": "<p>বিস্তারিত প্রতিবেদনে বলা হয়েছে নতুন এই কেন্দ্রে আধুনিক ল্যাব থাকবে।</p><script>alert(1)</script>",
            "tags": "ঢাকা, প্রযুক্তি",
            "status": "published",
            "is_breaking": true,
            "is_featured": true,
            "publish_web": true,
            "publish_telegram": true,
            "publish_facebook": true,
            "publish_instagram": false,
            "publish_x": true
        }))
        .await
        .assert_redirect();

    let article = Article::query()
        .filter(Article::title.eq("ঢাকায় নতুন প্রযুক্তি হাব উদ্বোধন"))
        .first()
        .await?
        .expect("article should be saved");

    assert_eq!(article.status, ArticleStatus::Published);
    assert!(article.published_at.is_some());
    assert!(!article.body.contains("<script>"));

    let dispatches = SocialDispatch::query()
        .filter(SocialDispatch::article_id.eq(article.id))
        .get()
        .await?;
    assert_eq!(dispatches.len(), 3);

    app.get(format!("/news/{}/{}", article.id, article.slug))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Public/ArticleShow");

    Ok(())
}

#[laravel::test]
async fn cp_admin_can_manage_categories_settings_and_approve_drafts(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let category = create!(Category {
        name_bn: "প্রযুক্তি",
        slug: "tech",
    })
    .await?;

    app.post("/cp/categories")
        .acting_as(&admin)
        .json(json!({
            "name_bn": "শিক্ষা",
            "slug": "education",
            "color": "#2563EB",
            "sort_order": 9,
            "is_active": true
        }))
        .await
        .assert_redirect();

    app.put("/cp/settings")
        .acting_as(&admin)
        .json(json!({
            "portal_name": "কালোচোখ",
            "portal_tagline": "সত্যের পাশে, সবসময়",
            "breaking_ticker_enabled": true,
            "facebook_url": "https://facebook.com/kalochokh",
            "instagram_url": "https://instagram.com/kalochokh",
            "x_url": "https://x.com/kalochokh",
            "telegram_url": "https://t.me/kalochokh"
        }))
        .await
        .assert_redirect();

    let settings = SiteSetting::all_map().await;
    assert_eq!(
        settings.get("facebook_url").map(String::as_str),
        Some("https://facebook.com/kalochokh")
    );

    let source = create!(NewsSource {
        name: "টেস্ট ফিড",
        feed_url: "https://feed.example.test/rss.xml",
        source_type: SourceType::Rss,
        default_category_id: Some(category.id),
        automation_mode: AutomationMode::ReviewRequired,
        is_active: true,
    })
    .await?;

    let _http = client::fake().with(
        "feed.example.test/*",
        r#"<rss><channel><item>
            <title>নতুন বাংলা এআই মডেল উন্মুক্ত</title>
            <link>https://feed.example.test/story/1</link>
            <description>গবেষকেরা নতুন ওপেন সোর্স মডেল প্রকাশ করেছেন।</description>
        </item></channel></rss>"#,
    );

    IngestSource { source_id: source.id }.handle().await?;

    let drafted = Article::query()
        .filter(Article::source_url.eq("https://feed.example.test/story/1"))
        .first()
        .await?
        .expect("ingested draft should exist");

    assert_eq!(drafted.status, ArticleStatus::PendingReview);
    assert!(!drafted.is_ai_assisted);
    assert!(!drafted.publish_web);

    app.post(format!("/cp/articles/{}/publish", drafted.id))
        .acting_as(&admin)
        .from("/cp")
        .await
        .assert_redirect();

    let unfinished = Article::find_or_fail(drafted.id).await?;
    assert_eq!(unfinished.status, ArticleStatus::PendingReview);

    Ok(())
}

#[laravel::test]
async fn json_feed_creates_private_leads_without_copying_bodies(_app: Application) -> laravel::Result<()> {
    let category = create!(Category {
        name_bn: "National",
        slug: "national"
    })
    .await?;
    let source = create!(NewsSource {
        name: "Licensed feed",
        feed_url: "https://feed.example.test/api",
        source_type: SourceType::Api,
        default_category_id: Some(category.id),
        automation_mode: AutomationMode::AutoPublish,
        is_active: true,
    })
    .await?;
    let _http = client::fake().with("feed.example.test/*", r#"{"data":[{"title":"A source lead","link":"https://feed.example.test/story/1","text":"Private source body"}]}"#);
    IngestSource { source_id: source.id }.handle().await?;
    IngestSource { source_id: source.id }.handle().await?;
    let article = Article::query()
        .filter(Article::source_url.eq("https://feed.example.test/story/1"))
        .first()
        .await?
        .unwrap();
    assert_eq!(article.status, ArticleStatus::PendingReview);
    assert!(!article.publish_web);
    assert!(!article.is_ai_assisted);
    assert!(!article.body.contains("Private source body"));
    assert_eq!(
        Article::query()
            .filter(Article::source_url.eq("https://feed.example.test/story/1"))
            .count()
            .await?,
        1
    );
    Ok(())
}

#[laravel::test]
async fn publishing_a_reviewed_import_reaches_the_homepage_and_feed(app: Application) -> laravel::Result<()> {
    let editor = User::factory().admin().create().await?;
    let category = Category::factory().create().await?;
    let story = create!(Article {
        category_id: category.id,
        title: "Reviewed report",
        slug: "reviewed-report",
        summary: "Ready for readers",
        body: "<p>Report</p>",
        source_url: Some("https://example.org/report"),
        status: ArticleStatus::PendingReview,
        publish_web: false
    })
    .await?;
    app.get("/").await.assert_inertia().has_count("latest", 0);
    app.post(format!("/cp/articles/{}/publish", story.id))
        .acting_as(&editor)
        .from("/cp")
        .await
        .assert_redirect();
    app.get("/").await.assert_inertia().equals("heroSlides.0.id", story.id);
    app.get("/rss.xml").await.assert_see("Reviewed report");
    for (action, count) in [("unweb", 0), ("web", 1)] {
        app.post("/cp/articles/bulk")
            .acting_as(&editor)
            .from("/cp/articles")
            .json(json!({"ids":[story.id],"action":action}))
            .await
            .assert_redirect();
        app.get("/").await.assert_inertia().has_count("latest", count);
    }
    Ok(())
}
