use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("articles", |table| {
        table.string("draft_generation_status").nullable();
        table.text("draft_generation_error").nullable();
    }).await
}
