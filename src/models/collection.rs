use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Photo, User};

#[model(route_key = "slug")]
pub struct Collection {
    pub id: i64,
    pub visitor_id: String,
    pub user_id: Option<i64>,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub is_public: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub photos: BelongsToMany<Photo>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

#[factory(Collection)]
pub struct CollectionFactory;

impl CollectionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Collection> {
        let name = fake.sentence();

        create!(Collection {
            visitor_id: fake.uuid().to_string(),
            user_id: None::<i64>,
            slug: format!("{}-{}", name.slug(), fake.alphanumeric(6).to_lowercase()),
            name,
            description: None::<String>,
        })
    }
}
