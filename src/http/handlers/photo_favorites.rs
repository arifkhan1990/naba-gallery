use laravel::auth::Auth;
use laravel::db;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Favorite, Photo, User};
use crate::support::visitor_id;

pub async fn store(photo: Photo, auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let user = auth.user().await?;
    let visitor = visitor_id(&session);
    let existing = matching_favorite(&photo, user.as_ref(), &visitor).await?;

    if existing.is_none() {
        create!(Favorite {
            photo: &photo,
            visitor_id: visitor,
            user_id: user.as_ref().map(|user| user.id),
        })
        .await?;

        let mut photo = photo;
        let count = db::table("favorites")
            .filter(db::col("photo_id").eq(photo.id))
            .count()
            .await? as i64;

        update!(photo { favorites_count: count }).await?;

        inertia::flash("toast", "Saved to your favorites.")?;
    }

    Ok(Redirect::back())
}

pub async fn destroy(photo: Photo, auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let user = auth.user().await?;
    let visitor = visitor_id(&session);
    let favorite = matching_favorite(&photo, user.as_ref(), &visitor).await?;

    if let Some(favorite) = favorite {
        favorite.delete().await?;

        let mut photo = photo;
        let count = db::table("favorites")
            .filter(db::col("photo_id").eq(photo.id))
            .count()
            .await? as i64;

        update!(photo { favorites_count: count }).await?;

        inertia::flash("toast", "Removed from your favorites.")?;
    }

    Ok(Redirect::back())
}

async fn matching_favorite(photo: &Photo, user: Option<&User>, visitor: &str) -> laravel::Result<Option<Favorite>> {
    let mut query = Favorite::query().filter(Favorite::photo_id.eq(photo.id));

    if let Some(user) = user {
        query = query.filter(Favorite::user_id.eq(user.id));
    } else {
        query = query
            .filter(Favorite::visitor_id.eq(visitor))
            .filter(Favorite::user_id.is_null());
    }

    query.first().await
}
