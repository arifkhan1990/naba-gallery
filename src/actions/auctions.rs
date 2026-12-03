use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::{ownership, wallets};
use crate::models::{
    Auction, AuctionStatus, Bid, BidStatus, ExhibitionItem, ExhibitionMember, ExhibitionMemberStatus, Photo,
    PhotoEventKind, PhotoOwnership, User, WalletTransactionKind,
};
use crate::services::money;

pub struct NewAuction<'a> {
    pub seller: &'a User,
    pub photo_id: i64,
    pub exhibition_id: Option<i64>,
    pub starting_bid_cents: i64,
    pub reserve_price_cents: Option<i64>,
    pub min_increment_cents: i64,
    pub buyout_price_cents: Option<i64>,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
}

pub struct BidOutcome {
    pub auction_id: i64,
    pub amount_cents: i64,
    pub currency: String,
    pub previous_bidder_id: Option<i64>,
    pub previous_amount_cents: Option<i64>,
    pub settled_now: bool,
}

pub enum SettlementOutcome {
    Skipped,
    NoSale {
        auction_id: i64,
        seller_id: i64,
        title: String,
    },
    Sold {
        auction_id: i64,
        seller_id: i64,
        winner_id: i64,
        title: String,
        amount_cents: i64,
        net_cents: i64,
        fee_percent: i32,
        currency: String,
    },
}

pub async fn create(payload: NewAuction<'_>) -> laravel::Result<Auction> {
    let NewAuction {
        seller,
        photo_id,
        exhibition_id,
        starting_bid_cents,
        reserve_price_cents,
        min_increment_cents,
        buyout_price_cents,
        starts_at,
        ends_at,
    } = payload;

    laravel::db::transaction(async |_| {
        let ownership = PhotoOwnership::query()
            .filter(PhotoOwnership::photo_id.eq(photo_id))
            .lock_for_update()
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("This photograph does not have an owner yet."))?;

        if ownership.owner_id != seller.id {
            return Err(invalid(
                "photo_id",
                "Only the current owner can put this photograph up for auction.",
            ));
        }

        let already_listed = Auction::query()
            .filter(Auction::photo_id.eq(photo_id))
            .filter(Auction::status.is_in([AuctionStatus::Scheduled, AuctionStatus::Live]))
            .lock_for_update()
            .exists()
            .await?;

        if already_listed {
            return Err(invalid("photo_id", "This photograph is already in an open auction."));
        }

        if let Some(exhibition_id) = exhibition_id {
            let membership = ExhibitionMember::query()
                .filter(ExhibitionMember::exhibition_id.eq(exhibition_id))
                .filter(ExhibitionMember::user_id.eq(seller.id))
                .filter(ExhibitionMember::status.eq(ExhibitionMemberStatus::Active))
                .exists()
                .await?;
            let item = ExhibitionItem::query()
                .filter(ExhibitionItem::exhibition_id.eq(exhibition_id))
                .filter(ExhibitionItem::photo_id.eq(photo_id))
                .exists()
                .await?;

            if !membership || !item {
                return Err(invalid(
                    "exhibition_id",
                    "Add the photograph to the exhibition before listing it there.",
                ));
            }
        }

        let photo = Photo::find_or_fail(photo_id).await?;
        let config = laravel::config();
        let money_config = config.section::<crate::config::Money>();
        let now = laravel::now().timestamp();

        let auction = create!(Auction {
            photo_id,
            exhibition_id,
            seller_id: seller.id,
            status: if starts_at <= now {
                AuctionStatus::Live
            } else {
                AuctionStatus::Scheduled
            },
            currency: money_config.base_currency(),
            starting_bid_cents,
            reserve_price_cents,
            min_increment_cents,
            buyout_price_cents,
            fee_percent: money_config.platform_fee_percent.clamp(0, 100),
            anti_snipe_seconds: 120,
            extension_count: 0,
            starts_at,
            ends_at,
            original_ends_at: ends_at,
            current_bid_cents: None::<i64>,
            highest_bid_id: None::<i64>,
            winner_id: None::<i64>,
            settled_at: None::<Timestamp>,
            cancelled_at: None::<Timestamp>,
        })
        .await?;

        ownership::record(
            &photo,
            Some(seller),
            PhotoEventKind::AuctionListed,
            format!(
                "Listed for auction from {}",
                money::format_money(starting_bid_cents, money_config.base_currency())
            ),
            Some(serde_json::json!({
                "auction_id": auction.id,
                "starting_bid_cents": starting_bid_cents,
                "ends_at": ends_at,
            })),
        )
        .await?;

        Ok(auction)
    })
    .await
}

