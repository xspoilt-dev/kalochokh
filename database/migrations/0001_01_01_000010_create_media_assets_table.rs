use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("media_assets", |table| {
            table.id();
            table
                .foreign_id("uploaded_by")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("filename");
            table.string("url");
            table.string("caption").nullable();
            table.string("mime_type").default("image/jpeg");
            table.big_integer("size_bytes").default(0);
            table.timestamps();
        })
        .await
}
