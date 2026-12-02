use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::{Photo, PhotoSource};

#[derive(Serialize)]
struct Stats {
    photos: u64,
    views: i64,
    favorites: i64,
}

#[derive(Serialize)]
struct SourceInfo {
    value: PhotoSource,
    name: &'static str,
    url: &'static str,
    photos: u64,
    license: &'static str,
    description: &'static str,
}

pub async fn show() -> laravel::Result<Page> {
    head::merge(
        Head::new()
            .title("About")
            .description("How Naba Gallery collects, stores, and credits the photographs it shows."),
    );

    let stats = Stats {
        photos: Photo::query().count().await?,
        views: Photo::query().sum(Photo::views_count).await?.unwrap_or(0),
        favorites: Photo::query().sum(Photo::favorites_count).await?.unwrap_or(0),
    };

    let mut sources = Vec::new();

    for source in PhotoSource::ALL {
        sources.push(SourceInfo {
            value: source,
            name: source.label(),
            url: source.homepage(),
            photos: Photo::query().filter(Photo::source.eq(source)).count().await?,
            license: source.license(),
            description: source.description(),
        });
    }

    Ok(inertia::render("About", props! { stats, sources }))
}
