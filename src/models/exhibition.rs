use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{ExhibitionItem, ExhibitionMember, Photo, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ExhibitionVisibility {
    Public,
    Private,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ExhibitionStatus {
    Draft,
    Live,
    Ended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ExhibitionPhase {
    Draft,
    Upcoming,
    Live,
    Ended,
}

#[model(route_key = "slug")]
pub struct Exhibition {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub cover_photo_id: Option<i64>,
    #[default]
    pub visibility: ExhibitionVisibility,
    #[default]
    pub status: ExhibitionStatus,
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<Timestamp>,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to(foreign_key = "cover_photo_id")]
    pub cover: BelongsTo<Option<Photo>>,
    #[has_many]
    pub members: HasMany<ExhibitionMember>,
    #[has_many]
    pub items: HasMany<ExhibitionItem>,
}

impl Exhibition {
    pub fn phase_at(&self, now: laravel::time::Timestamp) -> ExhibitionPhase {
        match self.status {
            ExhibitionStatus::Draft => ExhibitionPhase::Draft,
            ExhibitionStatus::Ended => ExhibitionPhase::Ended,
            ExhibitionStatus::Live => {
                if self.ends_at.is_some_and(|ends_at| ends_at <= now) {
                    ExhibitionPhase::Ended
                } else if self.starts_at.is_some_and(|starts_at| starts_at > now) {
                    ExhibitionPhase::Upcoming
                } else {
                    ExhibitionPhase::Live
                }
            }
        }
    }

    pub fn phase(&self) -> ExhibitionPhase {
        self.phase_at(laravel::now().timestamp())
    }

    pub fn is_live_now(&self) -> bool {
        self.phase() == ExhibitionPhase::Live
    }
}

pub struct ExhibitionPolicy;

#[policy]
impl ExhibitionPolicy {
    pub fn update(user: &User, exhibition: &Exhibition) -> bool {
        user.id == exhibition.user_id || user.is_admin
    }

    pub fn delete(user: &User, exhibition: &Exhibition) -> bool {
        user.id == exhibition.user_id || user.is_admin
    }
}

#[factory(Exhibition)]
pub struct ExhibitionFactory;

impl ExhibitionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Exhibition> {
        let title = fake.sentence();

        create!(Exhibition {
            user: User::factory(),
            title: &title,
            slug: format!("{}-{}", title.slug(), fake.alphanumeric(6).to_lowercase()),
            description: None::<String>,
            cover_photo_id: None::<i64>,
            starts_at: None::<Timestamp>,
            ends_at: None::<Timestamp>,
            published_at: None::<Timestamp>,
        })
    }
}
