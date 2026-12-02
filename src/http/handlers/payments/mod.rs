pub mod bkash;
pub mod sandbox;
pub mod sslcommerz;
pub mod stripe;

use laravel::auth::Authenticated;
use laravel::http::IntoResponse;
use laravel::inertia;
use laravel::prelude::*;
use serde::Serialize;

use crate::config::Payments;
use crate::models::{PaymentIntent, PaymentProvider, User};

#[derive(Serialize)]
pub struct ProviderOption {
    pub value: String,
    pub label: String,
    pub mode: String,
    pub configured: bool,
    pub sandbox: bool,
}

pub fn provider_options() -> Vec<ProviderOption> {
    let config = laravel::config();
    let payments = config.section::<Payments>();

    payments
        .provider_slugs()
        .into_iter()
        .filter_map(|slug| PaymentProvider::from_slug(&slug))
        .map(|provider| ProviderOption {
            value: provider.slug().to_owned(),
            label: provider.label().to_owned(),
            mode: payments.provider_mode(provider).to_owned(),
            configured: match provider {
                PaymentProvider::Bkash => payments.bkash_configured(),
                PaymentProvider::Sslcommerz => payments.sslcommerz_configured(),
                PaymentProvider::Stripe => payments.stripe_configured(),
            },
            sandbox: payments.sandbox_enabled(),
        })
        .collect()
}

#[laravel::input]
#[validate(authenticated)]
pub struct StartTopUp {
    #[validate(required, one_of("bkash", "sslcommerz", "stripe"))]
    pub provider: String,
    #[validate(required, min_value(100), max_value(100_000))]
    pub amount: i64,
}

pub async fn start_topup(
    user: Authenticated<User>,
    Valid(input): Valid<StartTopUp>,
) -> laravel::Result<laravel::http::Response> {
    laravel::rate_limit::attempt(
        &format!("wallet:top-ups:{}", user.id),
        laravel::rate_limit::Limit::per_hour(20),
    )
    .await??;

    let Some(provider) = PaymentProvider::from_slug(&input.provider) else {
        return Err(laravel::validation::InvalidInput::new()
            .with("provider", "Choose a supported payment provider.")
            .into());
    };

    let amount_cents = input
        .amount
        .checked_mul(100)
        .ok_or_else(|| laravel::Error::msg("the top-up amount is too large"))?;
    let intent = crate::services::payments::start(&user, provider, amount_cents).await?;
    let url = intent
        .checkout_url
        .clone()
        .ok_or_else(|| laravel::Error::msg("the payment provider did not return a checkout URL"))?;

    if url.starts_with("http://") || url.starts_with("https://") {
        let response = inertia::location(url)?;

        Ok(response.into_response())
    } else {
        Ok(Redirect::to(url).into_response())
    }
}

pub async fn recent(user_id: i64) -> laravel::Result<Vec<PaymentIntent>> {
    PaymentIntent::query()
        .filter(PaymentIntent::user_id.eq(user_id))
        .order_by(PaymentIntent::created_at.desc())
        .limit(10)
        .get()
        .await
}
