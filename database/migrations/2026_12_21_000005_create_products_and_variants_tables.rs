use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.foreign_id("category_id").constrained();
            table.foreign_id("brand_id").constrained();
            table.string("slug").unique();
            table.string("canonical_key").unique();
            table.string("gtin").nullable().unique();
            table.string("model_code");
            table.string("name");
            table.json("summary").default("{}");
            table.date("release_date").nullable();
            table.string("status").default("draft");
            table.json("base_specs").default("{}");
            table.json("spec_provenance").default("{}");
            table.json("locked_fields").default("[]");
            table.json("computed_scores").default("{}");
            table.double("data_completeness").default(0.0);
            table.timestamps();

            table.index(["category_id", "status"]);
            table.index("brand_id");
            table.index("data_completeness");
        })
        .await?;

    tx.schema()
        .create("product_variants", |table| {
            table.id();
            table
                .foreign_id("product_id")
                .constrained()
                .cascade_on_delete();
            table.string("slug");
            table.string("label");
            table.string("sku").nullable();
            table.string("gtin").nullable().unique();
            table.boolean("is_default").default(false);
            table.big_integer("base_price_usd_cents").default(0);
            table.json("spec_overrides").default("{}");
            table.json("computed_scores").default("{}");
            table.integer("sort_order").default(0);
            table.timestamps();

            table.unique(["product_id", "slug"]);
        })
        .await?;

    tx.query(
        "CREATE UNIQUE INDEX product_variants_default_unique \
         ON product_variants (product_id) WHERE is_default = 1",
    )
    .statement()
    .await?;

    tx.schema()
        .create("variant_regional_prices", |table| {
            table.id();
            table
                .foreign_id("variant_id")
                .references("product_variants")
                .cascade_on_delete();
            table.string("currency").length(3);
            table.big_integer("amount_minor");
            table.string("source").default("manual");
            table.timestamp("updated_at").use_current();

            table.unique(["variant_id", "currency"]);
        })
        .await
}
