use app::models::{MediaAsset, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn photo_cards_load_library_and_selected_image_for_staff(app: Application) -> laravel::Result<()> {
    let staff = User::factory().create().await?;
    let asset = create!(MediaAsset {
        uploaded_by: Some(staff.id),
        filename: "news.png",
        url: "/storage/news.png",
        caption: Some("News photo".to_string()),
        mime_type: "image/png",
        size_bytes: 1024
    })
    .await?;

    app.get("/cp/photo-cards").await.assert_redirect();
    let reader = create!(User {
        name: "Reader",
        email: "reader@example.test",
        password: "password",
        role: "reader"
    })
    .await?;
    app.get("/cp/photo-cards").acting_as(&reader).await.assert_forbidden();
    app.get(format!("/cp/photo-cards?media_id={}", asset.id))
        .acting_as(&staff)
        .await
        .assert_inertia()
        .component("Cp/PhotoCards")
        .equals("selected.id", asset.id)
        .has_count("assets", 1);
    Ok(())
}
