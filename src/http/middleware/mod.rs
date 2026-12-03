mod admin_guard;
mod handle_inertia_requests;
mod public_assets;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use admin_guard::require_admin;
pub use handle_inertia_requests::HandleInertiaRequests;
pub use public_assets::cache_public_assets;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
