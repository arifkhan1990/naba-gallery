use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::{Collection, Favorite, ImportRun, Photo};

#[derive(Serialize)]
struct Stats {
    photos: u64,
    imports: u64,
    favorites: u64,
    collections: u64,
    views: i64,
    downloads: i64,
}

pub async fn show() -> laravel::Result<Page> {
    head::merge(Head::new().title("Dashboard"));

    let stats = Stats {
        photos: Photo::query().count().await?,
        imports: ImportRun::query().count().await?,
        favorites: Favorite::query().count().await?,
        collections: Collection::query().count().await?,
        views: Photo::query().sum(Photo::views_count).await?.unwrap_or(0),
        downloads: Photo::query().sum(Photo::downloads_count).await?.unwrap_or(0),
    };

    let recent_photos = Photo::query()
        .with(Photo::tags)
        .latest(Photo::created_at)
        .limit(8)
        .get()
        .await?;

    let recent_imports = ImportRun::query().latest(ImportRun::created_at).limit(5).get().await?;

    Ok(inertia::render(
        "Admin/Dashboard",
        props! {
            stats,
            recent_photos,
            recent_imports,
        },
    ))
}
