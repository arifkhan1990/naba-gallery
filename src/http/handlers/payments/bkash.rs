use laravel::inertia;
use laravel::prelude::*;

use crate::config::Payments;
use crate::models::{PaymentIntent, PaymentProvider, PaymentStatus};
use crate::services::payments::{self, bkash};

#[laravel::query]
pub struct BkashCallback {
    #[serde(rename = "paymentID")]
    pub payment_id: Option<String>,
    pub status: Option<String>,
}

pub async fn callback(Query(callback): Query<BkashCallback>) -> laravel::Result<Redirect> {
    let Some(payment_id) = callback.payment_id.filter(|value| !value.is_empty()) else {
        return Ok(Redirect::to("/studio/wallet"));
    };

    let intent = PaymentIntent::query()
        .filter(PaymentIntent::external_id.eq(&payment_id))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("This bKash payment was not found."))?;

    laravel::abort_unless(intent.provider == PaymentProvider::Bkash, 404)?;

    if intent.status == PaymentStatus::Succeeded {
        inertia::flash("toast", "This bKash payment is already complete.")?;

        return Ok(Redirect::to("/studio/wallet"));
    }

    if !intent.is_open() {
        inertia::flash("toast", "This bKash payment is no longer open.")?;

        return Ok(Redirect::to("/studio/wallet"));
    }

    let config = laravel::config();
    let settings = config.section::<Payments>();
    let mut intent = intent;
    let status = callback
        .status
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();

    if status == "cancel" {
        payments::mark_cancelled(&mut intent, serde_json::json!({ "status": "cancelled" })).await?;
        inertia::flash("toast", "bKash checkout was cancelled.")?;

        return Ok(Redirect::to("/studio/wallet"));
    }

    // bKash's redirect status is a hint; the execute response is the only authority on whether
    // money moved, so confirm every non-cancelled callback against it.
    match bkash::execute(settings, &payment_id).await {
        Ok(response) if bkash::paid(&response, intent.amount_cents) => {
            payments::mark_paid(&mut intent, payment_id, bkash::payload(&response)).await?;
            inertia::flash("toast", "bKash payment received. Funds added to your wallet.")?;
        }
        Ok(response) => {
            payments::mark_failed(&mut intent, bkash::payload(&response)).await?;
            inertia::flash("toast", "bKash did not confirm the payment. No funds were added.")?;
        }
        Err(error) => {
            tracing::warn!(
                payment_id = %payment_id,
                %error,
                "bKash execute failed; the payment intent stays open for a retry"
            );
            inertia::flash(
                "toast",
                "We could not confirm this bKash payment yet. Refresh in a moment.",
            )?;
        }
    }

    Ok(Redirect::to("/studio/wallet"))
}
