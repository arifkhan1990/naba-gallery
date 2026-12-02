use laravel::db;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Favorite, Photo};
use crate::support::visitor_id;

pub async fn store(photo: Photo, session: Session) -> laravel::Result<Redirect> {
    let visitor = visitor_id(&session);
    let existing = Favorite::first_where(Favorite::photo_id.eq(photo.id) & Favorite::visitor_id.eq(&visitor)).await?;

    if existing.is_none() {
        create!(Favorite {
            photo: &photo,
            visitor_id: visitor,
        })
        .await?;

        db::table("photos")
            .filter(db::col("id").eq(photo.id))
            .increment("favorites_count", 1)
            .await?;

        inertia::flash("toast", "Saved to your favorites.")?;
    }

    Ok(Redirect::back())
}

pub async fn destroy(photo: Photo, session: Session) -> laravel::Result<Redirect> {
    let visitor = visitor_id(&session);
    let favorite = Favorite::first_where(Favorite::photo_id.eq(photo.id) & Favorite::visitor_id.eq(&visitor)).await?;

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
