use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("llm_providers", |table| {
        table.id();
        table.string("name");
        table.string("base_url");
        table.text("api_key");
        table.string("model");
        table.boolean("reasoning_enabled").default(false);
        table.string("reasoning_effort").default("medium");
        table.boolean("json_mode").default(false);
        table.integer("max_tokens").default(1024);
        table.boolean("is_active").default(true);
        table.timestamps();
    }).await
}
