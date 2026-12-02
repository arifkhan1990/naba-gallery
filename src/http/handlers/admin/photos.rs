use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::actions;
use crate::models::{Auction, AuctionStatus, OwnershipTransfer, OwnershipTransferKind, Photo, PhotoSource};

#[laravel::query]
#[derive(Clone, Default, Serialize)]
pub struct PhotoFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub source: Option<String>,
}

pub async fn index(Query(filters): Query<PhotoFilters>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Photos"));

    let mut query = Photo::query();

    if let Some(search) = filters.search.as_deref().filter(|value| !value.trim().is_empty()) {
        query = query.filter(db::search(["title", "description", "author"], search));
    }

    if let Some(source) = filters.source.as_deref().and_then(PhotoSource::from_slug) {
        query = query.filter(Photo::source.eq(source));
    }

    let photos = query
        .with(Photo::tags)
        .order_by(Photo::created_at.desc())
        .order_by(Photo::id.desc())
        .paginate(20)
        .await?
        .with_query_string();

    Ok(inertia::render("Admin/Photos/Index", props! { photos, filters }))
}

pub async fn edit(photo: Photo) -> laravel::Result<Page> {
    head::merge(Head::new().title("Edit photo"));

    let photo = Photo::query().with(Photo::tags).find_or_fail(photo.id).await?;
    let tag_names = photo
        .tags
        .iter()
        .map(|tag| tag.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");

    Ok(inertia::render("Admin/Photos/Edit", props! { photo, tag_names }))
}

#[laravel::input(fills = Photo)]
#[validate(authenticated)]
pub struct EditPhoto {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    #[serde(default)]
    pub featured: bool,
    #[fill(skip)]
    #[serde(default)]
    #[validate(max_length(500))]
    pub tag_names: String,
}

pub async fn update(mut photo: Photo, Valid(input): Valid<EditPhoto>) -> laravel::Result<Redirect> {
    update!(photo { ..&input }).await?;

    let tags = input
        .tag_names
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();

    actions::photos::sync_tags(&photo, &tags).await?;
    inertia::flash("toast", "Photo updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy(photo: Photo) -> laravel::Result<Redirect> {
    let listed = Auction::query()
        .filter(Auction::photo_id.eq(photo.id))
        .filter(Auction::status.is_in([AuctionStatus::Scheduled, AuctionStatus::Live]))
        .exists()
        .await?;

    if listed {
        return Err(laravel::validation::InvalidInput::new()
            .with("photo", "Cancel the open auction before deleting this photograph.")
            .into());
    }

    let sold = OwnershipTransfer::query()
        .filter(OwnershipTransfer::photo_id.eq(photo.id))
        .filter(OwnershipTransfer::kind.is_in([OwnershipTransferKind::AuctionSale, OwnershipTransferKind::DirectSale]))
        .exists()
        .await?;

    if sold {
        return Err(laravel::validation::InvalidInput::new()
            .with(
                "photo",
                "This photograph has ownership history and must stay in the archive.",
            )
            .into());
    }

    actions::photos::delete_photo(photo).await?;
    inertia::flash("toast", "Photo deleted.")?;

    Ok(Redirect::to("/admin/photos"))
}
