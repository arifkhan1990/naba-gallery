use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("auctions", |table| {
            table.id();
            table.foreign_id("photo_id").constrained().cascade_on_delete();
            table.foreign_id("exhibition_id").nullable().references("exhibitions").null_on_delete();
            table.foreign_id("seller_id").references("users").cascade_on_delete();
            table.string("status").length(20).default("scheduled").index();
            table.string("currency").length(3).default("BDT");
            table.big_integer("starting_bid_cents");
            table.big_integer("reserve_price_cents").nullable();
            table.big_integer("min_increment_cents");
            table.big_integer("buyout_price_cents").nullable();
            table.integer("fee_percent").default(10);
            table.integer("anti_snipe_seconds").default(120);
            table.integer("extension_count").default(0);
            table.timestamp("starts_at").index();
            table.timestamp("ends_at").index();
            table.timestamp("original_ends_at");
            table.big_integer("current_bid_cents").nullable();
            table.foreign_id("highest_bid_id").nullable().index();
            table.foreign_id("winner_id").nullable().references("users").null_on_delete();
            table.timestamp("settled_at").nullable();
            table.timestamp("cancelled_at").nullable();
            table.timestamps();

            table.index(["status", "ends_at"]);
            table.index(["photo_id", "status"]);
            table.index(["seller_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("bids", |table| {
            table.id();
            table.foreign_id("auction_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.big_integer("amount_cents");
            table.string("status").length(20).default("active").index();
            table.timestamp("created_at").index();

            table.index(["auction_id", "amount_cents"]);
            table.index(["user_id", "created_at"]);
        })
        .await
}
