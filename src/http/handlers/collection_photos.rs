use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Collection, Photo};
use crate::support::visitor_id;

#[laravel::input]
#[validate(anyone)]
pub struct AddPhoto {
    #[validate(min_value(1))]
    pub photo_id: i64,
}

pub async fn store(
    collection: Collection,
    session: Session,
    Valid(input): Valid<AddPhoto>,
) -> laravel::Result<Redirect> {
    let visitor = visitor_id(&session);

    laravel::abort_unless(collection.visitor_id == visitor, 404)?;

    let photo = Photo::find_or_fail(input.photo_id).await?;
    let already_added = collection
        .photos()
        .query()
        .filter(Photo::id.eq(photo.id))
        .exists()
        .await?;

    if !already_added {
        collection.photos().attach(&photo).await?;
        inertia::flash("toast", format!("Added to “{}”.", collection.name))?;
    }

    Ok(Redirect::back())
}

pub async fn destroy(collection: Collection, photo: Photo, session: Session) -> laravel::Result<Redirect> {
    let visitor = visitor_id(&session);

    laravel::abort_unless(collection.visitor_id == visitor, 404)?;

    collection.photos().detach(&photo).await?;

    inertia::flash("toast", "Removed from the collection.")?;

    Ok(Redirect::back())
}
