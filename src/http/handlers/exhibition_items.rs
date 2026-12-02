use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions::ownership;
use crate::models::{
    Exhibition, ExhibitionItem, ExhibitionMember, ExhibitionMemberStatus, Photo, PhotoEventKind, User,
};

#[laravel::input]
#[validate(authenticated)]
pub struct AddExhibitionItem {
    #[validate(required, min_value(1))]
    pub photo_id: i64,
    #[validate(max_length(280))]
    pub note: Option<String>,
}

pub async fn store(
    exhibition: Exhibition,
    user: Authenticated<User>,
    Valid(input): Valid<AddExhibitionItem>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(member_of(&exhibition, user.id).await?, 404)?;

    let photo = Photo::find_or_fail(input.photo_id).await?;
    let owner_id = ownership::owner_id(photo.id).await?;

    if owner_id != Some(user.id) {
        return Err(laravel::validation::InvalidInput::new()
            .with("photo_id", "You can only exhibit photographs you own.")
            .into());
    }

    let exists = ExhibitionItem::query()
        .filter(ExhibitionItem::exhibition_id.eq(exhibition.id))
        .filter(ExhibitionItem::photo_id.eq(photo.id))
        .exists()
        .await?;

    if exists {
        return Ok(Redirect::back());
    }

    let position = ExhibitionItem::query()
        .filter(ExhibitionItem::exhibition_id.eq(exhibition.id))
        .count()
        .await? as i32;

    create!(ExhibitionItem {
        exhibition_id: exhibition.id,
        photo_id: photo.id,
        added_by_id: user.id,
        note: input.note.clone(),
        position,
    })
    .await?;

    let exhibition_id = exhibition.id;
    let exhibition_title = exhibition.title.clone();

    if exhibition.cover_photo_id.is_none() {
        let mut exhibition = exhibition;
        update!(exhibition {
            cover_photo_id: Some(photo.id)
        })
        .await?;
    }

    ownership::record(
        &photo,
        Some(&user),
        PhotoEventKind::Exhibited,
        format!("Exhibited in “{exhibition_title}”"),
        Some(serde_json::json!({ "exhibition_id": exhibition_id })),
    )
    .await?;

    inertia::flash("toast", "Added to the exhibition.")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    exhibition: Exhibition,
    item: ExhibitionItem,
    user: Authenticated<User>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(item.exhibition_id == exhibition.id, 404)?;

    let is_host = exhibition.user_id == user.id || user.is_admin;
    let is_contributor = item.added_by_id == user.id;
    let is_owner = ownership::owner_id(item.photo_id).await? == Some(user.id);

    laravel::abort_unless(is_host || is_contributor || is_owner, 404)?;

    item.delete().await?;

    inertia::flash("toast", "Removed from the exhibition.")?;

    Ok(Redirect::back())
}

async fn member_of(exhibition: &Exhibition, user_id: i64) -> laravel::Result<bool> {
    ExhibitionMember::query()
        .filter(ExhibitionMember::exhibition_id.eq(exhibition.id))
        .filter(ExhibitionMember::user_id.eq(user_id))
        .filter(ExhibitionMember::status.eq(ExhibitionMemberStatus::Active))
        .exists()
        .await
}
