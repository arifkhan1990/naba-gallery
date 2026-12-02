use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::{Head, Robots};
use laravel::prelude::*;

use crate::http::handlers::{
    about, admin, collection_photos, collections, favorites, gallery, media, photo_favorites, photos, seo,
};
use crate::http::middleware::require_admin;

pub fn routes(route: &mut Router) {
    route.get("/", gallery::index);
    route.get("/about", about::show);
    route.get("/robots.txt", seo::robots);
    route.get("/sitemap.xml", seo::sitemap);
    route.get("/media/{*path}", media::show);

    route.get("/photos/{photo:slug}", photos::show);
    route.get("/photos/{photo:slug}/download", photos::download);
    route.post("/photos/{photo:slug}/favorites", photo_favorites::store);
    route.delete("/photos/{photo:slug}/favorites", photo_favorites::destroy);

    route.get("/favorites", favorites::index);

    route.get("/collections", collections::index);
    route.post("/collections", collections::store);
    route.get("/collections/{collection:slug}", collections::show);
    route.delete("/collections/{collection:slug}", collections::destroy);
    route.post("/collections/{collection:slug}/photos", collection_photos::store);
    route.delete(
        "/collections/{collection:slug}/photos/{photo:slug}",
        collection_photos::destroy,
    );

    route
        .with_head(Head::new().robots([Robots::NoIndex, Robots::NoFollow]))
        .prefix("/admin")
        .middleware(RedirectIfAuthenticated)
        .group(|route| {
            route.get("/login", admin::auth::show_login);
            route.post("/login", admin::auth::login);
        });

    route
        .with_head(Head::new().robots([Robots::NoIndex, Robots::NoFollow]))
        .prefix("/admin")
        .middleware((Authenticate, require_admin))
        .group(|route| {
            route.get("/", admin::dashboard::show);
            route.post("/logout", admin::auth::logout);

            route.get("/photos", admin::photos::index);
            route.get("/photos/{photo:id}/edit", admin::photos::edit);
            route.put("/photos/{photo:id}", admin::photos::update);
            route.delete("/photos/{photo:id}", admin::photos::destroy);

            route.get("/imports", admin::imports::index);
            route.post("/imports", admin::imports::store);
            route.get("/imports/{import_run}", admin::imports::show);
        });

    route.fallback(async || laravel::abort(404));
}
