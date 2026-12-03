use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Exhibition, User};

#[model]
pub struct ExhibitionView {
    pub id: i64,
    pub exhibition_id: i64,
    pub user_id: Option<i64>,
    pub visitor_id: String,
    pub viewed_at: Timestamp,
    pub created_at: Timestamp,

    #[belongs_to]
    pub exhibition: BelongsTo<Exhibition>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

#[factory(ExhibitionView)]
pub struct ExhibitionViewFactory;

impl ExhibitionViewFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ExhibitionView> {
        create!(ExhibitionView {
            exhibition: Exhibition::factory(),
            user_id: None::<i64>,
            visitor_id: laravel::str::uuid().to_string(),
            viewed_at: laravel::now(),
        })
    }
}
