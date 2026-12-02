use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Photo, User};

#[model]
pub struct Favorite {
    pub id: i64,
    pub photo_id: i64,
    pub visitor_id: String,
    pub user_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub photo: BelongsTo<Photo>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

#[factory(Favorite)]
pub struct FavoriteFactory;

impl FavoriteFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Favorite> {
        create!(Favorite {
            photo: Photo::factory(),
            visitor_id: fake.uuid().to_string(),
            user_id: None::<i64>,
        })
    }
}
