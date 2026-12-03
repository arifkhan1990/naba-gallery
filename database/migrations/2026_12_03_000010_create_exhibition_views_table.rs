use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("exhibition_views", |table| {
            table.id();
            table.foreign_id("exhibition_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").nullable().references("users").null_on_delete();
            table.string("visitor_id").length(64).index();
            table.timestamp("viewed_at").index();
            table.timestamp("created_at");

            table.index(["exhibition_id", "viewed_at"]);
            table.index(["exhibition_id", "visitor_id"]);
        })
        .await
}
