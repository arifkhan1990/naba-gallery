use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("otp_codes", |table| {
            table.id();
            table.string("identifier").length(255).index();
            table.string("channel").length(10);
            table.string("purpose").length(20).default("login");
            table.string("code_hash").length(64);
            table.string("salt").length(64);
            table.integer("attempts").default(0);
            table.timestamp("expires_at").index();
            table.timestamp("consumed_at").nullable();
            table.string("ip_address").length(45).nullable();
            table.timestamps();

            table.index(["identifier", "created_at"]);
        })
        .await
}
