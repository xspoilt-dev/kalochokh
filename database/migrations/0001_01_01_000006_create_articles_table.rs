use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("articles", |table| {
            table.id();
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table
                .foreign_id("author_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table
                .foreign_id("source_id")
                .nullable()
                .references("news_sources")
                .null_on_delete();
            table.string("title");
            table.string("subtitle").nullable();
            table.string("slug").unique();
            table.text("summary");
            table.text("tldr_points").nullable();
            table.long_text("body");
            table.string("cover_image_url").nullable();
            table.string("cover_caption").nullable();
            table.string("source_name").nullable();
            table.string("source_url").nullable().index();
            table.string("status").default("draft").index();
            table.boolean("is_breaking").default(false).index();
            table.boolean("is_featured").default(false).index();
            table.boolean("is_ai_assisted").default(false);
            table.boolean("publish_web").default(true);
            table.boolean("publish_telegram").default(true);
            table.boolean("publish_facebook").default(false);
            table.boolean("publish_instagram").default(false);
            table.boolean("publish_x").default(false);
            table.text("social_caption").nullable();
            table.big_integer("views_count").default(0);
            table.timestamp("scheduled_at").nullable();
            table.timestamp("published_at").nullable().index();
            table.timestamps();

            table.index(["status", "published_at"]);
            table.index(["category_id", "status", "published_at"]);
        })
        .await
}
