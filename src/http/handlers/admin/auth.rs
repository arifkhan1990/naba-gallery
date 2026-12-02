use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::admin::dashboard;
use crate::models::User;

#[laravel::input]
#[validate(anyone, form = "login")]
pub struct LoginForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    head::merge(Head::new().title("Admin sign in").robots(Robots::None));

    inertia::render("Admin/Login", props! {})
}

pub async fn login(auth: Auth<User>, input: ValidRequest<LoginForm>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("admin-login:{}|{}", input.email, input.request().ip());

    rate_limit::check(&key, limit).await??;

    let Some(user) = auth.validate(&input.email, &input.password).await? else {
        rate_limit::hit(&key, limit).await?;

        invalid!(email => "These credentials do not match our records.");
    };

    if !user.is_admin {
        rate_limit::hit(&key, limit).await?;

        invalid!(email => "This account does not have access to the gallery admin.");
    }

    auth.login(&user).remember(input.remember).await?;
    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}
