use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("articles", |table| {
        table.text("source_text").nullable();
    }).await
}
