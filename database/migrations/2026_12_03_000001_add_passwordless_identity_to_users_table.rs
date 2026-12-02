use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("email").nullable().change();
            table.string("phone").length(20).nullable().unique();
            table.timestamp("phone_verified_at").nullable();
            table.timestamp("last_login_at").nullable();
            table.string("headline").length(120).nullable();
            table.text("bio").nullable();
        })
        .await
}
