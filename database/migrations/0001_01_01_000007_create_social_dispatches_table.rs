use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("social_dispatches", |table| {
            table.id();
            table.foreign_id("article_id").constrained().cascade_on_delete();
            table.string("platform");
            table.string("status").default("queued");
            table.string("external_post_id").nullable();
            table.string("permalink").nullable();
            table.text("payload_preview").nullable();
            table.text("error_message").nullable();
            table.timestamp("dispatched_at").nullable();
            table.timestamps();

            table.index(["article_id", "platform"]);
        })
        .await
}
