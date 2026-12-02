use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Auction, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BidStatus {
    Active,
    Outbid,
    Won,
    Lost,
    Void,
}

#[model]
pub struct Bid {
    pub id: i64,
    pub auction_id: i64,
    pub user_id: i64,
    pub amount_cents: i64,
    #[default]
    pub status: BidStatus,
    pub created_at: Timestamp,

    #[belongs_to]
    pub auction: BelongsTo<Auction>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Bid)]
pub struct BidFactory;

impl BidFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Bid> {
        create!(Bid {
            auction: Auction::factory(),
            user: User::factory(),
            amount_cents: 10_000_i64,
        })
    }
}
