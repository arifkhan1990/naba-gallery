use laravel::db;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{
    DesignTransform, FulfillmentProvider, MerchDesign, MerchMockup, MerchRegion, MerchVariant, MerchVendor, Photo, User,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MerchOrderStatus {
    PendingPayment,
    Paid,
    InProduction,
    Shipped,
    Delivered,
    Cancelled,
    Refunded,
}

impl MerchOrderStatus {
    pub fn label(self) -> &'static str {
        match self {
            MerchOrderStatus::PendingPayment => "Awaiting payment",
            MerchOrderStatus::Paid => "Paid",
            MerchOrderStatus::InProduction => "In production",
            MerchOrderStatus::Shipped => "Shipped",
            MerchOrderStatus::Delivered => "Delivered",
            MerchOrderStatus::Cancelled => "Cancelled",
            MerchOrderStatus::Refunded => "Refunded",
        }
    }

    pub fn is_open(self) -> bool {
        matches!(
            self,
            MerchOrderStatus::PendingPayment
                | MerchOrderStatus::Paid
                | MerchOrderStatus::InProduction
                | MerchOrderStatus::Shipped
        )
    }

    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            MerchOrderStatus::Delivered | MerchOrderStatus::Cancelled | MerchOrderStatus::Refunded
        )
    }

    pub fn can_cancel_before_production(self) -> bool {
        matches!(self, MerchOrderStatus::PendingPayment | MerchOrderStatus::Paid)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MerchPaymentMethod {
    Wallet,
    Cod,
}

impl MerchPaymentMethod {
    pub fn slug(self) -> &'static str {
        match self {
            MerchPaymentMethod::Wallet => "wallet",
            MerchPaymentMethod::Cod => "cod",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            MerchPaymentMethod::Wallet => "Naba wallet",
            MerchPaymentMethod::Cod => "Cash on delivery",
        }
    }

    pub fn from_slug(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "wallet" => Some(MerchPaymentMethod::Wallet),
            "cod" => Some(MerchPaymentMethod::Cod),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MerchPaymentStatus {
    Unpaid,
    Paid,
    Refunded,
    Failed,
}

impl MerchPaymentStatus {
    pub fn label(self) -> &'static str {
        match self {
            MerchPaymentStatus::Unpaid => "Unpaid",
            MerchPaymentStatus::Paid => "Paid",
            MerchPaymentStatus::Refunded => "Refunded",
            MerchPaymentStatus::Failed => "Failed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RoyaltyStatus {
    Pending,
    Credited,
    Reversed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FulfillmentStatus {
    Queued,
    Submitted,
    InProduction,
    Shipped,
    Delivered,
    Failed,
    Cancelled,
}

impl FulfillmentStatus {
    pub fn label(self) -> &'static str {
        match self {
            FulfillmentStatus::Queued => "Queued",
            FulfillmentStatus::Submitted => "Submitted to partner",
            FulfillmentStatus::InProduction => "In production",
            FulfillmentStatus::Shipped => "Shipped",
            FulfillmentStatus::Delivered => "Delivered",
            FulfillmentStatus::Failed => "Failed",
            FulfillmentStatus::Cancelled => "Cancelled",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct OrderItemSnapshot {
    pub product_name: String,
    pub product_slug: String,
    pub mockup: MerchMockup,
    pub variant_name: String,
    pub color_name: String,
    pub color_hex: String,
    pub size: Option<String>,
    pub photo_title: String,
    pub photo_author: String,
    pub photo_slug: String,
    pub photo_storage_path: String,
    pub transform: DesignTransform,
    pub print_x: i32,
    pub print_y: i32,
    pub print_width: i32,
    pub print_height: i32,
    pub preview_path: Option<String>,
    pub royalty_percent: i32,
    pub rights_holder: Option<String>,
}

#[model(route_key = "reference")]
pub struct MerchOrder {
    pub id: i64,
    pub reference: String,
    pub user_id: i64,
    #[default]
    pub status: MerchOrderStatus,
    #[default]
    pub payment_status: MerchPaymentStatus,
    pub region: MerchRegion,
    pub currency: String,
    pub subtotal_cents: i64,
    #[default]
    pub shipping_cents: i64,
    pub total_cents: i64,
    #[default]
    pub charge_cents: i64,
    #[default]
    pub charge_currency: String,
    #[serde(skip)]
    #[default]
    pub cost_cents: i64,
    #[serde(skip)]
    #[default]
    pub royalty_cents: i64,
    #[serde(skip)]
    #[default]
    pub platform_fee_cents: i64,
    #[default]
    pub payment_method: String,
    pub contact_name: String,
    pub contact_phone: String,
    pub address_line: String,
    pub city: String,
    pub postal_code: Option<String>,
    pub country: String,
    #[default]
    pub country_code: String,
    pub notes: Option<String>,
    pub replacement_for_order_id: Option<i64>,
    pub placed_at: Timestamp,
    pub paid_at: Option<Timestamp>,
    pub production_at: Option<Timestamp>,
    pub shipped_at: Option<Timestamp>,
    pub delivered_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
    pub tracking_number: Option<String>,
    pub tracking_url: Option<String>,
    pub courier: Option<String>,
    pub vendor_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub vendor: BelongsTo<Option<MerchVendor>>,
    #[belongs_to(foreign_key = "replacement_for_order_id")]
    pub replacement_for: BelongsTo<Option<MerchOrder>>,
    #[has_many(foreign_key = "order_id")]
    pub items: HasMany<MerchOrderItem>,
    #[has_many(foreign_key = "order_id")]
    pub royalties: HasMany<MerchRoyalty>,
    #[has_many(foreign_key = "order_id")]
    pub fulfillments: HasMany<MerchFulfillment>,
}

#[model]
pub struct MerchOrderItem {
    pub id: i64,
    pub order_id: i64,
    pub design_id: Option<i64>,
    pub product_id: Option<i64>,
    pub variant_id: Option<i64>,
    pub photo_id: Option<i64>,
    #[default]
    pub quantity: i32,
    pub unit_price_cents: i64,
    #[serde(skip)]
    #[default]
    pub unit_cost_cents: i64,
    #[serde(skip)]
    #[default]
    pub royalty_cents: i64,
    pub currency: String,
    pub snapshot: OrderItemSnapshot,
    #[serde(skip)]
    pub print_file_path: Option<String>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub order: BelongsTo<MerchOrder>,
    #[belongs_to]
    pub design: BelongsTo<Option<MerchDesign>>,
    #[belongs_to]
    pub product: BelongsTo<Option<crate::models::MerchProduct>>,
    #[belongs_to]
    pub variant: BelongsTo<Option<MerchVariant>>,
    #[belongs_to]
    pub photo: BelongsTo<Option<Photo>>,
}

#[model]
pub struct MerchRoyalty {
    pub id: i64,
    pub order_id: i64,
    pub order_item_id: i64,
    pub photo_id: Option<i64>,
    pub owner_id: i64,
    pub currency: String,
    pub amount_cents: i64,
    pub rate_percent: i32,
    #[default]
    pub status: RoyaltyStatus,
    pub credited_at: Option<Timestamp>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub order: BelongsTo<MerchOrder>,
    #[belongs_to]
    pub order_item: BelongsTo<MerchOrderItem>,
    #[belongs_to]
    pub photo: BelongsTo<Option<Photo>>,
    #[belongs_to]
    pub owner: BelongsTo<User>,
}

#[model]
pub struct MerchFulfillment {
    pub id: i64,
    pub order_id: i64,
    pub provider: FulfillmentProvider,
    pub vendor_id: Option<i64>,
    #[default]
    pub status: FulfillmentStatus,
    pub external_id: Option<String>,
    pub request_payload: Option<Value>,
    pub response_payload: Option<Value>,
    pub error: Option<String>,
    pub submitted_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    pub download_token: Option<String>,
    pub download_expires_at: Option<Timestamp>,
    #[default]
    pub attempts: i32,
    pub next_attempt_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub order: BelongsTo<MerchOrder>,
    #[belongs_to]
    pub vendor: BelongsTo<Option<MerchVendor>>,
    #[has_many(foreign_key = "fulfillment_id")]
    pub events: HasMany<MerchFulfillmentEvent>,
}

#[model]
pub struct MerchFulfillmentEvent {
    pub id: i64,
    pub fulfillment_id: i64,
    pub status: FulfillmentStatus,
    pub message: String,
    pub data: Option<Value>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub fulfillment: BelongsTo<MerchFulfillment>,
}

#[factory(MerchOrder)]
pub struct MerchOrderFactory;

impl MerchOrderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<MerchOrder> {
        create!(MerchOrder {
            reference: format!("NB-{}", fake.uuid().to_string().replace('-', "").to_uppercase()),
            user: User::factory(),
            status: MerchOrderStatus::Paid,
            payment_status: MerchPaymentStatus::Paid,
            region: MerchRegion::Bd,
            currency: "BDT",
            subtotal_cents: 189_000_i64,
            shipping_cents: 8_000_i64,
            total_cents: 197_000_i64,
            charge_cents: 197_000_i64,
            charge_currency: "BDT".to_owned(),
            cost_cents: 105_000_i64,
            royalty_cents: 28_350_i64,
            platform_fee_cents: 55_650_i64,
            payment_method: "wallet".to_owned(),
            contact_name: "Naba Customer".to_owned(),
            contact_phone: "+8801700000000".to_owned(),
            address_line: "House 12, Road 5".to_owned(),
            city: "Dhaka".to_owned(),
            postal_code: Some("1207".to_owned()),
            country: "Bangladesh".to_owned(),
            country_code: "BD".to_owned(),
            vendor_id: None::<i64>,
            replacement_for_order_id: None::<i64>,
            notes: None::<String>,
            placed_at: laravel::now(),
            paid_at: Some(laravel::now()),
            production_at: None::<Timestamp>,
            shipped_at: None::<Timestamp>,
            delivered_at: None::<Timestamp>,
            cancelled_at: None::<Timestamp>,
            tracking_number: None::<String>,
            tracking_url: None::<String>,
            courier: None::<String>,
        })
    }
}

#[factory(MerchFulfillment)]
pub struct MerchFulfillmentFactory;

impl MerchFulfillmentFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<MerchFulfillment> {
        create!(MerchFulfillment {
            order: MerchOrder::factory(),
            provider: FulfillmentProvider::LocalVendor,
            vendor_id: None::<i64>,
            status: FulfillmentStatus::Queued,
            external_id: None::<String>,
            request_payload: None::<Value>,
            response_payload: None::<Value>,
            error: None::<String>,
            submitted_at: None::<Timestamp>,
            completed_at: None::<Timestamp>,
            download_token: None::<String>,
            download_expires_at: None::<Timestamp>,
            attempts: 0_i32,
            next_attempt_at: None::<Timestamp>,
        })
    }
}
