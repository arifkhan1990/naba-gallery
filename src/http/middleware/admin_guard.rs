use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::models::User;

#[middleware]
pub async fn require_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Ok(Redirect::to("/admin/login").into_response());
    };

    laravel::abort_unless(user.is_admin, 403)?;

    Ok(next.run(request).await)
}
