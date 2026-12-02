use std::collections::HashMap;

use laravel::auth::Auth;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Favorite, Photo, User};
use crate::support::visitor_id;

pub async fn index(auth: Auth<User>, session: Session) -> laravel::Result<Page> {
    let user = auth.user().await?;
    let mut query = Favorite::query();

    if let Some(user) = &user {
        query = query.filter(Favorite::user_id.eq(user.id));
    } else {
        let visitor = visitor_id(&session);
        query = query
            .filter(Favorite::visitor_id.eq(&visitor))
            .filter(Favorite::user_id.is_null());
    }

    let favorites = query.latest(Favorite::created_at).limit(200).get().await?;
    let ids = favorites.iter().map(|favorite| favorite.photo_id).collect::<Vec<_>>();
    let mut photos = Photo::query()
        .filter(Photo::id.is_in(&ids))
        .with(Photo::tags)
        .get()
        .await?
        .into_iter()
        .map(|photo| (photo.id, photo))
        .collect::<HashMap<_, _>>();
    let photos = ids.iter().filter_map(|id| photos.remove(id)).collect::<Vec<_>>();
    let count = photos.len();

    head::merge(
        Head::new()
            .title("Favorites")
            .description("The photographs you have saved for later."),
    );

    Ok(inertia::render("Favorites/Index", props! { photos, count }))
}
