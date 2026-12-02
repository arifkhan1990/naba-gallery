use laravel::auth::Auth;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Collection, Photo, User};
use crate::support::visitor_id;

#[laravel::input]
#[validate(anyone)]
pub struct AddPhoto {
    #[validate(min_value(1))]
    pub photo_id: i64,
}

pub async fn store(
    collection: Collection,
    auth: Auth<User>,
    session: Session,
    Valid(input): Valid<AddPhoto>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(can_manage(&collection, &auth, &session).await?, 404)?;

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

pub async fn destroy(
    collection: Collection,
    photo: Photo,
    auth: Auth<User>,
    session: Session,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(can_manage(&collection, &auth, &session).await?, 404)?;

    collection.photos().detach(&photo).await?;

    inertia::flash("toast", "Removed from the collection.")?;

    Ok(Redirect::back())
}

async fn can_manage(collection: &Collection, auth: &Auth<User>, session: &Session) -> laravel::Result<bool> {
    let user = auth.user().await?;

    Ok(match (collection.user_id, user) {
        (Some(owner_id), Some(user)) => owner_id == user.id,
        (None, None) => session
            .get::<String>("visitor_id")
            .is_some_and(|visitor| visitor == collection.visitor_id),
        _ => false,
    })
}

#[allow(dead_code)]
fn _visitor(session: &Session) -> String {
    visitor_id(session)
}
