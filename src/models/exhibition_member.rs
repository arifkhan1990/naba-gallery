use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Exhibition, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ExhibitionRole {
    Host,
    Exhibitor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ExhibitionMemberStatus {
    Invited,
    Active,
    Declined,
    Removed,
}

#[model]
pub struct ExhibitionMember {
    pub id: i64,
    pub exhibition_id: i64,
    pub user_id: Option<i64>,
    #[default]
    pub role: ExhibitionRole,
    #[default]
    pub status: ExhibitionMemberStatus,
    pub invited_by_id: Option<i64>,
    pub invited_identifier: Option<String>,
    pub invite_token: Option<String>,
    pub accepted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub exhibition: BelongsTo<Exhibition>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[belongs_to]
    pub invited_by: BelongsTo<Option<User>>,
}

#[factory(ExhibitionMember)]
pub struct ExhibitionMemberFactory;

impl ExhibitionMemberFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ExhibitionMember> {
        create!(ExhibitionMember {
            exhibition: Exhibition::factory(),
            user: User::factory(),
            role: ExhibitionRole::Exhibitor,
            status: ExhibitionMemberStatus::Active,
            invited_by_id: None::<i64>,
            invited_identifier: None::<String>,
            invite_token: None::<String>,
            accepted_at: laravel::now(),
        })
    }
}
