use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_images", |table| {
            table.id();
            table
                .foreign_id("product_id")
                .constrained()
                .cascade_on_delete();
            table
                .foreign_id("variant_id")
                .nullable()
                .references("product_variants")
                .null_on_delete();
            table.string("storage_disk").default("s3");
            table.text("path_or_url");
            table.text("source_url").nullable();
            table.string("content_hash");
            table.json("alt_text").default("{}");
            table.boolean("is_primary").default(false);
            table.integer("sort_order").default(0);
            table.timestamps();

            table.unique(["product_id", "content_hash"]);
        })
        .await?;

    tx.query(
        "CREATE UNIQUE INDEX product_images_primary_unique \
         ON product_images (product_id) WHERE is_primary = 1 AND variant_id IS NULL",
    )
    .statement()
    .await?;

    tx.schema()
        .create("product_reviews", |table| {
            table.id();
            table
                .foreign_id("product_id")
                .constrained()
                .cascade_on_delete();
            table.string("platform");
            table.text("url");
            table.text("canonical_url");
            table.string("embed_id").nullable();
            table.string("title");
            table.string("creator_name").nullable();
            table.text("thumbnail_url").nullable();
            table.string("locale").nullable();
            table.json("verdict_summary").default("{}");
            table.integer("sort_order").default(0);
            table.timestamps();

            table.unique(["product_id", "canonical_url"]);
        })
        .await?;

    tx.schema()
        .create("product_benchmarks", |table| {
            table.id();
            table
                .foreign_id("product_id")
                .constrained()
                .cascade_on_delete();
            table
                .foreign_id("variant_id")
                .nullable()
                .references("product_variants")
                .cascade_on_delete();
            table.string("suite");
            table.string("metric");
            table.double("score");
            table.string("unit").nullable();
            table.string("source");
            table.timestamp("tested_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.query(
        "CREATE UNIQUE INDEX product_benchmarks_unique \
         ON product_benchmarks (product_id, COALESCE(variant_id, 0), suite, metric, source)",
    )
    .statement()
    .await?;

    Ok(())
}
