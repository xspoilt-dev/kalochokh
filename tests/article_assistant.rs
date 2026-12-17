use app::models::{LlmProvider, User};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn assistant_edits_unsaved_copy_without_exposing_keys(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let staff = create!(User {
        name: "Reporter",
        email: "reporter@example.test",
        password: "password",
        role: "reporter"
    })
    .await?;
    let provider = create!(LlmProvider {
        name: "Assistant",
        base_url: "https://llm.example.test/v1",
        api_key: laravel::crypt::encrypt_string("test-key")?,
        model: "test-model",
        is_active: true,
    })
    .await?;
    let http = client::fake().with(
        "llm.example.test/*",
        json!({"choices":[{"message":{"content":r#"{"reply":"Shortened.","replacement":"New headline"}"#}}]}),
    );
    let payload = json!({"provider_id":provider.id,"field":"title","text":"Unsaved headline","instruction":"Shorten"});
    app.get("/cp/articles/create")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("providers", 1)
        .missing("providers.0.api_key");
    app.post("/cp/article-assistant")
        .acting_as(&staff)
        .json(payload.clone())
        .await
        .assert_forbidden();
    app.post("/cp/article-assistant")
        .acting_as(&admin)
        .json(json!({"provider_id":provider.id,"field":"status","instruction":"publish"}))
        .await
        .assert_json(json!({"error":"Choose an editable article field."}));
    app.post("/cp/article-assistant")
        .acting_as(&admin)
        .json(payload)
        .await
        .assert_ok()
        .assert_json(json!({"replacement":"New headline","reply":"Shortened."}));
    http.assert_sent_count(1);
    http.assert_sent(|r| {
        r.data()["messages"][0]["content"]
            .as_str()
            .unwrap_or_default()
            .contains("Kalochokh")
            && r.data()["messages"][1]["content"]
                .as_str()
                .unwrap_or_default()
                .contains("Unsaved headline")
    });
    Ok(())
}
