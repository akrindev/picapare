use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("exchange_rates", |table| {
            table.id();
            table.string("base_currency").length(3).default("USD");
            table.string("target_currency").length(3);
            table.decimal("rate", 18, 8);
            table.string("source");
            table.timestamp("fetched_at");
            table.timestamps();

            table.unique(["base_currency", "target_currency"]);
        })
        .await
}
