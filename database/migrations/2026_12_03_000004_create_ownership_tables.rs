use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("photo_ownerships", |table| {
            table.id();
            table.foreign_id("photo_id").unique().constrained().cascade_on_delete();
            table.foreign_id("owner_id").references("users").cascade_on_delete();
            table.string("currency").length(3).default("BDT");
            table.timestamp("acquired_at");
            table.timestamps();

            table.index(["owner_id", "acquired_at"]);
        })
        .await?;

    tx.schema()
        .create("ownership_transfers", |table| {
            table.id();
            table.foreign_id("photo_id").constrained().cascade_on_delete();
            table.foreign_id("from_user_id").nullable().references("users").null_on_delete();
            table.foreign_id("to_user_id").references("users").cascade_on_delete();
            table.string("kind").length(30).index();
            table.string("currency").length(3).default("BDT");
            table.big_integer("amount_cents").default(0);
            table.big_integer("fee_cents").default(0);
            table.big_integer("seller_net_cents").default(0);
            table.foreign_id("auction_id").nullable().index();
            table.timestamp("created_at").index();
        })
        .await?;

    tx.schema()
        .create("photo_events", |table| {
            table.id();
            table.foreign_id("photo_id").constrained().cascade_on_delete();
            table.foreign_id("actor_id").nullable().references("users").null_on_delete();
            table.string("actor_name").length(120).nullable();
            table.string("kind").length(40).index();
            table.string("summary").length(255);
            table.json("data").nullable();
            table.timestamp("created_at").index();

            table.index(["photo_id", "created_at"]);
        })
        .await
}
