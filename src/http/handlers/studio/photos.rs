use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::{self, ownership, uploads};
use crate::config::GalleryQuality;
use crate::models::{Auction, AuctionStatus, OwnershipTransfer, OwnershipTransferKind, Photo, PhotoOwnership, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UploadPhoto {
    #[validate(required, image, max_kilobytes(20480))]
    pub photo: UploadedFile,
    #[validate(required, min_length(2), max_length(140))]
    pub title: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    #[validate(max_length(300))]
    pub tags: Option<String>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Your photographs"));

    let owned_ids = PhotoOwnership::query()
        .filter(PhotoOwnership::owner_id.eq(user.id))
        .pluck(PhotoOwnership::photo_id)
        .await?;

    let photos = Photo::query()
        .filter(Photo::id.is_in(&owned_ids))
        .with(Photo::tags)
        .order_by(Photo::created_at.desc())
        .paginate(24)
        .await?
        .with_query_string();

    let page_ids = photos.items().iter().map(|photo| photo.id).collect::<Vec<_>>();
    let sold_ids = OwnershipTransfer::query()
        .filter(OwnershipTransfer::photo_id.is_in(&page_ids))
        .filter(OwnershipTransfer::kind.is_in([OwnershipTransferKind::AuctionSale, OwnershipTransferKind::DirectSale]))
        .pluck(OwnershipTransfer::photo_id)
        .await?;
    let listed_ids = Auction::query()
        .filter(Auction::photo_id.is_in(&page_ids))
        .filter(Auction::status.is_in([AuctionStatus::Scheduled, AuctionStatus::Live]))
        .pluck(Auction::photo_id)
        .await?;
    let deletable_ids = photos
        .items()
        .iter()
        .filter(|photo| {
            photo.uploaded_by_id == Some(user.id) && !sold_ids.contains(&photo.id) && !listed_ids.contains(&photo.id)
        })
        .map(|photo| photo.id)
        .collect::<Vec<_>>();
    let config = laravel::config();
    let quality = config.section::<GalleryQuality>();

    Ok(inertia::render(
        "Studio/Photos",
        props! { photos, deletable_ids, viewer_id => user.id, min_upload_side => quality.min_upload_longest_side },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<UploadPhoto>) -> laravel::Result<Redirect> {
    let bytes = input.photo.bytes().await?;
    let tags = input
        .tags
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .take(8)
        .map(str::to_owned)
        .collect::<Vec<_>>();

    uploads::store(uploads::NewUpload {
        user: &user,
        bytes: &bytes,
        title: &input.title,
        description: input.description,
        tags,
    })
    .await?;

    inertia::flash(
        "toast",
        "Photograph uploaded. You can exhibit, auction, or license it for merchandise.",
    )?;

    Ok(Redirect::to("/studio/photos"))
}

pub async fn destroy(user: Authenticated<User>, photo: Photo) -> laravel::Result<Redirect> {
    let owner_id = ownership::owner_id(photo.id).await?;

    laravel::abort_unless(owner_id == Some(user.id) || user.is_admin, 404)?;

    if !user.is_admin && photo.uploaded_by_id != Some(user.id) {
        return Err(laravel::validation::InvalidInput::new()
            .with(
                "photo",
                "This work was acquired from another member. It stays in the archive so its provenance remains intact.",
            )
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
                "This work has sale history and cannot be deleted. Resell or keep it in your inventory.",
            )
            .into());
    }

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

    actions::photos::delete_photo(photo).await?;

    inertia::flash("toast", "Photograph deleted.")?;

    Ok(Redirect::to("/studio/photos"))
}
