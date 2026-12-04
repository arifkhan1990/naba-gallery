use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("photos", |table| {
            table.boolean("merch_enabled").default(false).index();
            table.integer("merch_royalty_percent").default(15);
            table.text("merch_note").nullable();
        })
        .await?;

    tx.query(
        "UPDATE photos SET merch_enabled = true, merch_royalty_percent = 0
         WHERE source IN ('picsum', 'cleveland', 'met', 'nasa')",
    )
    .statement()
    .await?;

    tx.schema()
        .create("merch_products", |table| {
            table.id();
            table.string("slug").length(120).unique();
            table.string("name").length(140);
            table.string("tagline").length(180).nullable();
            table.text("description").nullable();
            table.string("category").length(30).index();
            table.string("mockup").length(30).index();
            table.integer("print_x").default(0);
            table.integer("print_y").default(0);
            table.integer("print_width").default(6000);
            table.integer("print_height").default(6000);
            table.integer("print_px_width").default(2400);
            table.integer("print_px_height").default(2400);
            table.integer("default_royalty_percent").default(15);
            table.boolean("featured").default(false).index();
            table.boolean("active").default(true).index();
            table.integer("sort_order").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("merch_variants", |table| {
            table.id();
            table.foreign_id("product_id").references("merch_products").cascade_on_delete();
            table.string("sku").length(80);
            table.string("name").length(100);
            table.string("color_name").length(60);
            table.string("color_hex").length(7).default("#111111");
            table.string("size").length(30).nullable();
            table.big_integer("price_delta_cents").default(0);
            table.string("provider_sku").length(100).nullable();
            table.boolean("active").default(true);
            table.timestamps();

            table.unique(["product_id", "sku"]);
            table.index(["product_id", "active"]);
        })
        .await?;

    tx.schema()
        .create("merch_market_configs", |table| {
            table.id();
            table.foreign_id("product_id").references("merch_products").cascade_on_delete();
            table.string("region").length(10).index();
            table.string("currency").length(3).default("BDT");
            table.big_integer("base_price_cents");
            table.big_integer("unit_cost_cents");
            table.big_integer("shipping_cents").default(0);
            table.string("fulfillment_provider").length(30).default("local_vendor");
            table.string("provider_sku").length(100).nullable();
            table.integer("estimated_days_min").default(3);
            table.integer("estimated_days_max").default(7);
            table.boolean("active").default(true);
            table.timestamps();

            table.unique(["product_id", "region"]);
        })
        .await?;

    tx.schema()
        .create("merch_vendors", |table| {
            table.id();
            table.foreign_id("user_id").nullable().unique().references("users").null_on_delete();
            table.string("name").length(140);
            table.string("slug").length(140).unique();
            table.string("email").length(180).nullable();
            table.string("phone").length(40).nullable();
            table.string("city").length(100).nullable();
            table.json("capabilities").default("[]");
            table.boolean("active").default(true).index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("merch_designs", |table| {
            table.id();
            table.string("public_id").length(40).unique();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("photo_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").references("merch_products").cascade_on_delete();
            table.foreign_id("variant_id").references("merch_variants").cascade_on_delete();
            table.string("placement").length(30).default("front");
            table.json("transform");
            table.string("background_hex").length(7).default("#ffffff");
            table.string("preview_path").nullable();
            table.string("print_file_path").nullable();
            table.string("status").length(20).default("draft").index();
            table.timestamps();

            table.index(["user_id", "created_at"]);
            table.index(["photo_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("merch_orders", |table| {
            table.id();
            table.string("reference").length(40).unique();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("status").length(30).default("paid").index();
            table.string("region").length(10).index();
            table.string("currency").length(3).default("BDT");
            table.big_integer("subtotal_cents");
            table.big_integer("shipping_cents").default(0);
            table.big_integer("total_cents");
            table.big_integer("cost_cents").default(0);
            table.big_integer("royalty_cents").default(0);
            table.big_integer("platform_fee_cents").default(0);
            table.string("payment_method").length(30).default("wallet");
            table.string("contact_name").length(140);
            table.string("contact_phone").length(40);
            table.text("address_line");
            table.string("city").length(120);
            table.string("postal_code").length(30).nullable();
            table.string("country").length(80);
            table.foreign_id("vendor_id").nullable().references("merch_vendors").null_on_delete();
            table.text("notes").nullable();
            table.timestamp("placed_at");
            table.timestamp("paid_at").nullable();
            table.timestamp("production_at").nullable();
            table.timestamp("shipped_at").nullable();
            table.timestamp("delivered_at").nullable();
            table.timestamp("cancelled_at").nullable();
            table.string("tracking_number").length(120).nullable();
            table.text("tracking_url").nullable();
            table.string("courier").length(80).nullable();
            table.timestamps();

            table.index(["user_id", "created_at"]);
            table.index(["status", "created_at"]);
            table.index(["vendor_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("merch_order_items", |table| {
            table.id();
            table.foreign_id("order_id").references("merch_orders").cascade_on_delete();
            table.foreign_id("design_id").nullable().references("merch_designs").null_on_delete();
            table.foreign_id("product_id").references("merch_products").null_on_delete();
            table.foreign_id("variant_id").references("merch_variants").null_on_delete();
            table.foreign_id("photo_id").constrained().null_on_delete();
            table.integer("quantity").default(1);
            table.big_integer("unit_price_cents");
            table.big_integer("unit_cost_cents").default(0);
            table.big_integer("royalty_cents").default(0);
            table.string("currency").length(3).default("BDT");
            table.json("snapshot");
            table.string("print_file_path").nullable();
            table.timestamp("created_at").index();
        })
        .await?;

    tx.schema()
        .create("merch_royalties", |table| {
            table.id();
            table.foreign_id("order_id").references("merch_orders").cascade_on_delete();
            table.foreign_id("order_item_id").references("merch_order_items").cascade_on_delete();
            table.foreign_id("photo_id").constrained().null_on_delete();
            table.foreign_id("owner_id").references("users").cascade_on_delete();
            table.string("currency").length(3).default("BDT");
            table.big_integer("amount_cents");
            table.integer("rate_percent").default(0);
            table.string("status").length(20).default("pending").index();
            table.timestamp("credited_at").nullable();
            table.timestamp("created_at").index();

            table.index(["owner_id", "status"]);
            table.index(["order_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("merch_fulfillments", |table| {
            table.id();
            table.foreign_id("order_id").references("merch_orders").cascade_on_delete();
            table.string("provider").length(30).index();
            table.foreign_id("vendor_id").nullable().references("merch_vendors").null_on_delete();
            table.string("status").length(30).default("queued").index();
            table.string("external_id").length(140).nullable();
            table.json("request_payload").nullable();
            table.json("response_payload").nullable();
            table.text("error").nullable();
            table.timestamp("submitted_at").nullable();
            table.timestamp("completed_at").nullable();
            table.timestamps();

            table.index(["order_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("merch_fulfillment_events", |table| {
            table.id();
            table.foreign_id("fulfillment_id").references("merch_fulfillments").cascade_on_delete();
            table.string("status").length(30);
            table.string("message").length(255);
            table.json("data").nullable();
            table.timestamp("created_at").index();

            table.index(["fulfillment_id", "created_at"]);
        })
        .await
}