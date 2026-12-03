pub mod bkash;
pub mod sslcommerz;
pub mod stripe;

use laravel::model::{create, update};
use serde_json::json;

use crate::actions::wallets;
use crate::config::Money;
use crate::models::{PaymentIntent, PaymentProvider, PaymentStatus, User, WalletTransaction, WalletTransactionKind};
use crate::services::money;

pub struct Checkout {
    pub external_id: String,
    pub url: String,
    pub payload: serde_json::Value,
}

pub async fn start(user: &User, provider: PaymentProvider, amount_cents: i64) -> laravel::Result<PaymentIntent> {
    if amount_cents <= 0 {
        return Err(invalid("amount", "Enter a top-up amount."));
    }

    let config = laravel::config();
    let payments = config.section::<crate::config::Payments>();
    let money = config.section::<Money>();

    if !payments.provider_slugs().contains(&provider.slug().to_owned()) {
        return Err(invalid("provider", "That payment provider is not enabled."));
    }

    let (provider_amount_cents, provider_currency) = provider_amount(provider, amount_cents, payments, money)?;

    if provider == PaymentProvider::Stripe && provider_amount_cents < 50 {
        return Err(invalid(
            "amount",
            "The converted Stripe amount is below the minimum charge. Increase the top-up amount.",
        ));
    }

    let reference = format!("pi_{}", laravel::str::random(24));
    let mut intent = create!(PaymentIntent {
        user_id: user.id,
        provider,
        reference,
        amount_cents,
        provider_amount_cents,
        provider_currency,
        status: PaymentStatus::Pending,
        external_id: None::<String>,
        checkout_url: None::<String>,
        payload: None::<serde_json::Value>,
        paid_at: None::<laravel::time::Timestamp>,
    })
    .await?;

    let configured = match provider {
        PaymentProvider::Bkash => payments.bkash_configured(),
        PaymentProvider::Sslcommerz => payments.sslcommerz_configured(),
        PaymentProvider::Stripe => payments.stripe_configured(),
    };

    let checkout = if configured {
        let result = match provider {
            PaymentProvider::Bkash => bkash::create(&intent, user, payments).await,
            PaymentProvider::Sslcommerz => sslcommerz::create(&intent, user, payments).await,
            PaymentProvider::Stripe => stripe::create(&intent, user, payments).await,
        };

        match result {
            Ok(checkout) => checkout,
            Err(error) => {
                mark_failed(&mut intent, json!({ "error": error.to_string() })).await?;

                return Err(invalid(
                    "provider",
                    format!("{} checkout could not be started. Please try again.", provider.label()),
                ));
            }
        }
    } else if payments.sandbox_enabled() {
        Checkout {
            external_id: format!("sandbox-{}", intent.reference),
            url: format!("/payments/sandbox/{}", intent.reference),
            payload: json!({ "mode": "local_sandbox" }),
        }
    } else {
        mark_failed(&mut intent, json!({ "error": "provider_not_configured" })).await?;

        return Err(invalid(
            "provider",
            format!("{} is not configured on this deployment.", provider.label()),
        ));
    };

    update!(intent {
        status: PaymentStatus::Processing,
        external_id: Some(checkout.external_id),
        checkout_url: Some(checkout.url),
        payload: Some(checkout.payload),
    })
    .await?;

    Ok(intent)
}

pub async fn mark_paid(
    intent: &mut PaymentIntent,
    external_id: String,
    payload: serde_json::Value,
) -> laravel::Result<()> {
    let intent_id = intent.id;

    laravel::db::transaction_with_attempts(3, async |_| {
        let mut locked = PaymentIntent::query()
            .filter(PaymentIntent::id.eq(intent_id))
            .lock_for_update()
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("The payment intent no longer exists."))?;

        if locked.status == PaymentStatus::Succeeded {
            return Ok(locked);
        }

        if !locked.status.is_open() {
            return Err(laravel::Error::msg("This payment is no longer open."));
        }

        let already_credited = WalletTransaction::query()
            .filter(WalletTransaction::reference_type.eq("payment_intent"))
            .filter(WalletTransaction::reference_id.eq(locked.id))
            .exists()
            .await?;

        update!(locked {
            status: PaymentStatus::Succeeded,
            external_id: Some(external_id),
            payload: Some(payload),
            paid_at: Some(laravel::now()),
        })
        .await?;

        if !already_credited {
            wallets::credit(
                locked.user_id,
                locked.amount_cents,
                WalletTransactionKind::TopUp,
                Some(("payment_intent", locked.id)),
                Some(format!("{} wallet top-up", locked.provider.label())),
            )
            .await?;
        }

        Ok(locked)
    })
    .await?;

    Ok(())
}

pub async fn mark_failed(intent: &mut PaymentIntent, payload: serde_json::Value) -> laravel::Result<()> {
    conclude(intent.id, PaymentStatus::Failed, payload).await
}

pub async fn mark_cancelled(intent: &mut PaymentIntent, payload: serde_json::Value) -> laravel::Result<()> {
    conclude(intent.id, PaymentStatus::Cancelled, payload).await
}

/// Close an open intent from a stale copy without overwriting a payment that already succeeded.
/// Callbacks can arrive out of order, so the status must be re-read under a row lock.
async fn conclude(intent_id: i64, status: PaymentStatus, payload: serde_json::Value) -> laravel::Result<()> {
    laravel::db::transaction_with_attempts(3, async |_| {
        let Some(mut locked) = PaymentIntent::query()
            .filter(PaymentIntent::id.eq(intent_id))
            .lock_for_update()
            .first()
            .await?
        else {
            return Ok(());
        };

        if !locked.status.is_open() {
            return Ok(());
        }

        update!(locked {
            status,
            payload: Some(payload.clone()),
        })
        .await?;

        Ok(())
    })
    .await
}

pub fn provider_amount(
    provider: PaymentProvider,
    amount_cents: i64,
    payments: &crate::config::Payments,
    money: &Money,
) -> laravel::Result<(i64, String)> {
    match provider {
        PaymentProvider::Bkash | PaymentProvider::Sslcommerz => {
            let base = money.base_currency();

            if !base.eq_ignore_ascii_case("BDT") {
                return Err(laravel::Error::msg("bKash and SSLCommerz require a BDT ledger"));
            }

            Ok((amount_cents, "BDT".to_owned()))
        }
        PaymentProvider::Stripe => {
            let currency = payments.stripe_currency();
            let base = money.base_currency();

            if currency.eq_ignore_ascii_case(base) {
                return Ok((amount_cents, currency));
            }

            if currency.eq_ignore_ascii_case("USD") && base.eq_ignore_ascii_case("BDT") {
                return Ok((money::usd_cents(amount_cents, money.usd_rate), currency));
            }

            Err(laravel::Error::msg(
                "Stripe needs a supported provider currency or a configured conversion",
            ))
        }
    }
}

pub fn decimal_amount(cents: i64) -> String {
    format!("{:.2}", cents as f64 / 100.0)
}

pub fn same_amount(expected_cents: i64, actual: &str) -> bool {
    let Ok(actual) = actual.trim().replace(',', "").parse::<f64>() else {
        return false;
    };
    let actual_cents = (actual * 100.0).round() as i64;

    actual_cents == expected_cents
}

pub fn app_url(path: &str) -> String {
    format!(
        "{}{}",
        laravel::config().app.url.trim_end_matches('/'),
        if path.starts_with('/') {
            path.to_owned()
        } else {
            format!("/{path}")
        }
    )
}

fn invalid(field: &str, message: impl Into<String>) -> laravel::Error {
    laravel::validation::InvalidInput::new().with(field, message).into()
}
