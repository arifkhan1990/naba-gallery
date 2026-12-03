use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("terms_acceptances", |table| {
            table.id();
            table.big_integer("user_id").index();
            table.string("terms_version").length(32);
            table.timestamp("accepted_at");
            table.string("ip_address").length(45).nullable();
            table.timestamps();
        })
        .await
}
