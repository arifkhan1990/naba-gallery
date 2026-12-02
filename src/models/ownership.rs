use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Photo, User};

#[model]
pub struct PhotoOwnership {
    pub id: i64,
    pub photo_id: i64,
    pub owner_id: i64,
    #[default]
    pub currency: String,
    pub acquired_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub photo: BelongsTo<Photo>,
    #[belongs_to]
    pub owner: BelongsTo<User>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OwnershipTransferKind {
    Upload,
    AuctionSale,
    DirectSale,
    Gift,
}

#[model]
pub struct OwnershipTransfer {
    pub id: i64,
    pub photo_id: i64,
    pub from_user_id: Option<i64>,
    pub to_user_id: i64,
    pub kind: OwnershipTransferKind,
    #[default]
    pub currency: String,
    #[default]
    pub amount_cents: i64,
    #[default]
    pub fee_cents: i64,
    #[default]
    pub seller_net_cents: i64,
    pub auction_id: Option<i64>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub photo: BelongsTo<Photo>,
    #[belongs_to]
    pub from_user: BelongsTo<Option<User>>,
    #[belongs_to]
    pub to_user: BelongsTo<User>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PhotoEventKind {
    Uploaded,
    Exhibited,
    AuctionListed,
    AuctionCancelled,
    AuctionEnded,
    OwnershipTransferred,
}

#[model]
pub struct PhotoEvent {
    pub id: i64,
    pub photo_id: i64,
    pub actor_id: Option<i64>,
    pub actor_name: Option<String>,
    pub kind: PhotoEventKind,
    pub summary: String,
    pub data: Option<serde_json::Value>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub photo: BelongsTo<Photo>,
    #[belongs_to]
    pub actor: BelongsTo<Option<User>>,
}

#[factory(PhotoOwnership)]
pub struct PhotoOwnershipFactory;

impl PhotoOwnershipFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<PhotoOwnership> {
        create!(PhotoOwnership {
            photo: Photo::factory(),
            owner: User::factory(),
            acquired_at: laravel::now(),
        })
    }
}

#[factory(OwnershipTransfer)]
pub struct OwnershipTransferFactory;

impl OwnershipTransferFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<OwnershipTransfer> {
        create!(OwnershipTransfer {
            photo: Photo::factory(),
            from_user_id: None::<i64>,
            to_user: User::factory(),
            kind: OwnershipTransferKind::Upload,
            amount_cents: 0_i64,
            fee_cents: 0_i64,
            seller_net_cents: 0_i64,
            auction_id: None::<i64>,
        })
    }
}

#[factory(PhotoEvent)]
pub struct PhotoEventFactory;

impl PhotoEventFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<PhotoEvent> {
        create!(PhotoEvent {
            photo: Photo::factory(),
            actor_id: None::<i64>,
            actor_name: None::<String>,
            kind: PhotoEventKind::Uploaded,
            summary: "Uploaded to the archive",
            data: None::<serde_json::Value>,
        })
    }
}
