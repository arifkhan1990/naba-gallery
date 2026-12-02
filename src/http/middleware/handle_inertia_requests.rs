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
    email: String,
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

        let favorite_ids: Vec<i64> = match &visitor {
            Some(visitor) => {
                Favorite::query()
                    .filter(Favorite::visitor_id.eq(visitor))
                    .pluck(Favorite::photo_id)
                    .await?
            }
            None => Vec::new(),
        };

        let collections: Vec<CollectionLink> = match &visitor {
            Some(visitor) => Collection::query()
                .filter(Collection::visitor_id.eq(visitor))
                .with_count(Collection::photos)
                .order_by(Collection::name)
                .get()
                .await?
                .into_iter()
                .map(|collection| CollectionLink {
                    id: collection.id,
                    name: collection.name,
                    slug: collection.slug,
                    photos_count: collection.photos.count(),
                })
                .collect(),
            None => Vec::new(),
        };

        let auth = AuthProps {
            user: user.map(|user| AuthUser {
                id: user.id,
                name: user.name,
                email: user.email,
                is_admin: user.is_admin,
            }),
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => auth,
            favorite_ids => favorite_ids,
            collections => collections,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
