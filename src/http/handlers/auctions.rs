use laravel::auth::{Auth, Authenticated};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::{auctions as auction_actions, wallets};
use crate::models::{
    Auction, AuctionStatus, Bid, BidStatus, Exhibition, ExhibitionMember, ExhibitionMemberStatus, Photo,
    PhotoOwnership, User,
};

#[laravel::query]
#[derive(Clone, Default, Serialize)]
pub struct AuctionDraft {
    pub photo_id: Option<i64>,
    pub exhibition_id: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewAuctionForm {
    #[validate(required, min_value(1))]
    pub photo_id: i64,
    pub exhibition_id: Option<i64>,
    #[validate(required, min_value(1))]
    pub starting_bid: i64,
    pub reserve_price: Option<i64>,
    #[validate(required, min_value(1))]
    pub min_increment: i64,
    pub buyout_price: Option<i64>,
    #[validate(required, min_value(1), max_value(720))]
    pub duration_hours: i64,
    #[validate(max_length(40))]
    pub starts_at: Option<String>,
}

pub async fn create(user: Authenticated<User>, Query(draft): Query<AuctionDraft>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Start an auction"));

    let open_ids = Auction::query()
        .filter(Auction::status.is_in([AuctionStatus::Scheduled, AuctionStatus::Live]))
        .pluck(Auction::photo_id)
        .await?;

    let photos = PhotoOwnership::query()
        .filter(PhotoOwnership::owner_id.eq(user.id))
        .with(PhotoOwnership::photo)
        .get()
        .await?
        .into_iter()
        .map(|ownership| (*ownership.photo).clone())
        .filter(|photo| !open_ids.contains(&photo.id))
        .collect::<Vec<_>>();

    let exhibitions = ExhibitionMember::query()
        .filter(ExhibitionMember::user_id.eq(user.id))
        .filter(ExhibitionMember::status.eq(ExhibitionMemberStatus::Active))
        .with(ExhibitionMember::exhibition)
        .get()
        .await?
        .into_iter()
        .map(|membership| (*membership.exhibition).clone())
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Auctions/Create",
        props! {
            photos,
            exhibitions,
            draft,
            money => crate::services::money::settings(),
        },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewAuctionForm>) -> laravel::Result<Redirect> {
    let now = laravel::now().timestamp();
    let starts_at = parse_datetime(input.starts_at.as_deref())?.unwrap_or(now);

    if starts_at < now.minus(60.seconds()) {
        return Err(laravel::validation::InvalidInput::new()
            .with("starts_at", "The start time cannot be in the past.")
            .into());
    }

    let ends_at = starts_at.plus(input.duration_hours.hours());

    if ends_at <= starts_at {
        invalid!(duration_hours => "Choose an auction length of at least one hour.");
    }

    if let Some(reserve) = input.reserve_price
        && reserve < input.starting_bid
    {
        invalid!(reserve_price => "The reserve price cannot be lower than the starting bid.");
    }

    if let Some(buyout) = input.buyout_price
        && buyout <= input.starting_bid
    {
        invalid!(buyout_price => "The buyout price must be higher than the starting bid.");
    }

    if let (Some(reserve), Some(buyout)) = (input.reserve_price, input.buyout_price)
        && buyout < reserve
    {
        invalid!(buyout_price => "The buyout price cannot be lower than the reserve price.");
    }

    let starting_bid_cents = cents(input.starting_bid, "starting_bid")?;
    let reserve_price_cents = input
        .reserve_price
        .map(|reserve| cents(reserve, "reserve_price"))
        .transpose()?;
    let min_increment_cents = cents(input.min_increment, "min_increment")?;
    let buyout_price_cents = input
        .buyout_price
        .map(|buyout| cents(buyout, "buyout_price"))
        .transpose()?;

    let auction = auction_actions::create(auction_actions::NewAuction {
        seller: &user,
        photo_id: input.photo_id,
        exhibition_id: input.exhibition_id,
        starting_bid_cents,
        reserve_price_cents,
        min_increment_cents,
        buyout_price_cents,
        starts_at,
        ends_at,
    })
    .await?;

    inertia::flash("toast", "Auction scheduled.")?;

    Ok(Redirect::to(format!("/auctions/{}", auction.id)))
}

pub async fn show(auction: Auction, auth: Auth<User>) -> laravel::Result<Page> {
    let photo = Photo::query().with(Photo::tags).find_or_fail(auction.photo_id).await?;
    let seller = User::find_or_fail(auction.seller_id).await?;
    let exhibition = match auction.exhibition_id {
        Some(exhibition_id) => Exhibition::find(exhibition_id).await?,
        None => None,
    };

    let bids = Bid::query()
        .filter(Bid::auction_id.eq(auction.id))
        .with(Bid::user)
        .order_by(Bid::amount_cents.desc())
        .order_by(Bid::created_at.desc())
        .limit(50)
        .get()
        .await?;

    let viewer = auth.user().await?;
    let summary = crate::actions::auctions::summaries(&[auction.id], viewer.as_ref().map(|user| user.id))
        .await?
        .remove(&auction.id);
    let is_seller = viewer.as_ref().is_some_and(|user| user.id == auction.seller_id);
    let is_winner = viewer.as_ref().is_some_and(|user| auction.winner_id == Some(user.id));
    let can_bid = viewer
        .as_ref()
        .is_some_and(|user| user.id != auction.seller_id && auction.is_bidding_open());

    let wallet = match &viewer {
        Some(user) => Some(wallets::ensure(user.id).await?),
        None => None,
    };
    let available_cents = wallet.as_ref().map(|wallet| wallet.available_cents());
    let viewer_hold_cents = match &viewer {
        Some(user) => Bid::query()
            .filter(Bid::auction_id.eq(auction.id))
            .filter(Bid::user_id.eq(user.id))
            .filter(Bid::status.eq(BidStatus::Active))
            .value(Bid::amount_cents)
            .await?
            .unwrap_or(0),
        None => 0,
    };
    let minimum_bid_cents = auction.minimum_bid_cents();

    head::merge(
        Head::new()
            .title(format!("Auction · {}", photo.title))
            .description(format!("Bid on “{}” in a timed auction.", photo.title)),
    );

    Ok(inertia::render(
        "Auctions/Show",
        props! {
            auction,
            summary,
            photo,
            seller,
            exhibition,
            bids,
            viewer => viewer.as_ref().map(|user| user.id),
            is_seller,
            is_winner,
            can_bid,
            available_cents,
            viewer_hold_cents,
            minimum_bid_cents,
            money => crate::services::money::settings(),
        },
    ))
}

pub async fn destroy(auction: Auction, user: Authenticated<User>) -> laravel::Result<Redirect> {
    auction_actions::cancel(auction.id, &user).await?;

    inertia::flash("toast", "Auction cancelled.")?;

    Ok(Redirect::to("/studio"))
}

fn cents(amount: i64, field: &str) -> laravel::Result<i64> {
    amount.checked_mul(100).ok_or_else(|| {
        laravel::validation::InvalidInput::new()
            .with(field, "That amount is too large.")
            .into()
    })
}

fn parse_datetime(value: Option<&str>) -> laravel::Result<Option<laravel::time::Timestamp>> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    let normalized = if value.ends_with('Z') || value.contains('+') {
        value.to_owned()
    } else if value.len() == 16 {
        format!("{value}:00Z")
    } else {
        format!("{value}Z")
    };

    normalized.parse::<laravel::time::Timestamp>().map(Some).map_err(|_| {
        laravel::validation::InvalidInput::new()
            .with("starts_at", "Enter a valid start date and time.")
            .into()
    })
}
