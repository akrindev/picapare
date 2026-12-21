use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("spec_groups", |table| {
            table.id();
            table
                .foreign_id("category_id")
                .constrained()
                .cascade_on_delete();
            table.string("slug");
            table.json("name");
            table.double("score_weight").default(1.0);
            table.integer("sort_order").default(0);
            table.timestamps();

            table.unique(["category_id", "slug"]);
        })
        .await?;

    tx.schema()
        .create("spec_definitions", |table| {
            table.id();
            table
                .foreign_id("category_id")
                .constrained()
                .cascade_on_delete();
            table
                .foreign_id("spec_group_id")
                .constrained()
                .cascade_on_delete();
            table.string("key");
            table.json("label");
            table.json("tooltip").default("{}");
            table.string("data_type");
            table.string("unit").nullable();
            table.string("polarity");
            table.json("enum_rank_map").default("{}");
            table.double("scoring_weight").default(0.0);
            table.json("norm_config").default("{}");
            table.boolean("is_key_spec").default(false);
            table.boolean("is_chartable").default(false);
            table.boolean("is_filterable").default(false);
            table.integer("sort_order").default(0);
            table.timestamps();

            table.unique(["category_id", "key"]);
        })
        .await
}
