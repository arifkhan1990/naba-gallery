use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::{
    Auction, AuctionStatus, Collection, Favorite, ImportRun, OwnershipTransfer, PayoutRequest, PayoutStatus, Photo,
};

#[derive(Serialize)]
struct Stats {
    photos: u64,
    imports: u64,
    favorites: u64,
    collections: u64,
    views: i64,
    downloads: i64,
    fees_cents: i64,
    pending_payouts: u64,
    active_auctions: u64,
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
        fees_cents: OwnershipTransfer::query()
            .sum(OwnershipTransfer::fee_cents)
            .await?
            .unwrap_or(0),
        pending_payouts: PayoutRequest::query()
            .filter(PayoutRequest::status.eq(PayoutStatus::Pending))
            .count()
            .await?,
        active_auctions: Auction::query()
            .filter(Auction::status.is_in([AuctionStatus::Scheduled, AuctionStatus::Live]))
            .count()
            .await?,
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
