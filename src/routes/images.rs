use laravel::prelude::*;

use crate::http::handlers::media;

pub fn routes(route: &mut Router) {
    route.get("/images/{*path}", media::image);
}
