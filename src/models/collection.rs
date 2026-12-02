use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::Photo;

#[model(route_key = "slug")]
pub struct Collection {
    pub id: i64,
    pub visitor_id: String,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub is_public: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub photos: BelongsToMany<Photo>,
}

#[factory(Collection)]
pub struct CollectionFactory;

impl CollectionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Collection> {
        let name = fake.sentence();

        create!(Collection {
            visitor_id: fake.uuid().to_string(),
            slug: format!("{}-{}", name.slug(), fake.alphanumeric(6).to_lowercase()),
            name,
            description: None::<String>,
        })
    }
}