pub async fn place_bid(auction_id: i64, bidder: &User, amount_cents: i64) -> laravel::Result<BidOutcome> {
    if amount_cents <= 0 {
        return Err(invalid("amount", "Enter a bid amount."));
    }

    let bidder_id = bidder.id;

    laravel::db::transaction_with_attempts(3, async |_| {
        let mut auction = Auction::query()
            .filter(Auction::id.eq(auction_id))
            .lock_for_update()
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("This auction no longer exists."))?;

        if auction.seller_id == bidder_id {
            return Err(invalid("amount", "You cannot bid on your own auction."));
        }

        let now = laravel::now().timestamp();

        if !auction.is_open() {
            return Err(invalid("amount", "This auction is no longer accepting bids."));
        }

        if auction.starts_at > now {
            return Err(invalid("amount", "This auction has not started yet."));
        }

        if auction.ends_at <= now {
            return Err(invalid("amount", "This auction has already ended."));
        }

        if matches!(auction.status, AuctionStatus::Scheduled) {
            update!(auction {
                status: AuctionStatus::Live
            })
            .await?;
        }

        let minimum = auction.minimum_bid_cents();

        if amount_cents < minimum {
            return Err(invalid(
                "amount",
                format!(
                    "The next bid must be at least {}.",
                    money::format_money(minimum, &auction.currency)
                ),
            ));
        }

        let buyout = auction.buyout_price_cents.filter(|buyout| amount_cents >= *buyout);
        let accepted_amount = buyout.unwrap_or(amount_cents);

        let previous = match auction.highest_bid_id {
            Some(bid_id) => {
                Bid::query()
                    .filter(Bid::id.eq(bid_id))
                    .lock_for_update()
                    .first()
                    .await?
            }
            None => None,
        };
        let previous_bidder_id = previous.as_ref().map(|bid| bid.user_id);
        let previous_amount_cents = previous.as_ref().map(|bid| bid.amount_cents);
        let currency = auction.currency.clone();

        if let Some(mut previous) = previous {
            wallets::release(
                previous.user_id,
                previous.amount_cents,
                Some(("auction", auction.id)),
                Some("Outbid on a photograph".to_owned()),
            )
            .await?;

            update!(previous {
                status: BidStatus::Outbid
            })
            .await?;
        }

        wallets::hold(
            bidder_id,
            accepted_amount,
            Some(("auction", auction.id)),
            Some(format!("Bid hold for {}", auction.photo_id)),
        )
        .await?;

        let bid = create!(Bid {
            auction_id: auction.id,
            user_id: bidder_id,
            amount_cents: accepted_amount,
            status: BidStatus::Active,
        })
        .await?;

        let mut ends_at = auction.ends_at;
        let mut extension_count = auction.extension_count;
        let settled_now = buyout.is_some();

        if !settled_now
            && ends_at
                <= laravel::now()
                    .plus(i64::from(auction.anti_snipe_seconds).seconds())
                    .timestamp()
        {
            ends_at = ends_at.plus(i64::from(auction.anti_snipe_seconds).seconds());
            extension_count += 1;
        }

        if settled_now {
            ends_at = laravel::now().timestamp();
        }

        update!(auction {
            current_bid_cents: Some(accepted_amount),
            highest_bid_id: Some(bid.id),
            status: if settled_now {
                AuctionStatus::Live
            } else {
                auction.status
            },
            ends_at,
            extension_count
        })
        .await?;

        Ok(BidOutcome {
            auction_id: auction.id,
            amount_cents: accepted_amount,
            currency,
            previous_bidder_id,
            previous_amount_cents,
            settled_now,
        })
    })
    .await
}

