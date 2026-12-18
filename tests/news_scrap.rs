use app::jobs::scrap_all_articles::ScrapAllArticles;
use app::jobs::write_article::WriteArticle;
use app::models::{Article, ArticleStatus, Category, LlmProvider, NewsSource, SourceType, User};
use app::services::rss;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn queued_writing_creates_review_drafts_without_publishing(_app: Application) -> laravel::Result<()> {
    let category = Category::factory().create().await?;
    let source = create!(NewsSource {
        name: "BBC Bangla",
        feed_url: "https://news-api-v2.vercel.app/api/news",
        source_type: SourceType::Api,
        default_category_id: Some(category.id),
        is_active: true,
    })
    .await?;
    let provider = create!(LlmProvider {
        name: "Test",
        base_url: "https://llm.example.test/v1",
        api_key: laravel::crypt::encrypt_string("test-key")?,
        model: "test-model",
        is_active: true,
    })
    .await?;
    let _http = client::fake()
        .with("news-api-v2.vercel.app/api/article/abc123", json!({"success": true, "data": {"text": "Verified reporting facts."}}))
        .with("llm.example.test/*", json!({"choices": [{"message": {"content": "{\"title\":\"নতুন শিরোনাম\",\"summary\":\"সংক্ষিপ্ত সংবাদ\",\"body\":\"প্রথম অনুচ্ছেদ।\\n\\nদ্বিতীয় অনুচ্ছেদ।\"}"}}]}));
    let article = create!(Article {
        category_id: category.id,
        source_id: Some(source.id),
        title: "Lead",
        slug: "lead",
        summary: "Source lead — verify facts and write an original report before publishing.",
        body: "Source: BBC Bangla",
        source_name: Some("BBC Bangla".to_string()),
        source_url: Some("https://www.bbc.com/bengali/articles/abc123".to_string()),
        status: ArticleStatus::PendingReview,
        draft_generation_status: Some("queued".to_string()),
        publish_web: false,
    })
    .await?;
    WriteArticle {
        article_id: article.id,
        provider_id: provider.id,
    }
    .handle()
    .await?;
    let article = Article::find_or_fail(article.id).await?;
    assert!(article.is_ai_assisted);
    assert_eq!(article.draft_generation_status.as_deref(), Some("complete"));
    assert!(article.body.contains("<p>"));
    assert_eq!(article.status, ArticleStatus::PendingReview);
    assert!(!article.publish_web);
    Ok(())
}

#[laravel::test]
#[ignore = "Requires the hosted BBC API to be available"]
async fn bbc_hosted_api_live(_app: Application) -> laravel::Result<()> {
    let entries = rss::fetch_api_entries("https://news-api-v2.vercel.app/", 5).await?;
    assert!(!entries.is_empty());
    assert!(
        entries
            .iter()
            .all(|entry| entry.link.starts_with("https://") && !entry.title.is_empty())
    );
    Ok(())
}

#[laravel::test]
async fn bbc_hosted_root_uses_json_and_follows_pages(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with("news-api-v2.vercel.app/api/news?limit=500&offset=0", json!({
            "success": true, "total": 3, "data": [
                {"title": "First", "link": "https://www.bbc.com/bengali/articles/one", "description": "Summary"},
                {"title": "Second", "link": "https://www.bbc.com/bengali/articles/two"}
            ]
        }))
        .with("news-api-v2.vercel.app/api/news?limit=500&offset=2", json!({
            "success": true, "total": 3, "data": [
                {"title": "Third", "link": "https://www.bbc.com/bengali/articles/three", "imageUrl": "https://example.com/image.jpg"}
            ]
        }));
    let entries = rss::fetch_api_entries("https://news-api-v2.vercel.app/", usize::MAX).await?;
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].summary, "Summary");
    assert_eq!(entries[2].image_url.as_deref(), Some("https://example.com/image.jpg"));
    http.assert_sent_count(2);
    Ok(())
}

#[laravel::test]
async fn bbc_grouped_sections_are_flattened(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "news-api-v2.vercel.app/*",
        json!({
            "success": true, "data": [{"title": "Section", "articles": [
                {"title": "Story", "link": "https://www.bbc.com/bengali/articles/one"}
            ]}]
        }),
    );
    let entries = rss::fetch_api_entries("https://news-api-v2.vercel.app/api/news/sections", 10).await?;
    assert_eq!(entries.len(), 1);
    Ok(())
}

