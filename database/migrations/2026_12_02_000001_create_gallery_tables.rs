use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name").length(100);
            table.string("slug").length(100).unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("import_runs", |table| {
            table.id();
            table.string("source").length(30).index();
            table.string("query").nullable();
            table.integer("requested_count");
            table.integer("imported_count").default(0);
            table.integer("skipped_count").default(0);
            table.integer("failed_count").default(0);
            table.string("status").length(20).index();
            table.text("error").nullable();
            table.timestamp("started_at").nullable();
            table.timestamp("finished_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("photos", |table| {
            table.id();
            table.string("slug").unique();
            table.string("title");
            table.text("description").nullable();
            table.string("source").length(30);
            table.string("source_id");
            table.text("source_url").nullable();
            table.string("author");
            table.text("author_url").nullable();
            table.string("license").length(120);
            table.text("license_url").nullable();
            table.string("storage_path");
            table.string("original_extension").length(10);
            table.integer("width");
            table.integer("height");
            table.string("orientation").length(20).index();
            table.string("color").length(20).index();
            table.string("dominant_color").length(7);
            table.text("placeholder");
            table.string("checksum").length(64).unique();
            table.boolean("featured").default(false).index();
            table.big_integer("views_count").default(0);
            table.big_integer("downloads_count").default(0);
            table.big_integer("favorites_count").default(0);
            table.foreign_id("import_run_id").nullable().references("import_runs").null_on_delete();
            table.timestamps();

            table.unique(["source", "source_id"]);
            table.index(["featured", "created_at"]);
            table.full_text(["title", "description", "author"]);
        })
        .await?;

    tx.schema()
        .create("photo_tag", |table| {
            table.foreign_id("photo_id").constrained().cascade_on_delete();
            table.foreign_id("tag_id").constrained().cascade_on_delete();

            table.unique(["photo_id", "tag_id"]);
        })
        .await?;

    tx.schema()
        .create("favorites", |table| {
            table.id();
            table.foreign_id("photo_id").constrained().cascade_on_delete();
            table.string("visitor_id").length(64).index();
            table.timestamps();

            table.unique(["photo_id", "visitor_id"]);
        })
        .await?;

    tx.schema()
        .create("collections", |table| {
            table.id();
            table.string("visitor_id").length(64).index();
            table.string("name").length(100);
            table.string("slug").unique();
            table.text("description").nullable();
            table.boolean("is_public").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("collection_photo", |table| {
            table.foreign_id("collection_id").constrained().cascade_on_delete();
            table.foreign_id("photo_id").constrained().cascade_on_delete();

            table.unique(["collection_id", "photo_id"]);
        })
        .await
}