pub async fn settle_due() -> laravel::Result<usize> {
    let due = Auction::query()
        .filter(Auction::status.is_in([AuctionStatus::Scheduled, AuctionStatus::Live]))
        .filter(Auction::ends_at.le(laravel::now().timestamp()))
        .order_by(Auction::ends_at)
        .limit(50)
        .get()
        .await?;

    let mut settled = 0;

    for auction in due {
        match settle_and_notify(auction.id).await {
            Ok(_) => settled += 1,
            Err(error) => {
                tracing::warn!(auction_id = auction.id, %error, "auction settlement failed");
            }
        }
    }

    Ok(settled)
}

pub async fn settle(auction_id: i64) -> laravel::Result<SettlementOutcome> {
    laravel::db::transaction_with_attempts(3, async |_| {
        let auction = Auction::query()
            .filter(Auction::id.eq(auction_id))
            .lock_for_update()
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("This auction no longer exists."))?;

        if !auction.is_open() || auction.ends_at > laravel::now().timestamp() {
            return Ok(SettlementOutcome::Skipped);
        }

        let photo = Photo::find_or_fail(auction.photo_id).await?;
        let seller = User::find_or_fail(auction.seller_id).await?;

        let Some(highest) = highest_bid(&auction).await? else {
            mark_ended(&auction, &photo, &seller, "Ended without a bid").await?;

            return Ok(SettlementOutcome::NoSale {
                auction_id: auction.id,
                seller_id: seller.id,
                title: photo.title,
            });
        };

        if !auction.has_reserve_been_met() {
            let mut highest = highest;
            update!(highest {
                status: BidStatus::Lost
            })
            .await?;
            wallets::release(
                highest.user_id,
                highest.amount_cents,
                Some(("auction", auction.id)),
                Some("Auction reserve was not met".to_owned()),
            )
            .await?;

            mark_ended(&auction, &photo, &seller, "Ended below the reserve price").await?;

            return Ok(SettlementOutcome::NoSale {
                auction_id: auction.id,
                seller_id: seller.id,
                title: photo.title,
            });
        }

        let winner = User::find_or_fail(highest.user_id).await?;
        let amount = highest.amount_cents;
        let fee = laravel::config()
            .section::<crate::config::Money>()
            .fee_cents(amount, auction.fee_percent);
        let net = amount - fee;

        wallets::capture(
            winner.id,
            amount,
            Some(("auction", auction.id)),
            Some(format!("Won {}", photo.title)),
        )
        .await?;

        wallets::credit(
            seller.id,
            net,
            WalletTransactionKind::SaleCredit,
            Some(("auction", auction.id)),
            Some(format!(
                "Sale of {} ({}% platform fee)",
                photo.title, auction.fee_percent
            )),
        )
        .await?;

        ownership::transfer(ownership::Transfer {
            photo: &photo,
            from: Some(&seller),
            to: &winner,
            kind: crate::models::OwnershipTransferKind::AuctionSale,
            amount_cents: amount,
            fee_cents: fee,
            seller_net_cents: net,
            auction_id: Some(auction.id),
            summary: &format!(
                "Ownership transferred to {} for {}",
                winner.name,
                money::format_money(amount, &auction.currency)
            ),
        })
        .await?;

        let mut highest = highest;
        update!(highest { status: BidStatus::Won }).await?;

        let mut auction = auction;
        update!(auction {
            status: AuctionStatus::Settled,
            winner_id: Some(winner.id),
            settled_at: Some(laravel::now()),
        })
        .await?;

        ownership::record(
            &photo,
            Some(&winner),
            PhotoEventKind::AuctionEnded,
            format!(
                "Auction settled at {} with a {} platform fee",
                money::format_money(amount, &auction.currency),
                money::format_money(fee, &auction.currency)
            ),
            Some(serde_json::json!({
                "auction_id": auction.id,
                "winner_id": winner.id,
                "amount_cents": amount,
                "fee_cents": fee,
                "seller_net_cents": net,
            })),
        )
        .await?;

        Ok(SettlementOutcome::Sold {
            auction_id: auction.id,
            seller_id: seller.id,
            winner_id: winner.id,
            title: photo.title,
            amount_cents: amount,
            net_cents: net,
            fee_percent: auction.fee_percent,
            currency: auction.currency,
        })
    })
    .await
}

