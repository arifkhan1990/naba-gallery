use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[model]
pub struct Wallet {
    pub id: i64,
    pub user_id: i64,
    #[default]
    pub currency: String,
    #[default]
    pub balance_cents: i64,
    #[default]
    pub held_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub transactions: HasMany<WalletTransaction>,
}

impl Wallet {
    pub fn available_cents(&self) -> i64 {
        (self.balance_cents - self.held_cents).max(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WalletTransactionKind {
    TopUp,
    AdminAdjustment,
    BidHold,
    BidRelease,
    SaleCapture,
    SaleCredit,
    MerchOrderPayment,
    MerchOrderRefund,
    MerchRoyalty,
    MerchRoyaltyReversal,
    WithdrawalRequested,
    WithdrawalRefunded,
    WithdrawalPaid,
}

#[model]
pub struct WalletTransaction {
    pub id: i64,
    pub wallet_id: i64,
    pub user_id: i64,
    pub kind: WalletTransactionKind,
    #[default]
    pub currency: String,
    #[default]
    pub amount_cents: i64,
    #[default]
    pub held_delta_cents: i64,
    pub balance_after: i64,
    pub held_after: i64,
    pub reference_type: Option<String>,
    pub reference_id: Option<i64>,
    pub memo: Option<String>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub wallet: BelongsTo<Wallet>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Wallet)]
pub struct WalletFactory;

impl WalletFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Wallet> {
        create!(Wallet {
            user: User::factory(),
            currency: "BDT",
            balance_cents: 0_i64,
            held_cents: 0_i64,
        })
    }
}
