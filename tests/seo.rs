use app::models::{Article, ArticleStatus, Category};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

#[laravel::test]
async fn sitemaps_distinguish_public_archive_and_recent_news(app: Application) -> laravel::Result<()> {
    let category = Category::factory().create().await?;
    let now = laravel::now();
    let mut urls = Vec::new();
    for (slug, status, web, date) in [
        ("fresh", ArticleStatus::Published, true, now.minus(1.hours())),
        ("older", ArticleStatus::Published, true, now.minus(49.hours())),
        ("private-story", ArticleStatus::Published, false, now.minus(1.hours())),
        ("unpublished", ArticleStatus::Draft, true, now.minus(1.hours())),
    ] {
        let article = create!(Article {
            category_id: category.id,
            title: "A & B <test>",
            slug,
            summary: "Demo",
            body: "<p>Text</p>",
            status,
            publish_web: web,
            published_at: Some(date.timestamp())
        })
        .await?;
        urls.push(format!("/news/{}</loc>", article.id));
    }
    app.get("/robots.txt")
        .await
        .assert_ok()
        .assert_see("/sitemap.xml")
        .assert_see("/news-sitemap.xml");
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_see("/category/")
        .assert_see_html(&urls[0])
        .assert_see_html(&urls[1])
        .assert_see("<lastmod>")
        .assert_dont_see_html(&urls[2])
        .assert_dont_see_html(&urls[3]);
    app.get("/news-sitemap.xml")
        .await
        .assert_ok()
        .assert_see_html(&urls[0])
        .assert_see_html("<news:title>A &amp; B &lt;test&gt;</news:title>")
        .assert_dont_see_html(&urls[1])
        .assert_dont_see_html(&urls[2])
        .assert_dont_see_html(&urls[3]);
    app.get("/sitemap.xml?page=0").await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn article_aliases_point_to_one_news_article(app: Application) -> laravel::Result<()> {
    let category = Category::factory().create().await?;
    let article = create!(Article {
        category_id: category.id,
        title: "News",
        slug: "ঢাকা",
        summary: "Demo",
        body: "<p>Text</p>",
        status: ArticleStatus::Published,
        publish_web: true,
        published_at: Some(laravel::now().timestamp()),
        cover_image_url: Some("/images/news.jpg".to_string())
    })
    .await?;
    let canonical = format!(
        "{}/news/{}",
        laravel::config().app.url.trim_end_matches('/'),
        article.id
    );
    for suffix in ["/%E0%A6%A2%E0%A6%BE%E0%A6%95%E0%A6%BE", "/old-slug?ref=other"] {
        app.get(format!("/news/{}{suffix}", article.id))
            .await
            .assert_status(301)
            .assert_header("location", &format!("/news/{}", article.id));
    }
    app.get(format!("/news/{}", article.id))
        .await
        .assert_ok()
        .assert_head()
        .schema("NewsArticle")
        .link("canonical", &canonical)
        .meta("robots", "max-image-preview:large");
    app.get("/rss.xml")
        .await
        .assert_see_html(&format!("<link>{canonical}</link>"));
    app.get("/sitemap.xml").await.assert_see(&canonical);
    Ok(())
}

#[laravel::test]
async fn editors_can_save_search_metadata_and_ordered_keywords(app: Application) -> laravel::Result<()> {
    let admin = app::models::User::factory().admin().create().await?;
    let category = Category::factory().create().await?;
    app.put("/cp/settings")
        .acting_as(&admin)
        .json(json!({
            "portal_name":"Newsroom","portal_tagline":"The news",
            "homepage_title":"Daily briefing","homepage_description":"Local reporting"
        }))
        .await
        .assert_redirect();
    app.get("/")
        .await
        .assert_head()
        .title("Daily briefing")
        .meta("description", "Local reporting")
        .schema("WebSite");
    app.post("/cp/articles")
        .acting_as(&admin)
        .json(json!({
            "category_id":category.id,"title":"News","summary":"Summary","body":"<p>Good day</p>",
            "tags":" #ঢাকা, Tech, ঢাকা, TECH,  ","status":"published","publish_web":true,
            "meta_title":"Custom headline","meta_description":"Custom description"
        }))
        .await
        .assert_redirect();
    let article = Article::query().first().await?.unwrap();
    assert_eq!(article.tags.as_deref(), Some("ঢাকা, Tech"));
    app.get(format!("/news/{}", article.id))
        .await
        .assert_head()
        .meta("description", "Custom description")
        .schema("NewsArticle");
    Ok(())
}
