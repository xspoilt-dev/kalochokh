use laravel::testing::prelude::*;

#[laravel::test]
async fn the_portal_home_page_renders(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Public/Home")
        .has("leadArticle")
        .has("heroSlides")
        .has("categorySections");

    Ok(())
}
