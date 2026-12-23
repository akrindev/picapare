use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blog_categories", |table| {
            table.id();
            table.string("slug").unique();
            table.json("name");
            table.json("description").default("{}");
            table.integer("sort_order").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("blog_tags", |table| {
            table.id();
            table.string("slug").unique();
            table.json("name");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("blog_posts", |table| {
            table.id();
            table
                .foreign_id("blog_category_id")
                .references("blog_categories");
            table.foreign_id("author_id").references("users");
            table.string("slug").unique();
            table.json("title");
            table.json("excerpt").default("{}");
            table.json("body_markdown");
            table.text("cover_image_url").nullable();
            table.string("status").default("draft");
            table.timestamp("published_at").nullable();
            table.integer("reading_time_min").default(1);
            table
                .foreign_id("related_category_id")
                .nullable()
                .references("categories")
                .null_on_delete();
            table.json("related_product_ids").default("[]");
            table.string("related_comparison_slug").nullable();
            table.timestamps();

            table.index(["status", "published_at"]);
        })
        .await?;

    tx.schema()
        .create("blog_post_tag", |table| {
            table
                .foreign_id("blog_post_id")
                .references("blog_posts")
                .cascade_on_delete();
            table
                .foreign_id("blog_tag_id")
                .references("blog_tags")
                .cascade_on_delete();
            table.primary(["blog_post_id", "blog_tag_id"]);
        })
        .await
}
