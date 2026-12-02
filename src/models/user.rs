use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasOne, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Wallet;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: Option<String>,
    pub email_verified_at: Option<Timestamp>,
    pub phone: Option<String>,
    pub phone_verified_at: Option<Timestamp>,
    pub last_login_at: Option<Timestamp>,
    pub headline: Option<String>,
    pub bio: Option<String>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub is_admin: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_one]
    pub wallet: HasOne<Option<Wallet>>,
}

impl User {
    pub fn contact_identifier(&self) -> String {
        self.email
            .clone()
            .or_else(|| self.phone.clone())
            .unwrap_or_else(|| format!("collector-{}", self.id))
    }

    pub fn first_name(&self) -> &str {
        self.name.split_whitespace().next().unwrap_or("Collector")
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: Some(fake.unique().email()),
            phone: None::<String>,
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
