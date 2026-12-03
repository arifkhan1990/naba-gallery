use laravel::http::{Json, Request};
use laravel::inertia;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::Payments;
use crate::models::{PaymentIntent, PaymentProvider, PaymentStatus};
use crate::services::payments::{self, stripe};

#[laravel::query]
pub struct StripeReturn {
    pub session_id: Option<String>,
}

pub async fn return_page(Query(query): Query<StripeReturn>) -> laravel::Result<Redirect> {
    let Some(session_id) = query.session_id.filter(|value| !value.is_empty()) else {
        return Ok(Redirect::to("/studio/wallet"));
    };

    let intent = PaymentIntent::query()
        .filter(PaymentIntent::external_id.eq(&session_id))
        .first()
        .await?;

    let Some(mut intent) = intent else {
        inertia::flash("toast", "This Stripe checkout was not found.")?;

        return Ok(Redirect::to("/studio/wallet"));
    };

    laravel::abort_unless(intent.provider == PaymentProvider::Stripe, 404)?;

    if intent.status == PaymentStatus::Succeeded {
        inertia::flash("toast", "This Stripe payment is already complete.")?;

        return Ok(Redirect::to("/studio/wallet"));
    }

    if !intent.is_open() {
        inertia::flash("toast", "This Stripe payment is no longer open.")?;

        return Ok(Redirect::to("/studio/wallet"));
    }

    let config = laravel::config();
    let settings = config.section::<Payments>();

    if !settings.stripe_configured() {
        inertia::flash("toast", "Stripe is not configured on this deployment.")?;

        return Ok(Redirect::to("/studio/wallet"));
    }

    let session = match stripe::retrieve(settings, &session_id).await {
        Ok(session) => session,
        Err(error) => {
            tracing::warn!(
                session_id = %session_id,
                %error,
                "Stripe session lookup failed; the payment intent stays open for a retry"
            );
            inertia::flash(
                "toast",
                "We could not confirm this Stripe payment yet. Refresh in a moment.",
            )?;

            return Ok(Redirect::to("/studio/wallet"));
        }
    };

    if stripe::paid(&session, intent.provider_amount_cents, &intent.provider_currency) {
        payments::mark_paid(&mut intent, session_id, stripe::payload(&session)).await?;
        inertia::flash("toast", "Stripe payment received. Funds added to your wallet.")?;
    } else {
        inertia::flash("toast", "Stripe is still confirming this payment. Refresh in a moment.")?;
    }

    Ok(Redirect::to("/studio/wallet"))
}

pub async fn webhook(request: Request) -> laravel::Result<Json<Value>> {
    let config = laravel::config();
    let settings = config.section::<Payments>();
    let secret = settings
        .stripe_webhook_secret
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| laravel::Error::msg("Stripe webhook secret is not configured."))?;
    let signature = request
        .header("stripe-signature")
        .ok_or_else(|| laravel::Error::msg("The Stripe signature header is missing."))?;
    let payload = request
        .content()
        .ok_or_else(|| laravel::Error::msg("The Stripe webhook body is missing."))?;
    let now = laravel::now().timestamp().as_second();

    laravel::abort_unless(stripe::verify_signature(secret, signature, payload.as_ref(), now), 400)?;

    let event: Value = serde_json::from_slice(payload.as_ref())
        .map_err(|_| laravel::Error::msg("The Stripe webhook body is not valid JSON."))?;
    let event_type = event["type"].as_str().unwrap_or_default();

    if !matches!(event_type, "checkout.session.completed" | "payment_intent.succeeded") {
        return Ok(Json(json!({ "received": true })));
    }

    let object = &event["data"]["object"];
    let reference = object["client_reference_id"]
        .as_str()
        .or_else(|| object["metadata"]["reference"].as_str());

    let Some(reference) = reference else {
        return Ok(Json(json!({ "received": true })));
    };

    let intent = PaymentIntent::query()
        .filter(PaymentIntent::reference.eq(reference))
        .first()
        .await?;

    let Some(mut intent) = intent else {
        return Ok(Json(json!({ "received": true })));
    };

    if intent.provider != PaymentProvider::Stripe {
        return Ok(Json(json!({ "received": true })));
    }

    if intent.status == PaymentStatus::Succeeded {
        return Ok(Json(json!({ "received": true })));
    }

    if !intent.is_open() {
        return Ok(Json(json!({ "received": true })));
    }

    let Some(paid) = stripe::paid_event(&event, intent.provider_amount_cents, &intent.provider_currency) else {
        return Err(laravel::Error::msg(
            "The Stripe event amount or currency does not match the payment intent.",
        ));
    };

    payments::mark_paid(&mut intent, reference.to_owned(), paid).await?;

    Ok(Json(json!({ "received": true })))
}
