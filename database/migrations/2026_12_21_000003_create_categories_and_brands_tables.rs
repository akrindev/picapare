use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table
                .foreign_id("parent_id")
                .nullable()
                .references("categories")
                .null_on_delete();
            table.string("slug").unique();
            table.json("name");
            table.json("tagline").default("{}");
            table.json("landing_config").default("{}");
            table.boolean("is_comparable").default(true);
            table.json("scoring_presets").default("[]");
            table.integer("sort_order").default(0);
            table.timestamps();

            table.index("parent_id");
        })
        .await?;

    tx.schema()
        .create("brands", |table| {
            table.id();
            table.string("slug").unique();
            table.string("name");
            table.text("logo_url").nullable();
            table.text("website_url").nullable();
            table.string("country_code").length(2).nullable();
            table.timestamps();
        })
        .await
}
