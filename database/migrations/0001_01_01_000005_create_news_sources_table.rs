use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("news_sources", |table| {
            table.id();
            table.string("name");
            table.string("feed_url");
            table.string("source_type").default("rss");
            table
                .foreign_id("default_category_id")
                .nullable()
                .references("categories")
                .null_on_delete();
            table.string("automation_mode").default("review_required");
            table.boolean("is_active").default(true);
            table.timestamp("last_fetched_at").nullable();
            table.text("last_error").nullable();
            table.timestamps();
        })
        .await
}
