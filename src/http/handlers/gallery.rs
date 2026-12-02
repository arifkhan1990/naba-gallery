use laravel::db::{self, Builder};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Collection, ColorFamily, Favorite, Orientation, Photo, PhotoSource, Tag};

#[laravel::query]
#[derive(Clone, Default, Serialize)]
pub struct Filters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub source: Option<String>,
    #[validate(one_of("landscape", "portrait", "square"))]
    pub orientation: Option<String>,
    #[validate(one_of("neutral", "red", "orange", "yellow", "green", "teal", "blue", "purple", "pink"))]
    pub color: Option<String>,
    #[validate(one_of("latest", "popular"))]
    pub sort: Option<String>,
    #[validate(max_length(100))]
    pub tag: Option<String>,
}

#[derive(Serialize)]
struct Stats {
    photos: u64,
    tags: u64,
    collections: u64,
    favorites: u64,
}

#[derive(Serialize)]
struct TagChip {
    name: String,
    slug: String,
    photos_count: u64,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    head::merge(
        Head::new()
            .title("Explore")
            .description("A living archive of remarkable photographs, imported from the open web."),
    );

    let stats = Stats {
        photos: Photo::query().count().await?,
        tags: Tag::query().count().await?,
        collections: Collection::query().count().await?,
        favorites: Favorite::query().count().await?,
    };

    let tags = Tag::query()
        .with_count(Tag::photos)
        .order_by(Tag::photos.count().desc())
        .order_by(Tag::name)
        .limit(18)
        .get()
        .await?
        .into_iter()
        .map(|tag| TagChip {
            name: tag.name,
            slug: tag.slug,
            photos_count: tag.photos.count(),
        })
        .collect::<Vec<_>>();

    let featured = Photo::query()
        .filter(Photo::featured.eq(true))
        .latest(Photo::created_at)
        .limit(6)
        .get()
        .await?;

    let scroll_filters = filters.clone();

    Ok(inertia::render(
        "Gallery/Index",
        props! {
            filters,
            stats,
            tags,
            featured,
            photos => inertia::scroll_with(move || async move {
                let page = apply_filters(Photo::query(), &scroll_filters)
                    .with(Photo::tags)
                    .cursor_paginate(24)
                    .await?
                    .with_query_string();

                Ok::<_, laravel::Error>(page)
            }),
        },
    ))
}

fn apply_filters(mut query: Builder<Photo>, filters: &Filters) -> Builder<Photo> {
    if let Some(search) = filters.search.as_deref().filter(|value| !value.trim().is_empty()) {
        let text = db::search(["title", "description", "author"], search);
        let tag = Photo::tags.exists_where(Tag::name.contains(search));

        query = query.filter(text | tag);
    }

    if let Some(source) = filters.source.as_deref().and_then(PhotoSource::from_slug) {
        query = query.filter(Photo::source.eq(source));
    }

    if let Some(orientation) = filters.orientation.as_deref().and_then(Orientation::from_slug) {
        query = query.filter(Photo::orientation.eq(orientation));
    }

    if let Some(color) = filters.color.as_deref().and_then(ColorFamily::from_slug) {
        query = query.filter(Photo::color.eq(color));
    }

    if let Some(tag) = filters.tag.as_deref().filter(|value| !value.is_empty()) {
        query = query.filter(Photo::tags.exists_where(Tag::slug.eq(tag)));
    }

    match filters.sort.as_deref() {
        Some("popular") => query
            .order_by(Photo::favorites_count.desc())
            .order_by(Photo::views_count.desc())
            .order_by(Photo::id.desc()),
        _ => query.order_by(Photo::created_at.desc()).order_by(Photo::id.desc()),
    }
}
