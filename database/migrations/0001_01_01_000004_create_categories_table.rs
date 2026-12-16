use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name_bn");
            table.string("slug").unique();
            table.string("description").nullable();
            table.string("color").default("#E10600");
            table.integer("sort_order").default(0);
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
