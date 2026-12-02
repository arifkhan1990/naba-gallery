use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Photo;

#[model]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub photos: BelongsToMany<Photo>,
}

#[factory(Tag)]
pub struct TagFactory;

impl TagFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tag> {
        let name = fake.unique().word();

        create!(Tag {
            slug: name.to_lowercase().replace(' ', "-"),
            name,
        })
    }
}
