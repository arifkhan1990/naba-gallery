use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct TermsAcceptance {
    pub id: i64,
    pub user_id: i64,
    pub terms_version: String,
    pub accepted_at: Timestamp,
    pub ip_address: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(TermsAcceptance)]
pub struct TermsAcceptanceFactory;

impl TermsAcceptanceFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<TermsAcceptance> {
        create!(TermsAcceptance {
            user_id: 1,
            terms_version: "1.0",
            accepted_at: laravel::now().timestamp(),
            ip_address: None::<String>,
        })
    }
}
