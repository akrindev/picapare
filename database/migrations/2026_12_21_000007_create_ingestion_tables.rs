use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_external_refs", |table| {
            table.id();
            table
                .foreign_id("product_id")
                .constrained()
                .cascade_on_delete();
            table.string("source_name");
            table.string("external_id");
            table.string("source_hash");
            table.timestamp("last_synced_at");
            table.timestamps();

            table.unique(["source_name", "external_id"]);
        })
        .await?;

    tx.schema()
        .create("sync_runs", |table| {
            table.id();
            table.string("connector");
            table.string("status").default("running");
            table.timestamp("started_at");
            table.timestamp("finished_at").nullable();
            table.integer("items_processed").default(0);
            table.integer("items_created").default(0);
            table.integer("items_updated").default(0);
            table.integer("items_skipped").default(0);
            table.text("error_summary").nullable();
            table.timestamps();
        })
        .await
}
