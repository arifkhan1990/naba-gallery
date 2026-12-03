use laravel::db::{self, Builder};
use laravel::head::schema::Thing;
use laravel::head::{self, Head, Link, OgImage, TwitterImage};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::url;
use serde::Serialize;

use crate::models::{Collection, ColorFamily, Favorite, Orientation, Photo, PhotoSource, Tag};
use crate::services::storage as gallery_storage;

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

    head::merge(explore_head(&featured));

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

fn explore_head(featured: &[Photo]) -> Head {
    let mut head = Head::new()
        .title("Explore")
        .description("A living archive of remarkable photographs, imported from the open web.")
        .schema(
            Thing::new("WebSite")
                .set("name", "Naba Gallery")
                .set("url", url::to("/"))
                .set(
                    "potentialAction",
                    Thing::new("SearchAction")
                        .set("target", format!("{}/?search={{search_term_string}}", url::to("/")))
                        .set("query-input", "required name=search_term_string"),
                ),
        );

    if let Some(hero) = featured.first() {
        let fallback = gallery_storage::public_image_url(&hero.storage_path, "large.jpg");
        let small = gallery_storage::public_image_url(&hero.storage_path, "medium-720.webp");
        let large = gallery_storage::public_image_url(&hero.storage_path, "medium-1400.webp");

        head = head
            .og_image(OgImage::new(url::to(&fallback)).alt(&hero.title))
            .twitter_image(TwitterImage::new(url::to(&fallback)).alt(&hero.title))
            .link(
                Link::new("preload", &small)
                    .attr("as", "image")
                    .attr("type", "image/webp")
                    .attr("imagesrcset", format!("{small} 720w, {large} 1400w"))
                    .attr("imagesizes", "(min-width: 1024px) 500px")
                    .attr("media", "(min-width: 1024px)")
                    .attr("fetchpriority", "high"),
            );
    }

    head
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
