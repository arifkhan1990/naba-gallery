use laravel::auth::Auth;
use laravel::head::schema::Thing;
use laravel::head::{self, Head, OgImage, OgType, TwitterImage};
use laravel::inertia::{self, Page, props};
use laravel::storage::FileResponse;
use laravel::url;

use crate::actions;
use crate::models::{Auction, AuctionStatus, Photo, PhotoEvent, PhotoOwnership, User};
use crate::services::storage as gallery_storage;

pub async fn show(photo: Photo, auth: Auth<User>) -> laravel::Result<Page> {
    actions::photos::increment_views(&photo).await?;

    let photo = Photo::query().with(Photo::tags).find_or_fail(photo.id).await?;
    let viewer = auth.user().await?;
    let ownership = PhotoOwnership::query()
        .filter(PhotoOwnership::photo_id.eq(photo.id))
        .with(PhotoOwnership::owner)
        .first()
        .await?;
    let owner = ownership.as_ref().map(|ownership| (*ownership.owner).clone());
    let viewer_is_owner = match (&viewer, &owner) {
        (Some(viewer), Some(owner)) => viewer.id == owner.id || viewer.is_admin,
        _ => false,
    };
    let provenance = PhotoEvent::query()
        .filter(PhotoEvent::photo_id.eq(photo.id))
        .order_by(PhotoEvent::created_at.desc())
        .limit(30)
        .get()
        .await?;
    let active_auction = Auction::query()
        .filter(Auction::photo_id.eq(photo.id))
        .filter(Auction::status.is_in([AuctionStatus::Scheduled, AuctionStatus::Live]))
        .first()
        .await?;
    let active_auction = match active_auction {
        Some(auction) => crate::actions::auctions::summaries(&[auction.id], viewer.as_ref().map(|user| user.id))
            .await?
            .remove(&auction.id),
        None => None,
    };

    let description = photo.description.clone().unwrap_or_else(|| match photo.source {
        crate::models::PhotoSource::Upload => {
            format!("A member photograph by {}.", photo.author)
        }
        _ => format!("An openly licensed photograph from {}.", photo.source.label()),
    });

    head::merge(
        Head::new()
            .title(&photo.title)
            .description(&description)
            .og_type(OgType::Article)
            .og_image(
                OgImage::new(url::to(&gallery_storage::public_image_url(
                    &photo.storage_path,
                    "large.jpg",
                )))
                .alt(&photo.title),
            )
            .twitter_image(
                TwitterImage::new(url::to(&gallery_storage::public_image_url(
                    &photo.storage_path,
                    "large.jpg",
                )))
                .alt(&photo.title),
            )
            .schema(
                Thing::new("ImageObject")
                    .set("name", &photo.title)
                    .set("description", &description)
                    .set(
                        "contentUrl",
                        url::to(&gallery_storage::public_image_url(&photo.storage_path, "large.jpg")),
                    )
                    .set(
                        "thumbnailUrl",
                        url::to(&gallery_storage::public_image_url(&photo.storage_path, "thumb.jpg")),
                    )
                    .set("author", Thing::new("Person").set("name", &photo.author)),
            ),
    );

    let related = related_photos(&photo).await?;

    Ok(inertia::render(
        "Gallery/Show",
        props! {
            photo,
            related,
            description,
            ownership,
            owner,
            provenance,
            active_auction,
            viewer_is_owner,
        },
    ))
}

pub async fn download(photo: Photo, auth: Auth<User>) -> laravel::Result<FileResponse> {
    let ownership = PhotoOwnership::query()
        .filter(PhotoOwnership::photo_id.eq(photo.id))
        .first()
        .await?;

    if ownership.is_some() {
        let user = auth.user().await?;

        laravel::abort_unless(
            user.as_ref()
                .is_some_and(|user| user.is_admin || Some(user.id) == ownership.as_ref().map(|o| o.owner_id)),
            403,
        )?;
    }

    actions::photos::increment_downloads(&photo).await?;

    let path = format!("{}/original.{}", photo.storage_path, photo.original_extension);
    let disk = if ownership.is_some() {
        let originals = gallery_storage::originals_disk()?;

        if originals.exists(&path).await? {
            originals
        } else {
            gallery_storage::disk()?
        }
    } else {
        gallery_storage::disk()?
    };

    Ok(disk
        .download(&path)?
        .name(format!("{}.{}", photo.slug, photo.original_extension)))
}

async fn related_photos(photo: &Photo) -> laravel::Result<Vec<Photo>> {
    let mut related = Photo::query()
        .filter(Photo::id.ne(photo.id))
        .filter(Photo::color.eq(photo.color))
        .order_by(Photo::favorites_count.desc())
        .order_by(Photo::created_at.desc())
        .limit(8)
        .get()
        .await?;

    if related.len() < 4 {
        let exclude = std::iter::once(photo.id)
            .chain(related.iter().map(|photo| photo.id))
            .collect::<Vec<_>>();

        let more = Photo::query()
            .filter(Photo::id.is_not_in(exclude))
            .latest(Photo::created_at)
            .limit((8 - related.len()) as u64)
            .get()
            .await?;

        related.extend(more);
    }

    Ok(related)
}