pub async fn settle_and_notify(auction_id: i64) -> laravel::Result<SettlementOutcome> {
    let outcome = settle(auction_id).await?;

    if let SettlementOutcome::Sold {
        auction_id,
        seller_id,
        winner_id,
        title,
        amount_cents,
        net_cents,
        fee_percent,
        currency,
    } = &outcome
    {
        let winner = User::find_or_fail(*winner_id).await?;
        let seller = User::find_or_fail(*seller_id).await?;

        crate::notifications::notify_sold(
            &winner,
            &seller,
            *auction_id,
            title.clone(),
            *amount_cents,
            *net_cents,
            *fee_percent,
            currency,
        )
        .await;
    }

    Ok(outcome)
}

pub async fn cancel(auction_id: i64, seller: &User) -> laravel::Result<()> {
    let seller_id = seller.id;

    laravel::db::transaction(async |_| {
        let auction = Auction::query()
            .filter(Auction::id.eq(auction_id))
            .lock_for_update()
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("This auction no longer exists."))?;

        if auction.seller_id != seller_id {
            return Err(laravel::Error::msg("You do not own this auction."));
        }

        if !auction.is_open() {
            return Err(invalid("auction", "Only an open auction can be cancelled."));
        }

        if auction.ends_at <= laravel::now().timestamp() {
            return Err(invalid(
                "auction",
                "This auction has ended and will settle automatically.",
            ));
        }

        if let Some(highest) = highest_bid(&auction).await? {
            wallets::release(
                highest.user_id,
                highest.amount_cents,
                Some(("auction", auction.id)),
                Some("Auction cancelled by the seller".to_owned()),
            )
            .await?;
        }

        update!(Bid::query()
            .filter(Bid::auction_id.eq(auction.id))
            .filter(Bid::status.eq(BidStatus::Active))
        {
            status: BidStatus::Void,
        })
        .await?;

        let mut auction = auction;
        update!(auction {
            status: AuctionStatus::Cancelled,
            cancelled_at: Some(laravel::now()),
        })
        .await?;

        let photo = Photo::find_or_fail(auction.photo_id).await?;

        ownership::record(
            &photo,
            Some(seller),
            PhotoEventKind::AuctionCancelled,
            "Auction cancelled by the seller",
            Some(serde_json::json!({ "auction_id": auction.id })),
        )
        .await?;

        Ok(())
    })
    .await
}

async fn highest_bid(auction: &Auction) -> laravel::Result<Option<Bid>> {
    let Some(bid_id) = auction.highest_bid_id else {
        return Ok(None);
    };

    Bid::query().filter(Bid::id.eq(bid_id)).first().await
}

async fn mark_ended(auction: &Auction, photo: &Photo, actor: &User, summary: &str) -> laravel::Result<()> {
    let mut auction = auction.clone();
    update!(auction {
        status: AuctionStatus::Ended,
        settled_at: Some(laravel::now()),
    })
    .await?;

    ownership::record(
        photo,
        Some(actor),
        PhotoEventKind::AuctionEnded,
        summary,
        Some(serde_json::json!({ "auction_id": auction.id })),
    )
    .await?;

    Ok(())
}

fn invalid(field: &str, message: impl Into<String>) -> laravel::Error {
    laravel::validation::InvalidInput::new().with(field, message).into()
}

