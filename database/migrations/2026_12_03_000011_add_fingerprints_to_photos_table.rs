use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("photos", |table| {
            table.big_integer("perceptual_hash").nullable();
            table.big_integer("difference_hash").nullable();
            table.binary("image_signature").nullable();
            table.index("perceptual_hash");
        })
        .await
}
