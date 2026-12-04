use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{MerchOrder, MerchOrderItem, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MerchReturnKind {
    Refund,
    Replacement,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MerchReturnStatus {
    Requested,
    Approved,
    Rejected,
    Completed,
}

impl MerchReturnStatus {
    pub fn label(self) -> &'static str {
        match self {
            MerchReturnStatus::Requested => "Requested",
            MerchReturnStatus::Approved => "Approved",
            MerchReturnStatus::Rejected => "Rejected",
            MerchReturnStatus::Completed => "Completed",
        }
    }
}

#[model]
pub struct MerchReturn {
    pub id: i64,
    pub order_id: i64,
    pub order_item_id: Option<i64>,
    pub user_id: i64,
    pub kind: MerchReturnKind,
    #[default]
    pub status: MerchReturnStatus,
    pub reason: String,
    pub evidence: Option<String>,
    pub admin_note: Option<String>,
    pub replacement_order_id: Option<i64>,
    pub requested_at: Timestamp,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub order: BelongsTo<MerchOrder>,
    #[belongs_to]
    pub order_item: BelongsTo<Option<MerchOrderItem>>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub replacement_order: BelongsTo<Option<MerchOrder>>,
}

#[factory(MerchReturn)]
pub struct MerchReturnFactory;

impl MerchReturnFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<MerchReturn> {
        create!(MerchReturn {
            order: MerchOrder::factory(),
            order_item_id: None::<i64>,
            user: User::factory(),
            kind: MerchReturnKind::Refund,
            status: MerchReturnStatus::Requested,
            reason: fake.paragraph(),
            evidence: None::<String>,
            admin_note: None::<String>,
            replacement_order_id: None::<i64>,
            requested_at: laravel::now(),
            resolved_at: None::<Timestamp>,
        })
    }
}
