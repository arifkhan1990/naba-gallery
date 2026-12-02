use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::config::Payments;
use crate::models::{PaymentIntent, User};
use crate::services::payments;

pub async fn show(payment_intent: PaymentIntent, user: Authenticated<User>) -> laravel::Result<Page> {
    guard(&payment_intent, &user)?;

    if !payment_intent.is_open() {
        return Err(laravel::validation::InvalidInput::new()
            .with("payment", "This sandbox checkout has already been processed.")
            .into());
    }

    head::merge(Head::new().title("Sandbox checkout"));

    Ok(inertia::render("Payments/Sandbox", props! { intent => payment_intent }))
}

pub async fn approve(payment_intent: PaymentIntent, user: Authenticated<User>) -> laravel::Result<Redirect> {
    guard(&payment_intent, &user)?;

    let mut intent = payment_intent;
    let external_id = format!("sandbox-{}", intent.id);

    payments::mark_paid(
        &mut intent,
        external_id,
        json!({ "status": "approved", "mode": "local_sandbox" }),
    )
    .await?;

    inertia::flash("toast", "Sandbox payment approved. Funds added to your wallet.")?;

    Ok(Redirect::to("/studio/wallet"))
}

pub async fn fail(payment_intent: PaymentIntent, user: Authenticated<User>) -> laravel::Result<Redirect> {
    guard(&payment_intent, &user)?;

    let mut intent = payment_intent;
    payments::mark_failed(&mut intent, json!({ "status": "failed", "mode": "local_sandbox" })).await?;

    inertia::flash("toast", "Sandbox payment failed. No funds were added.")?;

    Ok(Redirect::to("/studio/wallet"))
}

pub async fn cancel(payment_intent: PaymentIntent, user: Authenticated<User>) -> laravel::Result<Redirect> {
    guard(&payment_intent, &user)?;

    let mut intent = payment_intent;
    payments::mark_cancelled(&mut intent, json!({ "status": "cancelled", "mode": "local_sandbox" })).await?;

    inertia::flash("toast", "Sandbox payment cancelled.")?;

    Ok(Redirect::to("/studio/wallet"))
}

fn guard(intent: &PaymentIntent, user: &User) -> laravel::Result<()> {
    let config = laravel::config();
    let settings = config.section::<Payments>();

    laravel::abort_unless(settings.sandbox_enabled(), 404)?;
    laravel::abort_unless(intent.user_id == user.id, 404)?;
    laravel::abort_unless(
        intent
            .external_id
            .as_deref()
            .is_some_and(|external_id| external_id.starts_with("sandbox-")),
        404,
    )?;

    Ok(())
}
