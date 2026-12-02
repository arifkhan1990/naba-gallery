use laravel::auth::Auth;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Collection, Photo, User};
use crate::support::visitor_id;

#[derive(Serialize)]
struct CollectionCard {
    id: i64,
    name: String,
    slug: String,
    description: Option<String>,
    is_public: bool,
    photos_count: u64,
    cover: Option<String>,
    covers: Vec<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct NewCollection {
    #[validate(required, min_length(2), max_length(80))]
    pub name: String,
    #[validate(max_length(280))]
    pub description: Option<String>,
    #[validate(min_value(1))]
    pub photo_id: Option<i64>,
}

pub async fn index(auth: Auth<User>, session: Session) -> laravel::Result<Page> {
    let user = auth.user().await?;
    let mut query = Collection::query();

    if let Some(user) = &user {
        query = query.filter(Collection::user_id.eq(user.id));
    } else {
        let visitor = visitor_id(&session);
        query = query.filter(Collection::visitor_id.eq(&visitor));
    }

    let collections = query
        .with_count(Collection::photos)
        .with(Collection::photos.query(|photos| photos.order_by(Photo::created_at.desc()).limit(4)))
        .order_by(Collection::created_at.desc())
        .get()
        .await?
        .into_iter()
        .map(|collection| {
            let covers = collection
                .photos
                .iter()
                .map(|photo| photo.storage_path.clone())
                .collect::<Vec<_>>();

            CollectionCard {
                id: collection.id,
                name: collection.name,
                slug: collection.slug,
                description: collection.description,
                is_public: collection.is_public,
                photos_count: collection.photos.count(),
                cover: covers.first().cloned(),
                covers,
            }
        })
        .collect::<Vec<_>>();

    head::merge(
        Head::new()
            .title("Collections")
            .description("Your private and public collections of photographs."),
    );

    Ok(inertia::render("Collections/Index", props! { collections }))
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Valid(input): Valid<NewCollection>,
) -> laravel::Result<Redirect> {
    let user = auth.user().await?;
    let visitor = visitor_id(&session);
    let slug = unique_slug(&input.name).await?;

    let collection = create!(Collection {
        visitor_id: visitor,
        user_id: user.map(|user| user.id),
        name: &input.name,
        slug,
        description: input.description.clone(),
    })
    .await?;

    if let Some(photo_id) = input.photo_id {
        let photo = Photo::find_or_fail(photo_id).await?;
        collection.photos().attach(&photo).await?;
    }

    inertia::flash("toast", "Collection created.")?;

    Ok(Redirect::back())
}

pub async fn show(collection: Collection, auth: Auth<User>, session: Session) -> laravel::Result<Page> {
    let user = auth.user().await?;
    let is_owner = owns(&collection, user.as_ref(), &session);

    laravel::abort_unless(collection.is_public || is_owner, 404)?;

    let photos = collection
        .photos()
        .query()
        .with(Photo::tags)
        .order_by(Photo::created_at.desc())
        .get()
        .await?;

    head::merge(
        Head::new().title(&collection.name).description(
            collection
                .description
                .as_deref()
                .unwrap_or("A collection of photographs on Naba Gallery."),
        ),
    );

    Ok(inertia::render(
        "Collections/Show",
        props! { collection, photos, is_owner },
    ))
}

pub async fn destroy(collection: Collection, auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let user = auth.user().await?;

    laravel::abort_unless(owns(&collection, user.as_ref(), &session), 404)?;

    collection.delete().await?;

    inertia::flash("toast", "Collection deleted.")?;

    Ok(Redirect::to("/collections"))
}

fn owns(collection: &Collection, user: Option<&User>, session: &Session) -> bool {
    match (collection.user_id, user) {
        (Some(owner_id), Some(user)) => owner_id == user.id,
        (None, None) => session
            .get::<String>("visitor_id")
            .is_some_and(|visitor| visitor == collection.visitor_id),
        _ => false,
    }
}

async fn unique_slug(name: &str) -> laravel::Result<String> {
    let base = {
        let slug = name.slug();

        if slug.is_empty() {
            "collection".to_owned()
        } else {
            slug.chars().take(48).collect()
        }
    };
    let mut candidate = base.clone();
    let mut attempt = 1;

    while Collection::query()
        .filter(Collection::slug.eq(&candidate))
        .exists()
        .await?
    {
        let suffix = laravel::str::random(6);
        candidate = format!("{base}-{suffix}");

        if attempt > 5 {
            return Err(laravel::Error::msg("could not create a unique collection slug"));
        }

        attempt += 1;
    }

    Ok(candidate)
}
