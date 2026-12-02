use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::actions::wallets;
use crate::models::{
    Auction, AuctionStatus, Bid, Collection, Exhibition, ExhibitionMember, ExhibitionMemberStatus, Photo,
    PhotoOwnership, User, WalletTransaction,
};

#[derive(Serialize)]
struct Stats {
    photos: u64,
    collections: u64,
    exhibitions: u64,
    co_exhibitions: u64,
    bids: u64,
}

#[derive(Serialize)]
struct AuctionCard {
    id: i64,
    photo_id: i64,
    title: String,
    storage_path: String,
    status: AuctionStatus,
    ends_at: laravel::time::Timestamp,
    current_bid_cents: Option<i64>,
    currency: String,
}

#[derive(Serialize)]
struct InvitationCard {
    id: i64,
    exhibition_id: i64,
    exhibition_title: String,
    exhibition_slug: String,
    invite_token: Option<String>,
    invited_identifier: Option<String>,
    created_at: laravel::time::Timestamp,
}

#[derive(Serialize)]
struct WalletSummary {
    balance_cents: i64,
    held_cents: i64,
    available_cents: i64,
    currency: String,
}

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Studio"));

    let wallet = wallets::ensure(user.id).await?;

    let owned_ids = PhotoOwnership::query()
        .filter(PhotoOwnership::owner_id.eq(user.id))
        .pluck(PhotoOwnership::photo_id)
        .await?;

    let stats = Stats {
        photos: owned_ids.len() as u64,
        collections: Collection::query()
            .filter(Collection::user_id.eq(user.id))
            .count()
            .await?,
        exhibitions: Exhibition::query()
            .filter(Exhibition::user_id.eq(user.id))
            .count()
            .await?,
        co_exhibitions: ExhibitionMember::query()
            .filter(ExhibitionMember::user_id.eq(user.id))
            .filter(ExhibitionMember::status.eq(ExhibitionMemberStatus::Active))
            .filter(ExhibitionMember::role.ne(crate::models::ExhibitionRole::Host))
            .count()
            .await?,
        bids: Bid::query().filter(Bid::user_id.eq(user.id)).count().await?,
    };

    let photos = Photo::query()
        .filter(Photo::id.is_in(&owned_ids))
        .order_by(Photo::created_at.desc())
        .limit(6)
        .get()
        .await?;

    let auctions = Auction::query()
        .filter(Auction::seller_id.eq(user.id))
        .filter(Auction::status.is_in([AuctionStatus::Scheduled, AuctionStatus::Live]))
        .with(Auction::photo)
        .order_by(Auction::ends_at)
        .limit(6)
        .get()
        .await?
        .into_iter()
        .map(|auction| AuctionCard {
            id: auction.id,
            photo_id: auction.photo_id,
            title: auction.photo.title.clone(),
            storage_path: auction.photo.storage_path.clone(),
            status: auction.status,
            ends_at: auction.ends_at,
            current_bid_cents: auction.current_bid_cents,
            currency: auction.currency,
        })
        .collect::<Vec<_>>();

    let mut invitation_filter = ExhibitionMember::user_id.eq(user.id);

    if let Some(email) = user.email.clone() {
        invitation_filter |= ExhibitionMember::invited_identifier.eq(email);
    }

    if let Some(phone) = user.phone.clone() {
        invitation_filter |= ExhibitionMember::invited_identifier.eq(phone);
    }

    let invitations = ExhibitionMember::query()
        .filter(ExhibitionMember::status.eq(ExhibitionMemberStatus::Invited))
        .filter(invitation_filter)
        .with(ExhibitionMember::exhibition)
        .order_by(ExhibitionMember::created_at.desc())
        .limit(5)
        .get()
        .await?
        .into_iter()
        .map(|member| InvitationCard {
            id: member.id,
            exhibition_id: member.exhibition.id,
            exhibition_title: member.exhibition.title.clone(),
            exhibition_slug: member.exhibition.slug.clone(),
            invite_token: member.invite_token,
            invited_identifier: member.invited_identifier,
            created_at: member.created_at,
        })
        .collect::<Vec<_>>();

    let transactions = WalletTransaction::query()
        .filter(WalletTransaction::user_id.eq(user.id))
        .order_by(WalletTransaction::created_at.desc())
        .limit(8)
        .get()
        .await?;

    let wallet_summary = WalletSummary {
        balance_cents: wallet.balance_cents,
        held_cents: wallet.held_cents,
        available_cents: wallet.available_cents(),
        currency: wallet.currency,
    };

    Ok(inertia::render(
        "Studio/Dashboard",
        props! {
            stats,
            wallet => wallet_summary,
            photos,
            auctions,
            invitations,
            transactions,
            money => crate::services::money::settings(),
        },
    ))
}
