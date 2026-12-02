use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Bid, Exhibition, Photo, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AuctionStatus {
    Scheduled,
    Live,
    Ended,
    Settled,
    Cancelled,
}

#[model]
pub struct Auction {
    pub id: i64,
    pub photo_id: i64,
    pub exhibition_id: Option<i64>,
    pub seller_id: i64,
    pub status: AuctionStatus,
    #[default]
    pub currency: String,
    pub starting_bid_cents: i64,
    pub reserve_price_cents: Option<i64>,
    pub min_increment_cents: i64,
    pub buyout_price_cents: Option<i64>,
    #[default]
    pub fee_percent: i32,
    #[default]
    pub anti_snipe_seconds: i32,
    #[default]
    pub extension_count: i32,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub original_ends_at: Timestamp,
    pub current_bid_cents: Option<i64>,
    pub highest_bid_id: Option<i64>,
    pub winner_id: Option<i64>,
    pub settled_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub photo: BelongsTo<Photo>,
    #[belongs_to]
    pub exhibition: BelongsTo<Option<Exhibition>>,
    #[belongs_to]
    pub seller: BelongsTo<User>,
    #[belongs_to]
    pub highest_bid: BelongsTo<Option<Bid>>,
    #[belongs_to]
    pub winner: BelongsTo<Option<User>>,
    #[has_many]
    pub bids: HasMany<Bid>,
}

impl Auction {
    pub fn is_scheduled(&self) -> bool {
        matches!(self.status, AuctionStatus::Scheduled)
    }

    pub fn is_live(&self) -> bool {
        matches!(self.status, AuctionStatus::Live)
    }

    pub fn is_open(&self) -> bool {
        matches!(self.status, AuctionStatus::Scheduled | AuctionStatus::Live)
    }

    pub fn is_settled(&self) -> bool {
        matches!(self.status, AuctionStatus::Settled)
    }

    pub fn is_bidding_open(&self) -> bool {
        self.is_open() && self.starts_at <= laravel::now().timestamp() && self.ends_at > laravel::now().timestamp()
    }

    pub fn is_finished(&self) -> bool {
        self.is_open() && self.ends_at <= laravel::now().timestamp()
    }

    pub fn minimum_bid_cents(&self) -> i64 {
        match self.current_bid_cents {
            Some(current) => current.saturating_add(self.min_increment_cents),
            None => self.starting_bid_cents,
        }
    }

    pub fn has_reserve_been_met(&self) -> bool {
        match (self.reserve_price_cents, self.current_bid_cents) {
            (None, _) => true,
            (Some(reserve), Some(bid)) => bid >= reserve,
            (Some(_), None) => false,
        }
    }
}

pub struct AuctionPolicy;

#[policy]
impl AuctionPolicy {
    pub fn cancel(user: &User, auction: &Auction) -> bool {
        user.id == auction.seller_id && auction.is_open() && auction.ends_at > laravel::now().timestamp()
    }

    pub fn bid(user: &User, auction: &Auction) -> bool {
        user.id != auction.seller_id && auction.is_bidding_open()
    }
}

#[factory(Auction)]
pub struct AuctionFactory;

impl AuctionFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Auction> {
        let starts_at = laravel::now();

        create!(Auction {
            photo: Photo::factory(),
            exhibition_id: None::<i64>,
            seller: User::factory(),
            status: AuctionStatus::Live,
            starting_bid_cents: 10_000_i64,
            reserve_price_cents: None::<i64>,
            min_increment_cents: 1_000_i64,
            buyout_price_cents: None::<i64>,
            starts_at,
            ends_at: laravel::now().plus(1.hour()).timestamp(),
            original_ends_at: laravel::now().plus(1.hour()).timestamp(),
            current_bid_cents: None::<i64>,
            highest_bid_id: None::<i64>,
            winner_id: None::<i64>,
            settled_at: None::<Timestamp>,
            cancelled_at: None::<Timestamp>,
        })
    }
}
