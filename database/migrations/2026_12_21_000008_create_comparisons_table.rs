use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("comparisons", |table| {
            table.id();
            table.foreign_id("category_id").constrained();
            table.string("short_slug").unique();
            table.string("items_hash").unique();
            table.json("items");
            table.json("title").nullable();
            table.boolean("is_featured").default(false);
            table.big_integer("views_count").default(0);
            table.timestamps();
        })
        .await
}
