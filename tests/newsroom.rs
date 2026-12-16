use app::models::{Article, ArticleStatus, Category, MediaAsset, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_order_front_page_and_only_live_stories_appear(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let editor = User::factory().create().await?;
    let stories = Article::query()
        .filter(Article::status.eq(ArticleStatus::Published))
        .order_by(Article::id.desc())
        .get()
        .await?;
    let first = stories[0].id;
    let second = stories[1].id;
    let pending = Article::query()
        .filter(Article::status.eq(ArticleStatus::PendingReview))
        .first()
        .await?
        .unwrap();
    app.get("/cp/front-page").await.assert_redirect_to("/cp/login");
    app.get("/cp/front-page")
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cp/FrontPage");
    for ids in [
        vec![pending.id],
        vec![first, first],
        vec![first, second, stories[2].id, stories[3].id],
    ] {
        app.put("/cp/front-page")
            .acting_as(&editor)
            .json(json!({"ids":ids}))
            .await
            .assert_invalid(&["ids"]);
    }
    app.put("/cp/front-page")
        .acting_as(&editor)
        .json(json!({"ids":[first,second]}))
        .await
        .assert_redirect();
    app.get("/")
        .await
        .assert_inertia()
        .equals("leadArticle.id", first)
        .equals("heroSlides.1.id", second)
        .has_count("heroSlides", 3);
    app.post("/cp/articles/bulk")
        .acting_as(&editor)
        .from("/cp/articles")
        .json(json!({"ids":[first],"action":"archive"}))
        .await
        .assert_redirect();
    app.get("/").await.assert_inertia().equals("leadArticle.id", second);
    app.put("/cp/front-page")
        .acting_as(&editor)
        .json(json!({"ids":[]}))
        .await
        .assert_redirect();
    app.get("/cp/front-page")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("selected", 0);
    Ok(())
}

#[laravel::test]
async fn reporter_can_submit_own_drafts_but_cannot_publish(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let reporter = create!(User {
        name: "Reporter",
        email: "reporter@example.test",
        password: "password",
        role: "reporter"
    })
    .await?;
    let category = create!(Category {
        name_bn: "জাতীয়",
        slug: "national"
    })
    .await?;
    let mut data = json!({"title":"First report","summary":"Report summary","category_id":category.id,"body":"Report body","status":"pending_review","author_id":editor.id,"is_breaking":true});
    app.post("/cp/articles")
        .acting_as(&reporter)
        .json(data.clone())
        .await
        .assert_redirect();
    let mut story = Article::query().first().await?.unwrap();
    assert_eq!(story.author_id, Some(reporter.id));
    assert!(!story.is_breaking);
    assert_eq!(story.status, ArticleStatus::PendingReview);
    let path = format!("/cp/articles/{}", story.id);
    app.get(format!("{path}/edit")).acting_as(&reporter).await.assert_ok();
    data["status"] = json!("published");
    app.put(&path)
        .acting_as(&reporter)
        .json(data.clone())
        .await
        .assert_forbidden();
    app.post("/cp/articles")
        .acting_as(&reporter)
        .json(data)
        .await
        .assert_forbidden();
    app.post(format!("{path}/publish"))
        .acting_as(&reporter)
        .await
        .assert_forbidden();
    app.post("/cp/articles/bulk")
        .acting_as(&reporter)
        .json(json!({"ids":[story.id],"action":"publish"}))
        .await
        .assert_forbidden();
    app.get("/cp/front-page").acting_as(&reporter).await.assert_forbidden();
    app.put("/cp/front-page")
        .acting_as(&reporter)
        .json(json!({"ids":[]}))
        .await
        .assert_forbidden();
    app.get("/cp")
        .acting_as(&reporter)
        .await
        .assert_inertia()
        .has_count("recentArticles", 1)
        .missing("reviewQueue");
    update!(story {
        author_id: Some(editor.id)
    })
    .await?;
    app.get(format!("{path}/edit"))
        .acting_as(&reporter)
        .await
        .assert_forbidden();
    app.get("/cp/articles")
        .acting_as(&reporter)
        .await
        .assert_inertia()
        .has_count("articles.data", 0);
    app.get(format!("/news/{}", story.id))
        .acting_as(&reporter)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn scheduling_requires_a_future_time_and_uses_dhaka(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let category = create!(Category {
        name_bn: "জাতীয়",
        slug: "national"
    })
    .await?;
    let mut data = json!({"title":"Later","category_id":category.id,"summary":"Scheduled news","body":"Scheduled article","status":"scheduled","publish_web":true});
    for value in ["", "bad", "2000-01-01T12:30"] {
        data["scheduled_at"] = json!(value);
        app.post("/cp/articles")
            .acting_as(&editor)
            .json(data.clone())
            .await
            .assert_invalid(&["scheduled_at"]);
    }
    data["scheduled_at"] = json!("2099-06-02T13:00");
    app.post("/cp/articles")
        .acting_as(&editor)
        .json(data)
        .await
        .assert_redirect();
    let story = Article::query().first().await?.unwrap();
    assert_eq!(story.scheduled_at.unwrap().to_string(), "2099-06-02T07:00:00Z");
    app.get("/cp")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("scheduled.0.id", story.id);
    app.get(format!("/news/{}", story.id)).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn media_captions_can_be_saved_and_searched(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let image = create!(MediaAsset {
        filename: "photo.jpg",
        url: "/photo.jpg",
        uploaded_by: Some(editor.id)
    })
    .await?;
    let path = format!("/cp/media/{}", image.id);
    app.put(&path)
        .form([("caption", "Harbour")])
        .await
        .assert_redirect_to("/cp/login");
    app.put(&path)
        .acting_as(&editor)
        .from("/cp/media")
        .form([("caption", "Harbour")])
        .await
        .assert_redirect();
    app.get("/cp/media?q=Harbour")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("assets.data.0.caption", "Harbour");
    app.get("/cp/media?q=Other")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("assets.data", 0);
    Ok(())
}

#[laravel::test]
async fn newsroom_and_public_filters_find_the_expected_story(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let category = create!(Category {
        name_bn: "জাতীয়",
        slug: "national"
    })
    .await?;
    let story = create!(Article {
        title: "Update",
        slug: "update",
        author_id: Some(editor.id),
        category_id: category.id,
        summary: "Summary",
        body: "Body",
        tags: Some("port"),
        status: ArticleStatus::Published,
        publish_web: true,
        published_at: laravel::now()
    })
    .await?;
    app.post("/cp/articles/bulk")
        .acting_as(&editor)
        .from("/cp/articles")
        .json(json!({"ids":[story.id],"action":"breaking"}))
        .await
        .assert_redirect();
    app.get(format!("/cp/articles?author_id={}&placement=breaking", editor.id))
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("articles.data.0.id", story.id);
    app.get(format!("/search?category_id={}&q=port&sort=popular", category.id))
        .await
        .assert_inertia()
        .equals("articles.data.0.id", story.id);
    let story = Article::find_or_fail(story.id).await?;
    app.get(format!("/news/{}", story.id)).await.assert_ok();
    let read = Article::find_or_fail(story.id).await?;
    assert_eq!(story.updated_at, read.updated_at);
    assert_eq!(read.views_count, 1);
    Ok(())
}

#[laravel::test]
async fn team_and_source_edits_update_the_selected_record(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let writer = User::factory().create().await?;
    let source = app::models::NewsSource::factory().create().await?;
    app.put(format!("/cp/users/{}", writer.id))
        .acting_as(&admin)
        .json(json!({"name":"Staff writer","role":"reporter"}))
        .await
        .assert_redirect();
    let writer = User::find_or_fail(writer.id).await?;
    assert_eq!(writer.role, "reporter");
    app.get("/cp/sources").acting_as(&writer).await.assert_forbidden();
    app.put(format!("/cp/sources/{}",source.id)).acting_as(&admin)
        .json(json!({"name":"City","feed_url":source.feed_url,"source_type":"rss","automation_mode":"review_required","is_active":false})).await.assert_redirect();
    assert!(!app::models::NewsSource::find_or_fail(source.id).await?.is_active);
    Ok(())
}
