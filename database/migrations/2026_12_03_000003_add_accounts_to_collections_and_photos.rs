use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("collections", |table| {
            table.foreign_id("user_id").nullable().references("users").null_on_delete();
            table.index(["user_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .alter("favorites", |table| {
            table.foreign_id("user_id").nullable().references("users").null_on_delete();

            table.unique(["photo_id", "user_id"]);
            table.index(["user_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .alter("photos", |table| {
            table.foreign_id("uploaded_by_id").nullable().references("users").null_on_delete();
            table.index(["uploaded_by_id", "created_at"]);
        })
        .await
}
