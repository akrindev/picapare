use laravel::db;
use laravel::testing::prelude::*;

async fn table_index_sqls(table: &str) -> laravel::Result<Vec<String>> {
    let rows =
        db::query!("SELECT sql FROM sqlite_master WHERE type = 'index' AND tbl_name = {table} AND sql IS NOT NULL")
            .select()
            .await?;

    let mut sqls = Vec::with_capacity(rows.len());
    for row in rows {
        let sql: String = row.try_get("sql")?;
        sqls.push(sql.replace(['"', '`'], "").to_lowercase());
    }

    Ok(sqls)
}

async fn seed_product_graph() -> laravel::Result<(i64, i64, i64)> {
    let name_json = r#"{"en":"Smartphones"}"#;
    let empty_obj = "{}";
    let empty_arr = "[]";

    let category_id: i64 = db::query!(
        "INSERT INTO categories (slug, name, tagline, landing_config, is_comparable, scoring_presets, sort_order)
         VALUES ('smartphones', {name_json}, {empty_obj}, {empty_obj}, 1, {empty_arr}, 1)
         RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("category id");

    let brand_id: i64 = db::query!("INSERT INTO brands (slug, name) VALUES ('acme', 'Acme') RETURNING id")
        .insert_returning_id()
        .await?
        .expect("brand id");

    let product_id: i64 = db::query!(
        "INSERT INTO products (category_id, brand_id, slug, canonical_key, model_code, name, status)
         VALUES ({category_id}, {brand_id}, 'acme-phone-1', 'acme:phone-1', 'PHONE-1', 'Acme Phone 1', 'draft')
         RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("product id");

    Ok((category_id, brand_id, product_id))
}

#[laravel::test]
async fn all_picapare_tables_and_users_role_exist(_app: Application) -> laravel::Result<()> {
    let expected_tables = [
        "users",
        "admin_api_tokens",
        "exchange_rates",
        "categories",
        "brands",
        "spec_groups",
        "spec_definitions",
        "products",
        "product_variants",
        "variant_regional_prices",
        "product_images",
        "product_reviews",
        "product_benchmarks",
        "product_external_refs",
        "sync_runs",
        "comparisons",
        "blog_categories",
        "blog_tags",
        "blog_posts",
        "blog_post_tag",
    ];

    let rows = db::query!("SELECT name FROM sqlite_master WHERE type = 'table'")
        .select()
        .await?;
    let mut existing = Vec::with_capacity(rows.len());
    for row in rows {
        existing.push(row.try_get::<String>("name")?);
    }

    for table in expected_tables {
        assert!(
            existing.iter().any(|name| name == table),
            "missing table `{table}`; found {existing:?}"
        );
    }

    let user_cols = db::query!("PRAGMA table_info(users)").select().await?;
    let mut has_role = false;
    for row in user_cols {
        if row.try_get::<String>("name")? == "role" {
            has_role = true;
            break;
        }
    }
    assert!(has_role, "expected `role` column on `users` table");

    Ok(())
}

#[laravel::test]
async fn partial_unique_and_expression_indexes_exist(_app: Application) -> laravel::Result<()> {
    let product_indexes = table_index_sqls("products").await?;
    assert!(
        product_indexes
            .iter()
            .any(|sql| sql.contains("on products (category_id, status)")),
        "missing B-Tree index on products (category_id, status); got {product_indexes:?}"
    );

    let variant_indexes = table_index_sqls("product_variants").await?;
    assert!(
        variant_indexes.iter().any(|sql| {
            sql.contains("unique index")
                && sql.contains("on product_variants (product_id)")
                && sql.contains("where is_default = 1")
        }),
        "missing partial unique index on product_variants (product_id) WHERE is_default = 1; got {variant_indexes:?}"
    );

    let image_indexes = table_index_sqls("product_images").await?;
    assert!(
        image_indexes.iter().any(|sql| {
            sql.contains("unique index")
                && sql.contains("on product_images (product_id)")
                && sql.contains("where is_primary = 1 and variant_id is null")
        }),
        "missing partial unique index on product_images (product_id) WHERE is_primary = 1 AND variant_id IS NULL; got {image_indexes:?}"
    );
    assert!(
        image_indexes.iter().any(|sql| {
            sql.contains("unique index") && sql.contains("on product_images (product_id, content_hash)")
        }),
        "missing unique index on product_images (product_id, content_hash); got {image_indexes:?}"
    );

    let review_indexes = table_index_sqls("product_reviews").await?;
    assert!(
        review_indexes.iter().any(|sql| {
            sql.contains("unique index") && sql.contains("on product_reviews (product_id, canonical_url)")
        }),
        "missing unique index on product_reviews (product_id, canonical_url); got {review_indexes:?}"
    );

    let ext_ref_indexes = table_index_sqls("product_external_refs").await?;
    assert!(
        ext_ref_indexes.iter().any(|sql| {
            sql.contains("unique index") && sql.contains("on product_external_refs (source_name, external_id)")
        }),
        "missing unique index on product_external_refs (source_name, external_id); got {ext_ref_indexes:?}"
    );

    let benchmark_indexes = table_index_sqls("product_benchmarks").await?;
    assert!(
        benchmark_indexes.iter().any(|sql| {
            sql.contains("unique index")
                && sql.contains("on product_benchmarks")
                && sql.contains("coalesce(variant_id, 0)")
                && sql.contains("suite")
                && sql.contains("metric")
                && sql.contains("source")
        }),
        "missing expression unique index on product_benchmarks with COALESCE(variant_id, 0); got {benchmark_indexes:?}"
    );

    Ok(())
}

#[laravel::test]
async fn sqlite_enforces_partial_unique_expression_unique_and_foreign_keys(_app: Application) -> laravel::Result<()> {
    let fk_enabled = db::query!("PRAGMA foreign_keys").scalar::<i64>().await?;
    assert_eq!(fk_enabled, Some(1), "expected SQLite PRAGMA foreign_keys = 1");

    let (_, _, product_id) = seed_product_graph().await?;

    // Duplicate default variant must be rejected; multiple non-default variants are allowed.
    let default_variant_id = db::query!(
        "INSERT INTO product_variants (product_id, slug, label, is_default, base_price_usd_cents)
         VALUES ({product_id}, '128gb', '128GB', 1, 79900)
         RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("default variant id");

    let dup_default = db::query!(
        "INSERT INTO product_variants (product_id, slug, label, is_default, base_price_usd_cents)
         VALUES ({product_id}, '256gb', '256GB', 1, 89900)"
    )
    .insert()
    .await
    .expect_err("second default variant must violate partial unique index");
    assert!(
        db::is_unique_violation(&dup_default),
        "expected unique violation, got: {dup_default}"
    );

    db::query!(
        "INSERT INTO product_variants (product_id, slug, label, is_default, base_price_usd_cents)
         VALUES ({product_id}, '256gb', '256GB', 0, 89900)"
    )
    .insert()
    .await?;
    db::query!(
        "INSERT INTO product_variants (product_id, slug, label, is_default, base_price_usd_cents)
         VALUES ({product_id}, '512gb', '512GB', 0, 109900)"
    )
    .insert()
    .await?;

    // Duplicate primary product-level image must be rejected; variant primary image is allowed.
    db::query!(
        "INSERT INTO product_images (product_id, variant_id, storage_disk, path_or_url, content_hash, is_primary)
         VALUES ({product_id}, NULL, 'public', 'products/smartphones/acme-phone-1/hash1.webp', 'hash1', 1)"
    )
    .insert()
    .await?;

    let dup_primary = db::query!(
        "INSERT INTO product_images (product_id, variant_id, storage_disk, path_or_url, content_hash, is_primary)
         VALUES ({product_id}, NULL, 'public', 'products/smartphones/acme-phone-1/hash2.webp', 'hash2', 1)"
    )
    .insert()
    .await
    .expect_err("second primary product-level image must violate partial unique index");
    assert!(
        db::is_unique_violation(&dup_primary),
        "expected unique violation, got: {dup_primary}"
    );

    let dup_hash = db::query!(
        "INSERT INTO product_images (product_id, variant_id, storage_disk, path_or_url, content_hash, is_primary)
         VALUES ({product_id}, {default_variant_id}, 'public', 'products/smartphones/acme-phone-1/hash1.webp', 'hash1', 1)"
    )
    .insert()
    .await
    .expect_err("duplicate (product_id, content_hash) must violate unique index");
    assert!(
        db::is_unique_violation(&dup_hash),
        "expected unique violation, got: {dup_hash}"
    );

    db::query!(
        "INSERT INTO product_images (product_id, variant_id, storage_disk, path_or_url, content_hash, is_primary)
         VALUES ({product_id}, {default_variant_id}, 'public', 'products/smartphones/acme-phone-1/hash3.webp', 'hash3', 1)"
    )
    .insert()
    .await?;

    // Duplicate review canonical_url per product must be rejected.
    db::query!(
        "INSERT INTO product_reviews (product_id, platform, url, canonical_url, title)
         VALUES ({product_id}, 'youtube', 'https://youtube.com/watch?v=abc123&si=xyz', 'https://youtube.com/watch?v=abc123', 'Review 1')"
    )
    .insert()
    .await?;

    let dup_review = db::query!(
        "INSERT INTO product_reviews (product_id, platform, url, canonical_url, title)
         VALUES ({product_id}, 'youtube', 'https://youtube.com/watch?v=abc123', 'https://youtube.com/watch?v=abc123', 'Review 1 duplicate')"
    )
    .insert()
    .await
    .expect_err("duplicate review canonical_url must violate unique index");
    assert!(
        db::is_unique_violation(&dup_review),
        "expected unique violation, got: {dup_review}"
    );

    // Duplicate external ref (source_name, external_id) must be rejected.
    db::query!(
        "INSERT INTO product_external_refs (product_id, source_name, external_id, source_hash, last_synced_at)
         VALUES ({product_id}, 'eprel', '123456', 'src_hash_1', '2026-12-21 00:00:00')"
    )
    .insert()
    .await?;

    let dup_ref = db::query!(
        "INSERT INTO product_external_refs (product_id, source_name, external_id, source_hash, last_synced_at)
         VALUES ({product_id}, 'eprel', '123456', 'src_hash_2', '2026-12-21 01:00:00')"
    )
    .insert()
    .await
    .expect_err("duplicate (source_name, external_id) must violate unique index");
    assert!(
        db::is_unique_violation(&dup_ref),
        "expected unique violation, got: {dup_ref}"
    );

    // Duplicate benchmark with NULL variant_id must be rejected via COALESCE(variant_id, 0).
    db::query!(
        "INSERT INTO product_benchmarks (product_id, variant_id, suite, metric, score, source)
         VALUES ({product_id}, NULL, 'geekbench6', 'multi_core', 7200.5, 'official')"
    )
    .insert()
    .await?;

    let dup_bench = db::query!(
        "INSERT INTO product_benchmarks (product_id, variant_id, suite, metric, score, source)
         VALUES ({product_id}, NULL, 'geekbench6', 'multi_core', 7300.0, 'official')"
    )
    .insert()
    .await
    .expect_err("duplicate NULL-variant benchmark must violate expression unique index");
    assert!(
        db::is_unique_violation(&dup_bench),
        "expected unique violation, got: {dup_bench}"
    );

    db::query!(
        "INSERT INTO product_benchmarks (product_id, variant_id, suite, metric, score, source)
         VALUES ({product_id}, {default_variant_id}, 'geekbench6', 'multi_core', 7250.0, 'official')"
    )
    .insert()
    .await?;

    // Invalid foreign key must be rejected.
    let bad_fk = db::query!(
        "INSERT INTO product_variants (product_id, slug, label, is_default, base_price_usd_cents)
         VALUES (999999, 'orphan', 'Orphan', 0, 100)"
    )
    .insert()
    .await
    .expect_err("orphan foreign key must be rejected");
    assert!(
        db::is_foreign_key_violation(&bad_fk),
        "expected FK violation, got: {bad_fk}"
    );

    Ok(())
}
