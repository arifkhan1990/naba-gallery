use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum KycStatus {
    Pending,
    Verified,
    Rejected,
}

impl KycStatus {
    pub fn label(self) -> &'static str {
        match self {
            KycStatus::Pending => "Pending review",
            KycStatus::Verified => "Verified",
            KycStatus::Rejected => "Rejected",
        }
    }
}

#[model]
pub struct KycProfile {
    pub id: i64,
    pub user_id: i64,
    pub legal_name: String,
    pub date_of_birth: String,
    pub address_line: String,
    pub city: String,
    pub country: String,
    pub id_type: String,
    pub id_number: String,
    #[default]
    pub status: KycStatus,
    pub admin_note: Option<String>,
    pub submitted_at: Timestamp,
    pub reviewed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(KycProfile)]
pub struct KycProfileFactory;

impl KycProfileFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<KycProfile> {
        create!(KycProfile {
            user: User::factory(),
            legal_name: "Naba Member".to_owned(),
            date_of_birth: "1990-01-01".to_owned(),
            address_line: "House 12, Road 5".to_owned(),
            city: "Dhaka".to_owned(),
            country: "Bangladesh".to_owned(),
            id_type: "nid".to_owned(),
            id_number: "1234567890".to_owned(),
            status: KycStatus::Pending,
            admin_note: None::<String>,
            submitted_at: laravel::now(),
            reviewed_at: None::<Timestamp>,
        })
    }
}
