use laravel::inertia;
use laravel::prelude::*;

use crate::config::Payments;
use crate::models::{PaymentIntent, PaymentProvider, PaymentStatus};
use crate::services::payments::{self, sslcommerz};

#[laravel::input]
#[validate(anyone)]
pub struct SslcommerzCallback {
    #[validate(required, max_length(64))]
    pub tran_id: String,
    #[validate(max_length(120))]
    pub val_id: Option<String>,
    #[validate(max_length(40))]
    pub status: Option<String>,
    #[validate(max_length(40))]
    pub amount: Option<String>,
    #[validate(max_length(3))]
    pub currency: Option<String>,
    #[validate(max_length(120))]
    pub bank_tran_id: Option<String>,
}

pub async fn success(Valid(callback): Valid<SslcommerzCallback>) -> laravel::Result<Redirect> {
    complete(callback).await
}

pub async fn fail(Valid(callback): Valid<SslcommerzCallback>) -> laravel::Result<Redirect> {
    fail_payment(callback, false).await
}

pub async fn cancel(Valid(callback): Valid<SslcommerzCallback>) -> laravel::Result<Redirect> {
    fail_payment(callback, true).await
}

pub async fn ipn(Valid(callback): Valid<SslcommerzCallback>) -> laravel::Result<&'static str> {
    let tran_id = callback.tran_id.clone();
    let intent = PaymentIntent::query()
        .filter(PaymentIntent::reference.eq(&tran_id))
        .first()
        .await?;

    let Some(mut intent) = intent else {
        return Ok("OK");
    };

    if intent.provider != PaymentProvider::Sslcommerz {
        return Ok("OK");
    }

    if intent.status.is_open() {
        let config = laravel::config();
        let settings = config.section::<Payments>();

        if let Some(val_id) = callback.val_id.as_deref().filter(|value| !value.is_empty())
            && let Ok(validation) = sslcommerz::validate(settings, val_id).await
            && sslcommerz::paid(&validation, intent.amount_cents)
        {
            payments::mark_paid(
                &mut intent,
                callback.bank_tran_id.clone().unwrap_or_else(|| tran_id.clone()),
                sslcommerz::payload(&validation),
            )
            .await?;
        }
    }

    Ok("OK")
}

async fn complete(callback: SslcommerzCallback) -> laravel::Result<Redirect> {
    let intent = PaymentIntent::query()
        .filter(PaymentIntent::reference.eq(&callback.tran_id))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("This SSLCommerz payment was not found."))?;

    laravel::abort_unless(intent.provider == PaymentProvider::Sslcommerz, 404)?;

    if intent.status == PaymentStatus::Succeeded {
        inertia::flash("toast", "This SSLCommerz payment is already complete.")?;

        return Ok(Redirect::to("/studio/wallet"));
    }

    if !intent.is_open() {
        inertia::flash("toast", "This SSLCommerz payment is no longer open.")?;

        return Ok(Redirect::to("/studio/wallet"));
    }

    let config = laravel::config();
    let settings = config.section::<Payments>();
    let mut intent = intent;

    let Some(val_id) = callback.val_id.as_deref().filter(|value| !value.is_empty()) else {
        payments::mark_failed(&mut intent, serde_json::json!({ "status": "missing_val_id" })).await?;
        inertia::flash("toast", "SSLCommerz did not return a validation ID.")?;

        return Ok(Redirect::to("/studio/wallet"));
    };

    let validation = match sslcommerz::validate(settings, val_id).await {
        Ok(validation) => validation,
        Err(error) => {
            tracing::warn!(
                val_id = %val_id,
                %error,
                "SSLCommerz validation failed; the payment intent stays open for a retry"
            );
            inertia::flash(
                "toast",
                "We could not confirm this SSLCommerz payment yet. Refresh in a moment.",
            )?;

            return Ok(Redirect::to("/studio/wallet"));
        }
    };

    if sslcommerz::paid(&validation, intent.amount_cents) {
        payments::mark_paid(
            &mut intent,
            callback
                .bank_tran_id
                .clone()
                .unwrap_or_else(|| callback.tran_id.clone()),
            sslcommerz::payload(&validation),
        )
        .await?;
        inertia::flash("toast", "SSLCommerz payment received. Funds added to your wallet.")?;
    } else {
        payments::mark_failed(&mut intent, sslcommerz::payload(&validation)).await?;
        inertia::flash("toast", "SSLCommerz did not validate the payment. No funds were added.")?;
    }

    Ok(Redirect::to("/studio/wallet"))
}

async fn fail_payment(callback: SslcommerzCallback, cancelled: bool) -> laravel::Result<Redirect> {
    let intent = PaymentIntent::query()
        .filter(PaymentIntent::reference.eq(&callback.tran_id))
        .first()
        .await?;

    if let Some(mut intent) = intent
        && intent.provider == PaymentProvider::Sslcommerz
        && intent.status.is_open()
    {
        let payload = serde_json::json!({
            "status": callback.status,
            "amount": callback.amount,
            "currency": callback.currency,
        });

        if cancelled {
            payments::mark_cancelled(&mut intent, payload).await?;
            inertia::flash("toast", "SSLCommerz checkout was cancelled.")?;
        } else {
            payments::mark_failed(&mut intent, payload).await?;
            inertia::flash("toast", "SSLCommerz checkout failed. No funds were added.")?;
        }
    }

    Ok(Redirect::to("/studio/wallet"))
}
