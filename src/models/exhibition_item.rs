use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Exhibition, Photo, User};

#[model]
pub struct ExhibitionItem {
    pub id: i64,
    pub exhibition_id: i64,
    pub photo_id: i64,
    pub added_by_id: i64,
    pub note: Option<String>,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub exhibition: BelongsTo<Exhibition>,
    #[belongs_to]
    pub photo: BelongsTo<Photo>,
    #[belongs_to]
    pub added_by: BelongsTo<User>,
}

#[factory(ExhibitionItem)]
pub struct ExhibitionItemFactory;

impl ExhibitionItemFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ExhibitionItem> {
        create!(ExhibitionItem {
            exhibition: Exhibition::factory(),
            photo: Photo::factory(),
            added_by: User::factory(),
            note: None::<String>,
            position: 0_i32,
        })
    }
}
