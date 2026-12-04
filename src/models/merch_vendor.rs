use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::User;

#[model(route_key = "slug")]
pub struct MerchVendor {
    pub id: i64,
    pub user_id: Option<i64>,
    pub name: String,
    pub slug: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub city: Option<String>,
    #[default]
    pub capabilities: Value,
    #[default]
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

impl MerchVendor {
    pub fn handles(&self, mockup: crate::models::MerchMockup) -> bool {
        match self.capabilities.as_array() {
            Some(capabilities) => capabilities
                .iter()
                .filter_map(Value::as_str)
                .any(|capability| capability == "all" || capability == mockup.slug()),
            None => false,
        }
    }
}

#[factory(MerchVendor)]
pub struct MerchVendorFactory;

impl MerchVendorFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<MerchVendor> {
        create!(MerchVendor {
            user_id: None::<i64>,
            name: format!("{} Print Studio", fake.name()),
            slug: format!("vendor-{}", fake.slug()),
            email: Some("press@example.com".to_owned()),
            phone: Some("+8801700000000".to_owned()),
            city: Some("Dhaka".to_owned()),
            capabilities: serde_json::json!(["all"]),
            active: true,
        })
    }
}
