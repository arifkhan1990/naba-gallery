use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, OgType, Robots, TwitterCard};
use laravel::http::layer;
use laravel::{Application, inertia, model};
use tower_http::compression::CompressionLayer;

use crate::http::middleware::{HandleInertiaRequests, cache_public_assets, example_middleware};
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_head(|head, config| {
            head.defaults(
                Head::new()
                    .description("A living archive of remarkable photographs from the open web.")
                    .canonical()
                    .og_type(OgType::Website)
                    .og_site_name(&config.app.name)
                    .twitter_card(TwitterCard::SummaryLargeImage),
            );

            head.errors(Head::new().robots([Robots::NoIndex, Robots::Follow]));
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .routes(routes::images::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware
                .trust_proxies(["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "127.0.0.1/32"])
                .append(layer(CompressionLayer::new()))
                .append(cache_public_assets)
                .web(|web| {
                    web.append(inertia::middleware(HandleInertiaRequests))
                        .append(example_middleware);
                });
        })
        .with_services(|app| {
            app.mail().extend("smtp", async |app, _mailer| {
                let settings = app.config().section::<crate::config::Smtp>().clone();

                crate::mail::SmtpTransport::new(&settings)
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
