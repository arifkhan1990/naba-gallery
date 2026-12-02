use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Exhibition, ExhibitionStatus, User};

pub async fn store(exhibition: Exhibition, user: Authenticated<User>) -> laravel::Result<Redirect> {
    laravel::abort_unless(exhibition.user_id == user.id || user.is_admin, 404)?;

    if !matches!(exhibition.status, ExhibitionStatus::Draft | ExhibitionStatus::Ended) {
        return Ok(Redirect::back());
    }

    let now = laravel::now().timestamp();

    if exhibition.ends_at.is_some_and(|ends_at| ends_at <= now) {
        return Err(laravel::validation::InvalidInput::new()
            .with("ends_at", "Update the closing time before publishing this exhibition.")
            .into());
    }

    let mut exhibition = exhibition;
    update!(exhibition {
        status: ExhibitionStatus::Live,
        published_at: Some(laravel::now()),
    })
    .await?;

    inertia::flash("toast", "Exhibition published.")?;

    Ok(Redirect::back())
}
