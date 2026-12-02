use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentProvider {
    Bkash,
    Sslcommerz,
    Stripe,
}

impl PaymentProvider {
    pub fn slug(self) -> &'static str {
        match self {
            PaymentProvider::Bkash => "bkash",
            PaymentProvider::Sslcommerz => "sslcommerz",
            PaymentProvider::Stripe => "stripe",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PaymentProvider::Bkash => "bKash",
            PaymentProvider::Sslcommerz => "SSLCommerz",
            PaymentProvider::Stripe => "Stripe",
        }
    }

    pub fn from_slug(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "bkash" => Some(PaymentProvider::Bkash),
            "sslcommerz" => Some(PaymentProvider::Sslcommerz),
            "stripe" => Some(PaymentProvider::Stripe),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    Pending,
    Processing,
    Succeeded,
    Failed,
    Cancelled,
}

impl PaymentStatus {
    pub fn is_open(self) -> bool {
        matches!(self, PaymentStatus::Pending | PaymentStatus::Processing)
    }
}

#[model(route_key = "reference")]
pub struct PaymentIntent {
    pub id: i64,
    pub user_id: i64,
    pub provider: PaymentProvider,
    pub reference: String,
    pub amount_cents: i64,
    pub provider_amount_cents: i64,
    pub provider_currency: String,
    #[default]
    pub status: PaymentStatus,
    pub external_id: Option<String>,
    pub checkout_url: Option<String>,
    #[serde(skip)]
    pub payload: Option<serde_json::Value>,
    pub paid_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl PaymentIntent {
    pub fn is_open(&self) -> bool {
        self.status.is_open()
    }
}

#[factory(PaymentIntent)]
pub struct PaymentIntentFactory;

impl PaymentIntentFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<PaymentIntent> {
        create!(PaymentIntent {
            user: User::factory(),
            provider: PaymentProvider::Bkash,
            reference: format!("pi_{}", laravel::str::random(24)),
            amount_cents: 50_000_i64,
            provider_amount_cents: 50_000_i64,
            provider_currency: "BDT",
            checkout_url: None::<String>,
            external_id: None::<String>,
            payload: None::<serde_json::Value>,
            paid_at: None::<Timestamp>,
        })
    }
}
