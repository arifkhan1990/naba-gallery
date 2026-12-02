use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct EditProfile {
    #[validate(required, min_length(2), max_length(80))]
    pub name: String,
    #[validate(max_length(120))]
    pub headline: Option<String>,
    #[validate(max_length(2000))]
    pub bio: Option<String>,
}

pub async fn update(user: Authenticated<User>, Valid(input): Valid<EditProfile>) -> laravel::Result<Redirect> {
    let mut user = User::find_or_fail(user.id).await?;

    update!(user { ..&input }).await?;

    inertia::flash("toast", "Profile updated.")?;

    Ok(Redirect::back())
}
