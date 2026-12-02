use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Collection, Favorite, User};
use crate::support::visitor_id;

pub struct HandleInertiaRequests;

#[derive(Serialize)]
struct AuthUser {
    id: i64,
    name: String,
    email: Option<String>,
    phone: Option<String>,
    headline: Option<String>,
    is_admin: bool,
}

#[derive(Serialize)]
struct AuthProps {
    user: Option<AuthUser>,
}

#[derive(Serialize)]
struct CollectionLink {
    id: i64,
    name: String,
    slug: String,
    photos_count: u64,
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let visitor = request.session().ok().map(visitor_id);

        let favorite_ids: Vec<i64> = if let Some(user) = &user {
            Favorite::query()
                .filter(Favorite::user_id.eq(user.id))
                .pluck(Favorite::photo_id)
                .await?
        } else if let Some(visitor) = &visitor {
            Favorite::query()
                .filter(Favorite::visitor_id.eq(visitor))
                .filter(Favorite::user_id.is_null())
                .pluck(Favorite::photo_id)
                .await?
        } else {
            Vec::new()
        };

        let collections: Vec<CollectionLink> = if let Some(user) = &user {
            Collection::query()
                .filter(Collection::user_id.eq(user.id))
                .with_count(Collection::photos)
                .order_by(Collection::name)
                .get()
                .await?
                .into_iter()
                .map(collection_link)
                .collect()
        } else if let Some(visitor) = &visitor {
            Collection::query()
                .filter(Collection::visitor_id.eq(visitor))
                .with_count(Collection::photos)
                .order_by(Collection::name)
                .get()
                .await?
                .into_iter()
                .map(collection_link)
                .collect()
        } else {
            Vec::new()
        };

        let config = laravel::config();

        let auth = AuthProps {
            user: user.map(|user| AuthUser {
                id: user.id,
                name: user.name,
                email: user.email,
                phone: user.phone,
                headline: user.headline,
                is_admin: user.is_admin,
            }),
        };

        Ok(props! {
            name => config.app.name.clone(),
            auth => auth,
            favorite_ids => favorite_ids,
            collections => collections,
            money => crate::services::money::settings(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

fn collection_link(collection: Collection) -> CollectionLink {
    CollectionLink {
        id: collection.id,
        name: collection.name,
        slug: collection.slug,
        photos_count: collection.photos.count(),
    }
}
