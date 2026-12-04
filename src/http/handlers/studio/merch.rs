use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{MerchRoyalty, Photo, PhotoOwnership, RoyaltyStatus, User};

#[derive(Serialize)]
struct MerchStats {
    photos: u64,
    enabled: u64,
    pending_cents: i64,
    credited_cents: i64,
    currency: String,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Merchandise licensing"));

    let owned_ids = PhotoOwnership::query()
        .filter(PhotoOwnership::owner_id.eq(user.id))
        .pluck(PhotoOwnership::photo_id)
        .await?;
    let photos = Photo::query()
        .filter(Photo::id.is_in(&owned_ids))
        .order_by(Photo::created_at.desc())
        .paginate(24)
        .await?
        .with_query_string();
    let enabled = Photo::query()
        .filter(Photo::id.is_in(&owned_ids))
        .filter(Photo::merch_enabled.eq(true))
        .count()
        .await?;
    let currency = laravel::config()
        .section::<crate::config::Money>()
        .base_currency()
        .to_owned();
    let pending_cents = MerchRoyalty::query()
        .filter(MerchRoyalty::owner_id.eq(user.id))
        .filter(MerchRoyalty::status.eq(RoyaltyStatus::Pending))
        .sum(MerchRoyalty::amount_cents)
        .await?
        .unwrap_or(0);
    let credited_cents = MerchRoyalty::query()
        .filter(MerchRoyalty::owner_id.eq(user.id))
        .filter(MerchRoyalty::status.eq(RoyaltyStatus::Credited))
        .sum(MerchRoyalty::amount_cents)
        .await?
        .unwrap_or(0);
    let stats = MerchStats {
        photos: photos.total(),
        enabled,
        pending_cents,
        credited_cents,
        currency,
    };

    Ok(inertia::render(
        "Studio/Merch",
        props! {
            photos,
            stats,
            money => crate::services::money::settings(),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateLicensing {
    #[serde(default)]
    pub enabled: bool,
    #[validate(required, min_value(0), max_value(60))]
    pub royalty_percent: i32,
    #[validate(max_length(500))]
    pub note: Option<String>,
}

pub async fn update(
    photo: Photo,
    user: Authenticated<User>,
    Valid(input): Valid<UpdateLicensing>,
) -> laravel::Result<Redirect> {
    let owner_id = PhotoOwnership::query()
        .filter(PhotoOwnership::photo_id.eq(photo.id))
        .value(PhotoOwnership::owner_id)
        .await?;

    laravel::abort_unless(user.is_admin || owner_id == Some(user.id), 404)?;

    let mut photo = photo;
    update!(photo {
        merch_enabled: input.enabled,
        merch_royalty_percent: input.royalty_percent,
        merch_note: input
            .note
            .as_deref()
            .map(str::trim)
            .filter(|note| !note.is_empty())
            .map(str::to_owned),
    })
    .await?;

    inertia::flash("toast", "Merchandise settings updated.")?;

    Ok(Redirect::back())
}
