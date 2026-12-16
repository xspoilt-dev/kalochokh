use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("articles", |table| {
            table.text("tags").nullable();
            table.string("meta_title").nullable();
            table.text("meta_description").nullable();
        })
        .await
}