#[laravel::test]
async fn editors_can_import_selected_and_all_discovered_leads(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let category = Category::factory().create().await?;
    let source = create!(NewsSource {
        name: "Test feed",
        feed_url: "https://scrap.example.test/feed",
        source_type: SourceType::Api,
        default_category_id: Some(category.id),
        is_active: true,
    })
    .await?;
    let _http = client::fake().with(
        "scrap.example.test/*",
        r#"{"items":[
        {"title":"First story","link":"https://scrap.example.test/1"},
        {"title":"Second story","link":"https://scrap.example.test/2"},
        {"title":"Third story","link":"https://scrap.example.test/3"}]}"#,
    );
    app.get(format!("/cp/news-scrap?source_id={}", source.id))
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cp/NewsScrap")
        .has("entries");
    app.post("/cp/news-scrap")
        .acting_as(&editor)
        .json(json!({
            "source_id": source.id, "mode": "single", "links": ["https://scrap.example.test/1"]
        }))
        .await
        .assert_redirect();
    assert_eq!(
        Article::query()
            .filter(Article::source_id.eq(source.id))
            .count()
            .await?,
        1
    );
    app.post("/cp/news-scrap")
        .acting_as(&editor)
        .json(json!({
            "source_id": source.id, "mode": "bulk", "links": ["https://scrap.example.test/2"]
        }))
        .await
        .assert_redirect();
    app.post("/cp/news-scrap")
        .acting_as(&editor)
        .json(json!({
            "source_id": source.id, "mode": "all"
        }))
        .await
        .assert_redirect();
    ScrapAllArticles {
        source_id: source.id,
        provider_id: None,
    }
    .handle()
    .await?;
    let articles = Article::query().filter(Article::source_id.eq(source.id)).get().await?;
    assert_eq!(articles.len(), 3);
    assert!(
        articles
            .iter()
            .all(|article| article.status == ArticleStatus::PendingReview
                && !article.publish_web
                && !article.publish_telegram)
    );
    Ok(())
}

