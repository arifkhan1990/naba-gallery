use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{
    Auction, AuctionStatus, Bid, BidStatus, Collection, Exhibition, ExhibitionStatus, ExhibitionVisibility, Favorite,
    MerchVendor, User,
};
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

        let now = laravel::now().timestamp();
        let live_exhibitions_count = Exhibition::query()
            .filter(Exhibition::status.eq(ExhibitionStatus::Live))
            .filter(Exhibition::visibility.eq(ExhibitionVisibility::Public))
            .filter(Exhibition::starts_at.is_null() | Exhibition::starts_at.le(now))
            .filter(Exhibition::ends_at.is_null() | Exhibition::ends_at.gt(now))
            .count()
            .await?;

        let bid_alerts = match &user {
            Some(user) => {
                let auction_ids = Bid::query()
                    .filter(Bid::user_id.eq(user.id))
                    .filter(Bid::status.eq(BidStatus::Outbid))
                    .pluck(Bid::auction_id)
                    .await?;

                if auction_ids.is_empty() {
                    0
                } else {
                    Auction::query()
                        .filter(Auction::id.is_in(&auction_ids))
                        .filter(Auction::status.is_in([AuctionStatus::Scheduled, AuctionStatus::Live]))
                        .filter(Auction::ends_at.gt(now))
                        .count()
                        .await?
                }
            }
            None => 0,
        };

        let merch_vendor = match &user {
            Some(user) => {
                MerchVendor::query()
                    .filter(MerchVendor::user_id.eq(user.id))
                    .filter(MerchVendor::active.eq(true))
                    .exists()
                    .await?
            }
            None => false,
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
            live_exhibitions_count => live_exhibitions_count,
            bid_alerts => bid_alerts,
            merch_vendor => merch_vendor,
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
