use laravel::auth::Auth;
use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::studio;
use crate::models::{OtpChannel, TermsAcceptance, User};
use crate::services::otp;

const TERMS_VERSION: &str = "1.0";

#[laravel::input]
#[validate(anyone)]
pub struct SendCode {
    #[validate(required, min_length(3), max_length(255))]
    pub identifier: String,
    #[validate(accepted)]
    pub accepted_terms: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct VerifyCode {
    #[validate(required, min_length(6), max_length(6))]
    pub code: String,
    #[validate(max_length(80))]
    pub name: Option<String>,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    head::merge(Head::new().title("Sign in").robots(Robots::None));

    inertia::render("Auth/Login", props! {})
}

pub async fn send_code(session: Session, input: ValidRequest<SendCode>) -> laravel::Result<Redirect> {
    let Some(identifier) = otp::normalize(&input.identifier) else {
        invalid!(identifier => "Enter a valid email address or phone number.");
    };

    let ip = input.request().ip().to_string();
    otp::send_code(&identifier, Some(&ip)).await?;

    session.put("otp.identifier", &identifier.value);
    session.put(
        "otp.channel",
        match identifier.channel {
            OtpChannel::Email => "email",
            OtpChannel::Sms => "sms",
        },
    );
    session.put("otp.accepted_terms", input.accepted_terms);

    inertia::flash("toast", format!("We sent a six-digit code to {}.", identifier.label()))?;

    Ok(Redirect::to("/login/verify"))
}

pub async fn show_verify(session: Session) -> laravel::Result<laravel::http::Response> {
    let Some(identifier) = session.get::<String>("otp.identifier") else {
        return Ok(Redirect::to("/login").into_response());
    };
    let channel = session
        .get::<String>("otp.channel")
        .unwrap_or_else(|| "email".to_owned());

    head::merge(Head::new().title("Enter your code").robots(Robots::None));

    Ok(inertia::render("Auth/Verify", props! { identifier, channel }).into_response())
}

pub async fn verify(auth: Auth<User>, session: Session, input: ValidRequest<VerifyCode>) -> laravel::Result<Redirect> {
    let Some(value) = session.get::<String>("otp.identifier") else {
        invalid!(code => "Request a new sign-in code.");
    };
    let Some(identifier) = otp::normalize(&value) else {
        invalid!(code => "Request a new sign-in code.");
    };

    if !session.get::<bool>("otp.accepted_terms").unwrap_or(false) {
        invalid!(code => "Please accept the Terms of Service to continue.");
    }

    let ip = input.request().ip().to_string();
    otp::verify_code(&identifier, &input.code, Some(&ip)).await?;

    let mut user = otp::find_or_create_user(&identifier, input.name.as_deref()).await?;
    otp::ensure_wallet(&user).await?;

    if let Some(visitor) = session.get::<String>("visitor_id") {
        otp::claim_visitor_data(&user, &visitor).await?;
    }

    let now = laravel::now().timestamp();
    update!(user {
        last_login_at: Some(now)
    })
    .await?;

    create!(TermsAcceptance {
        user_id: user.id,
        terms_version: TERMS_VERSION,
        accepted_at: now,
        ip_address: Some(ip.clone()),
    })
    .await?;

    auth.login(&user).await?;

    session.forget("otp.identifier");
    session.forget("otp.channel");
    session.forget("otp.accepted_terms");

    inertia::flash("toast", format!("Signed in as {}.", user.name))?;

    Ok(Redirect::intended(studio::dashboard::show, ()))
}

pub async fn resend_code(session: Session) -> laravel::Result<Redirect> {
    let Some(value) = session.get::<String>("otp.identifier") else {
        return Ok(Redirect::to("/login"));
    };
    let Some(identifier) = otp::normalize(&value) else {
        return Ok(Redirect::to("/login"));
    };

    otp::send_code(&identifier, None).await?;

    inertia::flash("toast", format!("We sent a new code to {}.", identifier.label()))?;

    Ok(Redirect::to("/login/verify"))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}
