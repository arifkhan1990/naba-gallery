use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payment_intents", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("provider").length(20).index();
            table.string("reference").length(64).unique();
            table.big_integer("amount_cents");
            table.big_integer("provider_amount_cents");
            table.string("provider_currency").length(3);
            table.string("status").length(20).default("pending").index();
            table.string("external_id").length(255).nullable().index();
            table.text("checkout_url").nullable();
            table.json("payload").nullable();
            table.timestamp("paid_at").nullable();
            table.timestamps();

            table.index(["user_id", "created_at"]);
            table.index(["status", "created_at"]);
        })
        .await
}
