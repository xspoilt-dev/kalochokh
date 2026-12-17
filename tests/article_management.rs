use app::models::{Article, ArticleStatus, Category, NewsSource, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn filtered_selection_matches_the_article_list_and_bulk_delete_requires_confirmation(
    app: Application,
) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let reporter = create!(User {
        name: "Reporter",
        email: "reporter@example.test",
        password: "password",
        role: "reporter"
    })
    .await?;
    let category = Category::factory().create().await?;
    let source = NewsSource::factory().create().await?;
    let first = create!(Article {
        category_id: category.id,
        source_id: Some(source.id),
        author_id: Some(reporter.id),
        title: "First",
        slug: "first",
        summary: "First summary",
        body: "First body",
        status: ArticleStatus::PendingReview,
        is_ai_assisted: true,
    })
    .await?;
    let second = create!(Article {
        category_id: category.id,
        title: "Second",
        slug: "second",
        summary: "Second summary",
        body: "Second body",
        status: ArticleStatus::Draft,
    })
    .await?;
    let query = format!(
        "/cp/article-selections?source_id={}&generation=ai&status=pending_review",
        source.id
    );
    app.get(query)
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_json(json!({"ids": [first.id]}));
    app.get("/cp/article-selections")
        .acting_as(&reporter)
        .await
        .assert_forbidden();
    app.post("/cp/articles/bulk")
        .acting_as(&editor)
        .json(json!({"ids": [first.id], "action": "delete"}))
        .await
        .assert_invalid(&["delete_confirmation"]);
    assert!(Article::find(first.id).await?.is_some());
    app.post("/cp/articles/bulk")
        .acting_as(&editor)
        .json(json!({
            "ids": [first.id], "action": "delete", "delete_confirmation": "DELETE"
        }))
        .await
        .assert_redirect();
    assert!(Article::find(first.id).await?.is_none());
    assert!(Article::find(second.id).await?.is_some());
    Ok(())
}
