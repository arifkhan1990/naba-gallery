use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use serde::Serialize;

use crate::actions::wallets;
use crate::config::Money;
use crate::http::handlers::payments;
use crate::models::{PayoutMethod, PayoutRequest, User, WalletTransaction, WalletTransactionKind};

#[derive(Serialize)]
struct WalletSummary {
    balance_cents: i64,
    held_cents: i64,
    available_cents: i64,
    currency: String,
}

pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Wallet"));

    let wallet = wallets::ensure(user.id).await?;

    let transactions = WalletTransaction::query()
        .filter(WalletTransaction::user_id.eq(user.id))
        .order_by(WalletTransaction::created_at.desc())
        .paginate(25)
        .await?
        .with_query_string();

    let payouts = PayoutRequest::query()
        .filter(PayoutRequest::user_id.eq(user.id))
        .order_by(PayoutRequest::created_at.desc())
        .limit(10)
        .get()
        .await?;

    let summary = WalletSummary {
        balance_cents: wallet.balance_cents,
        held_cents: wallet.held_cents,
        available_cents: wallet.available_cents(),
        currency: wallet.currency,
    };
    let payment_intents = payments::recent(user.id).await?;
    let payment_providers = payments::provider_options();

    Ok(inertia::render(
        "Studio/Wallet",
        props! {
            wallet => summary,
            transactions,
            payouts,
            payment_intents,
            payment_providers,
            money => crate::services::money::settings(),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct DemoTopUp {
    #[validate(required, min_value(10), max_value(5000))]
    pub amount: i64,
}

pub async fn top_up(user: Authenticated<User>, Valid(input): Valid<DemoTopUp>) -> laravel::Result<Redirect> {
    let config = laravel::config();
    let money = config.section::<Money>();

    if !money.demo_topups_enabled() {
        return Err(laravel::validation::InvalidInput::new()
            .with("amount", "Top-ups are not available on this deployment yet.")
            .into());
    }

    rate_limit::attempt(&format!("wallet:topup:{}", user.id), Limit::per_hour(10)).await??;

    let amount_cents = input
        .amount
        .checked_mul(100)
        .ok_or_else(|| laravel::Error::msg("the amount is too large"))?;

    wallets::credit(
        user.id,
        amount_cents,
        WalletTransactionKind::TopUp,
        Some(("demo_topup", 0)),
        Some("Local demo top-up".to_owned()),
    )
    .await?;

    inertia::flash("toast", "Demo funds added to your wallet.")?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct RequestPayout {
    #[validate(required, min_value(1))]
    pub amount: i64,
    #[validate(required, one_of("bkash", "nagad", "bank"))]
    pub method: String,
    #[validate(required, min_length(4), max_length(120))]
    pub destination: String,
}

pub async fn request_payout(
    user: Authenticated<User>,
    Valid(input): Valid<RequestPayout>,
) -> laravel::Result<Redirect> {
    let method = match input.method.as_str() {
        "bkash" => PayoutMethod::Bkash,
        "nagad" => PayoutMethod::Nagad,
        _ => PayoutMethod::Bank,
    };

    let amount_cents = input
        .amount
        .checked_mul(100)
        .ok_or_else(|| laravel::Error::msg("the amount is too large"))?;

    wallets::request_withdrawal(&user, amount_cents, method, &input.destination).await?;

    inertia::flash("toast", "Withdrawal requested. The team will review it shortly.")?;

    Ok(Redirect::back())
}