#[laravel::test]
async fn provider_keys_are_encrypted_and_hidden_from_pages(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let editor = User::factory().create().await?;
    app.get("/cp/llm-providers").acting_as(&editor).await.assert_forbidden();
    app.post("/cp/llm-providers")
        .acting_as(&admin)
        .json(json!({
            "name": "Local gateway", "base_url": "https://llm.example.test/v1",
            "api_key": "secret-test-key", "model": "test-model", "reasoning_enabled": true,
            "reasoning_effort": "low", "json_mode": true, "max_tokens": 512, "is_active": true
        }))
        .await
        .assert_redirect();
    let provider = LlmProvider::query().first().await?.expect("provider saved");
    assert_ne!(provider.api_key, "secret-test-key");
    assert_eq!(laravel::crypt::decrypt_string(&provider.api_key)?, "secret-test-key");
    let serialized = serde_json::to_string(&provider)?;
    assert!(!serialized.contains("api_key"));
    assert!(!serialized.contains(&provider.api_key));
    app.get("/cp/llm-providers")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cp/LlmProviders");
    let http = client::fake().with(
        "llm.example.test/*",
        json!({
            "choices": [{"message": {"content": "Connection OK"}}]
        }),
    );
    app.post(format!("/cp/llm-providers/{}/test", provider.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    http.assert_sent(|request| {
        request.url() == "https://llm.example.test/v1/chat/completions"
            && request.has_header("authorization", "Bearer secret-test-key")
            && request.data()["reasoning_effort"] == "low"
            && request.data()["max_completion_tokens"] == 512
            && request.data()["response_format"]["type"] == "json_object"
    });
    Ok(())
}

#[laravel::test]
async fn bbc_import_editor_and_rewrite_share_full_copy(app: Application) -> laravel::Result<()> {
    let editor = User::factory().admin().create().await?;
    let category = Category::factory().create().await?;
    for feed in [
        "https://news-api-v2.vercel.app/",
        "https://news-api-v2.vercel.app/api/news",
    ] {
        create!(NewsSource {
            name: "BBC Bangla",
            feed_url: feed,
            source_type: SourceType::Api,
            default_category_id: Some(category.id),
            is_active: true
        })
        .await?;
    }
    let source = NewsSource::query().first().await?.unwrap();
    let provider = create!(LlmProvider {
        name: "Router",
        base_url: "https://openrouter.ai/api/v1",
        api_key: laravel::crypt::encrypt_string("fake")?,
        model: "fake",
        reasoning_enabled: false,
        max_tokens: 4096,
        is_active: true
    })
    .await?;
    let link = "https://www.bbc.com/bengali/articles/abc123";
    let http=client::fake()
        .with("news-api-v2.vercel.app/api/news*",json!({"success":true,"total":1,"data":[{"title":"Lead","link":link}]}))
        .with("news-api-v2.vercel.app/api/article/abc123",json!({"data":{"text":"Opening paragraph.\n\nFinal paragraph."}}))
        .with("openrouter.ai/*",json!({"choices":[{"message":{"content":"~~~json\n{\"title\":\"Report\",\"summary\":\"Summary\",\"body\":\"## Details\\n\\nBody\",\"tags\":[\"News\",\"Dhaka\"],\"meta_title\":\"Search title\",\"meta_description\":\"Search description\",\"social_caption\":\"Share\"}\n~~~"}}]}));
    app.get("/cp/news-scrap")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("sources", 1);
    app.post("/cp/news-scrap")
        .acting_as(&editor)
        .json(json!({"source_id":source.id,"mode":"single","links":[link]}))
        .await
        .assert_redirect();
    let article = Article::query()
        .filter(Article::source_url.eq(link))
        .first()
        .await?
        .unwrap();
    app.get(format!("/cp/articles/{}/edit", article.id))
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_see("Opening paragraph.")
        .assert_see("Final paragraph.");
    app.post(format!("/cp/articles/{}/draft",article.id)).acting_as(&editor).json(json!({"provider_id":provider.id,"notes":"Unsaved reporting from editor."})).await.assert_ok().assert_json(json!({"draft":{"title":"Report","summary":"Summary","body":"<h2>Details</h2><p>Body</p>","tags":"News, Dhaka","meta_title":"Search title","meta_description":"Search description","social_caption":"Share"}}));
    http.assert_sent(|r| {
        r.data()["max_tokens"] == 4096
            && r.data()["reasoning"]["enabled"] == false
            && r.data()["messages"][1]["content"]
                .as_str()
                .unwrap_or_default()
                .contains("Unsaved reporting from editor.")
    });
    assert!(Article::find_or_fail(article.id).await?.body.is_empty());
    Ok(())
}

#[laravel::test]
async fn partial_provider_output_is_not_applied(_app: Application) -> laravel::Result<()> {
    let provider = create!(LlmProvider {
        name: "Router",
        base_url: "https://openrouter.ai/api/v1",
        api_key: laravel::crypt::encrypt_string("fake")?,
        model: "fake",
        max_tokens: 512,
        is_active: true
    })
    .await?;
    let http = client::fake().with(
        "openrouter.ai/*",
        json!({"choices":[{"finish_reason":"length","message":{"content":"partial"}}]}),
    );
    let result = app::services::llm::complete(&provider, json!([])).await;
    assert!(result.unwrap_err().contains("512"));
    http.assert_sent_count(1);
    Ok(())
}
#[laravel::test]
async fn openrouter_only_retries_rejected_options(_app: Application) -> laravel::Result<()> {
    let provider = create!(LlmProvider {
        name: "Router",
        base_url: "https://openrouter.ai",
        api_key: laravel::crypt::encrypt_string("secret-key")?,
        model: " vendor/model ",
        reasoning_enabled: false,
        json_mode: true,
        max_tokens: 4096,
        is_active: true
    })
    .await?;
    let http=client::fake().with("openrouter.ai/api/v1/chat/completions",client::sequence()
        .push(client::response().status(400).json(json!({"error":{"message":"Provider returned error","metadata":{"raw":r#"{"error":{"message":"Reasoning cannot be disabled"}}"#}}})))
        .push(json!({"choices":[{"message":{"content":"done"}}]}))
        .push(client::response().status(422).json(json!({"error":{"message":"response_format not supported"}})))
        .push(json!({"choices":[{"message":{"content":"ok"}}]}))
        .push(client::response().status(400).json(json!({"error":{"message":"Invalid model for secret-key"}})))
        .push(json!({"error":{"message":"Rate limited","code":429}})));
    for expected in ["done", "ok"] {
        assert_eq!(
            app::services::llm::complete(&provider, json!([])).await.unwrap(),
            expected
        );
    }
    http.assert_sent(|r| {
        r.data()["reasoning"].is_null() && r.data()["model"] == "vendor/model" && r.data()["max_tokens"] == 4096
    });
    http.assert_sent(|r| r.data()["response_format"].is_null() && r.data()["reasoning"]["enabled"] == false);
    for expected in [
        "OpenRouter (400): Invalid model for [redacted]",
        "OpenRouter (429): Rate limited",
    ] {
        assert_eq!(
            app::services::llm::complete(&provider, json!([])).await.unwrap_err(),
            expected
        );
    }
    http.assert_sent_count(6);
    Ok(())
}
#[laravel::test]
async fn rss_and_atom_resolve_article_and_cover_links(_app: Application) -> laravel::Result<()> {
    let _http=client::fake().with("news.test/atom",r#"<feed xmlns="http://www.w3.org/2005/Atom" xml:base="/news/"><entry>
    <title>Earth &amp; Sky</title><link rel='self' href='wrong'/><link rel='alternate' href='story?a=1&amp;b=2'/>
    <content type="html">&lt;p&gt;Full copy&lt;/p&gt;&lt;img src='/photo.jpg'/&gt;</content></entry></feed>"#)
    .with("news.test/rss",r#"<rss xmlns:media="http://search.yahoo.com/mrss/" xmlns:content="http://purl.org/rss/1.0/modules/content/"><channel><item>
    <title>Story</title><link>/report</link><media:content type="video/mp4" url="movie.mp4"/><media:thumbnail url="//cdn.test/photo.jpg"/>
    <content:encoded><![CDATA[<p>Report</p>]]></content:encoded></item></channel></rss>"#);
    let atom = rss::fetch_rss_entries("https://news.test/atom", 5).await?;
    assert_eq!(atom[0].link, "https://news.test/news/story?a=1&b=2");
    assert_eq!(atom[0].image_url.as_deref(), Some("https://news.test/photo.jpg"));
    assert!(atom[0].full_text.as_ref().unwrap().contains("Full copy"));
    let items = rss::fetch_rss_entries("https://news.test/rss", 5).await?;
    assert_eq!(items[0].link, "https://news.test/report");
    assert_eq!(items[0].image_url.as_deref(), Some("https://cdn.test/photo.jpg"));
    assert_eq!(items[0].full_text.as_deref(), Some("<p>Report</p>"));
    let category = Category::factory().create().await?;
    let mut source = create!(NewsSource {
        name: "Syndication",
        feed_url: "https://news.test/rss",
        source_type: SourceType::Rss,
        default_category_id: Some(category.id),
        is_active: true
    })
    .await?;
    app::services::news_scrap::import(&mut source, items, None).await?;
    let article = Article::query()
        .filter(Article::source_id.eq(source.id))
        .first()
        .await?
        .unwrap();
    assert_eq!(article.cover_image_url.as_deref(), Some("https://cdn.test/photo.jpg"));
    assert_eq!(
        app::services::article_drafting::source_facts(&article).await.unwrap(),
        "Report"
    );
    Ok(())
}

#[laravel::test]
#[ignore = "Uses the live BBC feed and image CDN"]
async fn live_rss_image_to_media(app: Application) -> laravel::Result<()> {
    let _disk = laravel::storage::fake("public")?;
    let user = User::factory().admin().create().await?;
    let category = Category::factory().create().await?;
    let items = rss::fetch_rss_entries("https://feeds.bbci.co.uk/news/world/rss.xml", 10).await?;
    let item = items.into_iter().find(|i| i.image_url.is_some()).unwrap();
    let article = create!(Article {
        category_id: category.id,
        title: item.title,
        slug: "news-image",
        summary: "Story",
        body: "Copy",
        cover_image_url: item.image_url,
        source_url: Some(item.link),
        status: ArticleStatus::PendingReview
    })
    .await?;
    app.post(format!("/cp/articles/{}/source-image", article.id))
        .acting_as(&user)
        .await
        .assert_ok();
    let asset = app::models::MediaAsset::query().first().await?.expect("saved image");
    assert!(asset.size_bytes > 0 && asset.url.contains("covers/"));
    Ok(())
}
