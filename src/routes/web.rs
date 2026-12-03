use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::{Head, Robots};
use laravel::http::middleware::{LimitUploads, PreventRequestForgery};
use laravel::prelude::*;

use crate::http::handlers::{
    about, admin, auctions, auth, bids, collection_photos, collections, exhibition_invitations, exhibition_items,
    exhibition_members, exhibition_publications, exhibitions, favorites, gallery, legal, media, my_bids, payments,
    photo_favorites, photos, seo, studio,
};
use crate::http::middleware::require_admin;

pub fn routes(route: &mut Router) {
    route.get("/", gallery::index);
    route.get("/about", about::show);
    route.get("/legal", legal::index);
    route.get("/terms", legal::terms);
    route.get("/privacy", legal::privacy);
    route.get("/acceptable-use", legal::acceptable_use);
    route.get("/copyright", legal::copyright);
    route.get("/auction-rules", legal::auction_rules);
    route.get("/wallet-policy", legal::wallet_policy);
    route.get("/exhibition-rules", legal::exhibition_rules);
    route.get("/cookies", legal::cookies);
    route.get("/robots.txt", seo::robots);
    route.get("/sitemap.xml", seo::sitemap);
    route.get("/media/{*path}", media::show);

    route
        .with_head(Head::new().robots([Robots::NoIndex, Robots::NoFollow]))
        .middleware(RedirectIfAuthenticated)
        .group(|route| {
            route.get("/login", auth::show_login);
            route.post("/login", auth::send_code);
            route.get("/login/verify", auth::show_verify);
            route.post("/login/verify", auth::verify);
            route.post("/login/resend", auth::resend_code);
        });

    route.post("/logout", auth::logout).middleware(Authenticate);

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

    route.get("/exhibitions", exhibitions::index);
    route.get("/exhibitions/{exhibition:slug}", exhibitions::show);
    route.get("/auctions/create", auctions::create).middleware(Authenticate);
    route.get("/auctions/{auction}", auctions::show);

    route
        .get("/payments/bkash/callback", payments::bkash::callback)
        .without_middleware::<PreventRequestForgery>();
    route
        .post("/payments/sslcommerz/success", payments::sslcommerz::success)
        .without_middleware::<PreventRequestForgery>();
    route
        .post("/payments/sslcommerz/fail", payments::sslcommerz::fail)
        .without_middleware::<PreventRequestForgery>();
    route
        .post("/payments/sslcommerz/cancel", payments::sslcommerz::cancel)
        .without_middleware::<PreventRequestForgery>();
    route
        .post("/payments/sslcommerz/ipn", payments::sslcommerz::ipn)
        .without_middleware::<PreventRequestForgery>();
    route
        .get("/payments/stripe/return", payments::stripe::return_page)
        .without_middleware::<PreventRequestForgery>();
    route
        .post("/payments/stripe/webhook", payments::stripe::webhook)
        .without_middleware::<PreventRequestForgery>();

    route.middleware(Authenticate).group(|route| {
        route.get("/my-bids", my_bids::index);
        route.get("/studio", studio::dashboard::show);
        route.get("/studio/photos", studio::photos::index);
        route
            .post("/studio/photos", studio::photos::store)
            .middleware(LimitUploads::megabytes(25));
        route.delete("/studio/photos/{photo:slug}", studio::photos::destroy);
        route.patch("/studio/profile", studio::profile::update);
        route.get("/studio/wallet", studio::wallet::show);
        route.post("/studio/wallet/top-up", studio::wallet::top_up);
        route.post("/studio/wallet/top-ups", payments::start_topup);
        route.post("/studio/wallet/payouts", studio::wallet::request_payout);

        route.get("/payments/sandbox/{payment_intent}", payments::sandbox::show);
        route.post("/payments/sandbox/{payment_intent}/approve", payments::sandbox::approve);
        route.post("/payments/sandbox/{payment_intent}/fail", payments::sandbox::fail);
        route.post("/payments/sandbox/{payment_intent}/cancel", payments::sandbox::cancel);

        route.post("/exhibitions", exhibitions::store);
        route.patch("/exhibitions/{exhibition:slug}", exhibitions::update);
        route.delete("/exhibitions/{exhibition:slug}", exhibitions::destroy);
        route.post("/exhibitions/{exhibition:slug}/publish", exhibition_publications::store);
        route.post("/exhibitions/{exhibition:slug}/members", exhibition_members::store);
        route.delete(
            "/exhibitions/{exhibition:slug}/members/{exhibition_member}",
            exhibition_members::destroy,
        );
        route.post("/exhibitions/{exhibition:slug}/items", exhibition_items::store);
        route.delete(
            "/exhibitions/{exhibition:slug}/items/{exhibition_item}",
            exhibition_items::destroy,
        );
        route.get("/exhibitions/invitations/{token}", exhibition_invitations::show);
        route.post("/exhibitions/invitations/{token}", exhibition_invitations::store);

        route.post("/auctions", auctions::store);
        route.delete("/auctions/{auction}", auctions::destroy);
        route.post("/auctions/{auction}/bids", bids::store);
    });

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
        .middleware(require_admin)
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

            route.get("/payouts", admin::payouts::index);
            route.patch("/payouts/{payout_request}", admin::payouts::update);
        });

    route.fallback(async || laravel::abort(404));
}
