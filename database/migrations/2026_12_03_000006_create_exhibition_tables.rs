use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("exhibitions", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title").length(140);
            table.string("slug").unique();
            table.text("description").nullable();
            table.foreign_id("cover_photo_id").nullable().references("photos").null_on_delete();
            table.string("visibility").length(20).default("public").index();
            table.string("status").length(20).default("draft").index();
            table.timestamp("starts_at").nullable().index();
            table.timestamp("ends_at").nullable();
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.index(["status", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("exhibition_members", |table| {
            table.id();
            table.foreign_id("exhibition_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").nullable().references("users").cascade_on_delete();
            table.string("role").length(20).default("exhibitor");
            table.string("status").length(20).default("invited").index();
            table.foreign_id("invited_by_id").nullable().references("users").null_on_delete();
            table.string("invited_identifier").length(255).nullable();
            table.string("invite_token").length(64).nullable().unique();
            table.timestamp("accepted_at").nullable();
            table.timestamps();

            table.unique(["exhibition_id", "user_id"]);
            table.index(["user_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("exhibition_items", |table| {
            table.id();
            table.foreign_id("exhibition_id").constrained().cascade_on_delete();
            table.foreign_id("photo_id").constrained().cascade_on_delete();
            table.foreign_id("added_by_id").references("users").cascade_on_delete();
            table.text("note").nullable();
            table.integer("position").default(0);
            table.timestamps();

            table.unique(["exhibition_id", "photo_id"]);
            table.index(["exhibition_id", "position"]);
        })
        .await
}
