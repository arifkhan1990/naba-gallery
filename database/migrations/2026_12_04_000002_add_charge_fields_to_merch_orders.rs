use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("merch_orders", |table| {
            table.big_integer("charge_cents").default(0);
            table.string("charge_currency").length(3).default("BDT");
        })
        .await
}
