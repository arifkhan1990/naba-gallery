use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PayoutStatus {
    Pending,
    Paid,
    Rejected,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PayoutMethod {
    Bkash,
    Nagad,
    Bank,
}

#[model]
pub struct PayoutRequest {
    pub id: i64,
    pub user_id: i64,
    #[default]
    pub currency: String,
    pub amount_cents: i64,
    pub method: PayoutMethod,
    pub destination: String,
    #[default]
    pub status: PayoutStatus,
    pub admin_note: Option<String>,
    pub admin_reference: Option<String>,
    pub requested_at: Timestamp,
    pub processed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(PayoutRequest)]
pub struct PayoutRequestFactory;

impl PayoutRequestFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<PayoutRequest> {
        create!(PayoutRequest {
            user: User::factory(),
            amount_cents: 50_000_i64,
            method: PayoutMethod::Bkash,
            destination: "+8801700000000",
            requested_at: laravel::now(),
        })
    }
}
