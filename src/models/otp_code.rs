use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OtpChannel {
    Email,
    Sms,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OtpPurpose {
    Login,
}

#[model]
pub struct OtpCode {
    pub id: i64,
    pub identifier: String,
    pub channel: OtpChannel,
    pub purpose: OtpPurpose,
    pub code_hash: String,
    pub salt: String,
    #[default]
    pub attempts: i32,
    pub expires_at: Timestamp,
    pub consumed_at: Option<Timestamp>,
    pub ip_address: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl OtpCode {
    pub fn is_expired(&self) -> bool {
        self.expires_at <= laravel::now().timestamp()
    }

    pub fn is_consumed(&self) -> bool {
        self.consumed_at.is_some()
    }

    pub fn has_attempts_left(&self) -> bool {
        self.attempts < 5
    }
}

#[factory(OtpCode)]
pub struct OtpCodeFactory;

impl OtpCodeFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<OtpCode> {
        create!(OtpCode {
            identifier: "collector@example.com",
            channel: OtpChannel::Email,
            purpose: OtpPurpose::Login,
            code_hash: laravel::str::random(64),
            salt: laravel::str::random(32),
            expires_at: laravel::now().plus(10.minutes()).timestamp(),
            consumed_at: None::<Timestamp>,
            ip_address: None::<String>,
        })
    }
}
