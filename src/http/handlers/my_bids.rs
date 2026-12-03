use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::actions::auctions::{self, AuctionSummary};
use crate::models::{Auction, AuctionStatus, Bid, User};

#[derive(Serialize)]
struct BidRow {
    id: i64,
    auction_id: i64,
    photo_id: i64,
    photo_slug: String,
    title: String,
    author: String,
    storage_path: String,
    currency: String,
    auction_status: AuctionStatus,
    state: String,
    my_bid_cents: i64,
    current_bid_cents: Option<i64>,
    minimum_bid_cents: i64,
    bid_count: u64,
    bidder_count: u64,
    starts_at: laravel::time::Timestamp,
    ends_at: laravel::time::Timestamp,
    seller_name: String,
}

#[derive(Serialize)]
struct BidCounts {
    outbid: u64,
    winning: u64,
    won: u64,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    head::merge(
        Head::new()
            .title("My bids")
            .description("Every auction you have bid on, with your current standing."),
    );

    let bids = Bid::query()
        .filter(Bid::user_id.eq(user.id))
        .order_by(Bid::created_at.desc())
        .limit(200)
        .get()
        .await?;
    let mut latest = HashMap::new();

    for bid in bids {
        latest.entry(bid.auction_id).or_insert(bid);
    }

    let auction_ids = latest.keys().copied().collect::<Vec<_>>();
    let summaries = auctions::summaries(&auction_ids, Some(user.id)).await?;
    let now = laravel::now().timestamp();
    let auctions = if auction_ids.is_empty() {
        Vec::new()
    } else {
        Auction::query()
            .filter(Auction::id.is_in(&auction_ids))
            .with((Auction::photo, Auction::seller))
            .get()
            .await?
    };

    let mut rows = auctions
        .into_iter()
        .filter_map(|auction| {
            let bid = latest.remove(&auction.id)?;
            let summary = summaries.get(&auction.id)?;
            let state = bid_state(&auction, summary, user.id, now);

            Some(BidRow {
                id: bid.id,
                auction_id: auction.id,
                photo_id: auction.photo_id,
                photo_slug: auction.photo.slug.clone(),
                title: auction.photo.title.clone(),
                author: auction.photo.author.clone(),
                storage_path: auction.photo.storage_path.clone(),
                currency: auction.currency.clone(),
                auction_status: auction.status,
                state: state.to_owned(),
                my_bid_cents: bid.amount_cents,
                current_bid_cents: auction.current_bid_cents,
                minimum_bid_cents: summary.minimum_bid_cents,
                bid_count: summary.bid_count,
                bidder_count: summary.bidder_count,
                starts_at: auction.starts_at,
                ends_at: auction.ends_at,
                seller_name: auction.seller.name.clone(),
            })
        })
        .collect::<Vec<_>>();

    rows.sort_by_key(|row| (state_rank(&row.state), row.ends_at.as_second()));

    let counts = BidCounts {
        outbid: rows.iter().filter(|row| row.state == "outbid").count() as u64,
        winning: rows
            .iter()
            .filter(|row| matches!(row.state.as_str(), "winning" | "leading"))
            .count() as u64,
        won: rows.iter().filter(|row| row.state == "won").count() as u64,
    };

    Ok(inertia::render(
        "Bids/Index",
        props! {
            rows,
            counts,
        },
    ))
}

fn bid_state(
    auction: &Auction,
    summary: &AuctionSummary,
    viewer_id: i64,
    now: laravel::time::Timestamp,
) -> &'static str {
    match auction.status {
        AuctionStatus::Settled => {
            if auction.winner_id == Some(viewer_id) {
                "won"
            } else {
                "lost"
            }
        }
        AuctionStatus::Ended => {
            if auction.winner_id == Some(viewer_id) {
                "won"
            } else {
                "lost"
            }
        }
        AuctionStatus::Cancelled => "void",
        AuctionStatus::Scheduled | AuctionStatus::Live => {
            if auction.ends_at <= now {
                if summary.viewer_is_highest { "leading" } else { "outbid" }
            } else if summary.viewer_is_highest {
                "winning"
            } else {
                "outbid"
            }
        }
    }
}

fn state_rank(state: &str) -> u8 {
    match state {
        "winning" => 0,
        "outbid" => 1,
        "leading" => 2,
        "won" => 3,
        "lost" => 4,
        _ => 5,
    }
}
