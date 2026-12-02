use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("wallets", |table| {
            table.id();
            table.foreign_id("user_id").unique().constrained().cascade_on_delete();
            table.string("currency").length(3).default("BDT");
            table.big_integer("balance_cents").default(0);
            table.big_integer("held_cents").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("wallet_transactions", |table| {
            table.id();
            table.foreign_id("wallet_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("kind").length(40).index();
            table.string("currency").length(3).default("BDT");
            table.big_integer("amount_cents").default(0);
            table.big_integer("held_delta_cents").default(0);
            table.big_integer("balance_after");
            table.big_integer("held_after");
            table.string("reference_type").length(40).nullable();
            table.big_integer("reference_id").nullable();
            table.string("memo").length(255).nullable();
            table.timestamp("created_at").index();

            table.index(["user_id", "created_at"]);
            table.index(["reference_type", "reference_id"]);
        })
        .await?;

    tx.schema()
        .create("payout_requests", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("currency").length(3).default("BDT");
            table.big_integer("amount_cents");
            table.string("method").length(20);
            table.string("destination").length(120);
            table.string("status").length(20).default("pending").index();
            table.text("admin_note").nullable();
            table.timestamp("requested_at");
            table.timestamp("processed_at").nullable();
            table.timestamps();

            table.index(["user_id", "created_at"]);
        })
        .await
}
