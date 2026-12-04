use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("merch_orders", |table| {
            table.string("payment_status").length(20).default("paid").index();
            table.string("country_code").length(2).default("BD");
            table
                .foreign_id("replacement_for_order_id")
                .nullable()
                .references("merch_orders")
                .null_on_delete();
        })
        .await?;

    tx.schema()
        .alter("merch_fulfillments", |table| {
            table.string("download_token").length(64).nullable().unique();
            table.timestamp("download_expires_at").nullable();
            table.integer("attempts").default(0);
            table.timestamp("next_attempt_at").nullable();
        })
        .await?;

    tx.schema()
        .alter("merch_products", |table| {
            table.string("mockup_image_path").nullable();
        })
        .await?;

    tx.schema()
        .alter("payout_requests", |table| {
            table.string("admin_reference").length(120).nullable();
        })
        .await?;

    tx.schema()
        .create("merch_returns", |table| {
            table.id();
            table.foreign_id("order_id").references("merch_orders").cascade_on_delete();
            table
                .foreign_id("order_item_id")
                .nullable()
                .references("merch_order_items")
                .null_on_delete();
            table.foreign_id("user_id").references("users").cascade_on_delete();
            table.string("kind").length(20);
            table.string("status").length(20).default("requested").index();
            table.text("reason");
            table.text("evidence").nullable();
            table.text("admin_note").nullable();
            table
                .foreign_id("replacement_order_id")
                .nullable()
                .references("merch_orders")
                .null_on_delete();
            table.timestamp("requested_at");
            table.timestamp("resolved_at").nullable();
            table.timestamps();

            table.index(["order_id", "status"]);
            table.index(["user_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("kyc_profiles", |table| {
            table.id();
            table.foreign_id("user_id").unique().references("users").cascade_on_delete();
            table.string("legal_name").length(180);
            table.string("date_of_birth").length(10);
            table.text("address_line");
            table.string("city").length(120);
            table.string("country").length(80);
            table.string("id_type").length(20);
            table.text("id_number");
            table.string("status").length(20).default("pending").index();
            table.text("admin_note").nullable();
            table.timestamp("submitted_at");
            table.timestamp("reviewed_at").nullable();
            table.timestamps();
        })
        .await
}