#[derive(Clone, Debug, Serialize)]
pub struct AuctionSummary {
    pub id: i64,
    pub photo_id: i64,
    pub seller_id: i64,
    pub status: AuctionStatus,
    pub currency: String,
    pub current_bid_cents: Option<i64>,
    pub starting_bid_cents: i64,
    pub minimum_bid_cents: i64,
    pub buyout_price_cents: Option<i64>,
    pub bid_count: u64,
    pub bidder_count: u64,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub reserve_met: bool,
    pub top_bidder_name: Option<String>,
    pub top_bidder_is_viewer: bool,
    pub viewer_bid_cents: Option<i64>,
    pub viewer_bid_status: Option<BidStatus>,
    pub viewer_is_highest: bool,
    pub viewer_outbid: bool,
    pub viewer_can_bid: bool,
}

#[derive(db::FromRow)]
struct BidderCount {
    auction_id: i64,
    bidders: i64,
}

pub async fn summaries(auction_ids: &[i64], viewer_id: Option<i64>) -> laravel::Result<HashMap<i64, AuctionSummary>> {
    if auction_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let auctions = Auction::query()
        .filter(Auction::id.is_in(auction_ids))
        .with_count(Auction::bids)
        .get()
        .await?;

    let bidder_counts = db::table("bids")
        .filter(col("auction_id").is_in(auction_ids))
        .select(("auction_id", col("user_id").count_distinct().alias("bidders")))
        .group_by(["auction_id"])
        .get::<BidderCount>()
        .await?
        .into_iter()
        .map(|row| (row.auction_id, row.bidders.max(0) as u64))
        .collect::<HashMap<_, _>>();

    let highest_ids = auctions
        .iter()
        .filter_map(|auction| auction.highest_bid_id)
        .collect::<Vec<_>>();
    let highest_bids = if highest_ids.is_empty() {
        Vec::new()
    } else {
        Bid::query()
            .filter(Bid::id.is_in(&highest_ids))
            .with(Bid::user)
            .get()
            .await?
    };
    let highest_bids = highest_bids
        .into_iter()
        .map(|bid| (bid.id, bid))
        .collect::<HashMap<_, _>>();

    let mut viewer_bids = HashMap::new();

    if let Some(viewer_id) = viewer_id {
        let bids = Bid::query()
            .filter(Bid::auction_id.is_in(auction_ids))
            .filter(Bid::user_id.eq(viewer_id))
            .order_by(Bid::amount_cents.desc())
            .get()
            .await?;

        for bid in bids {
            viewer_bids.entry(bid.auction_id).or_insert(bid);
        }
    }

    Ok(auctions
        .into_iter()
        .map(|auction| {
            let highest_bid = auction.highest_bid_id.and_then(|id| highest_bids.get(&id));
            let viewer_bid = viewer_bids.get(&auction.id);
            let top_bidder_is_viewer = highest_bid.is_some_and(|bid| Some(bid.user_id) == viewer_id);
            let viewer_can_bid =
                viewer_id.is_some_and(|viewer_id| viewer_id != auction.seller_id && auction.is_bidding_open());

            let summary = AuctionSummary {
                id: auction.id,
                photo_id: auction.photo_id,
                seller_id: auction.seller_id,
                status: auction.status,
                currency: auction.currency.clone(),
                current_bid_cents: auction.current_bid_cents,
                starting_bid_cents: auction.starting_bid_cents,
                minimum_bid_cents: auction.minimum_bid_cents(),
                buyout_price_cents: auction.buyout_price_cents,
                bid_count: auction.bids.count(),
                bidder_count: bidder_counts.get(&auction.id).copied().unwrap_or(0),
                starts_at: auction.starts_at,
                ends_at: auction.ends_at,
                reserve_met: auction.has_reserve_been_met(),
                top_bidder_name: highest_bid.map(|bid| bid.user.name.clone()),
                top_bidder_is_viewer,
                viewer_bid_cents: viewer_bid.map(|bid| bid.amount_cents),
                viewer_bid_status: viewer_bid.map(|bid| bid.status),
                viewer_is_highest: top_bidder_is_viewer,
                viewer_outbid: viewer_bid.is_some_and(|bid| bid.status == BidStatus::Outbid),
                viewer_can_bid,
            };

            (summary.id, summary)
        })
        .collect())
}
