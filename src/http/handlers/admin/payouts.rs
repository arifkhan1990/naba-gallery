use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::wallets;
use crate::models::{PayoutRequest, PayoutStatus};

#[derive(Serialize)]
struct PayoutStats {
    pending_cents: i64,
    paid_cents: i64,
    pending_count: u64,
    paid_count: u64,
    currency: String,
}

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("Payouts"));

    let pending = PayoutRequest::query()
        .filter(PayoutRequest::status.eq(PayoutStatus::Pending))
        .with(PayoutRequest::user)
        .order_by(PayoutRequest::requested_at)
        .get()
        .await?;

    let pending_cents = PayoutRequest::query()
        .filter(PayoutRequest::status.eq(PayoutStatus::Pending))
        .sum(PayoutRequest::amount_cents)
        .await?
        .unwrap_or(0);
    let paid_cents = PayoutRequest::query()
        .filter(PayoutRequest::status.eq(PayoutStatus::Paid))
        .sum(PayoutRequest::amount_cents)
        .await?
        .unwrap_or(0);
    let stats = PayoutStats {
        pending_cents,
        paid_cents,
        pending_count: pending.len() as u64,
        paid_count: PayoutRequest::query()
            .filter(PayoutRequest::status.eq(PayoutStatus::Paid))
            .count()
            .await?,
        currency: laravel::config()
            .section::<crate::config::Money>()
            .base_currency()
            .to_owned(),
    };

    let recent = PayoutRequest::query()
        .filter(PayoutRequest::status.ne(PayoutStatus::Pending))
        .with(PayoutRequest::user)
        .order_by(PayoutRequest::processed_at.desc())
        .limit(40)
        .get()
        .await?;

    let config = laravel::config();
    let aml_threshold_cents = config.section::<crate::config::Money>().aml_review_cents;

    Ok(inertia::render(
        "Admin/Payouts/Index",
        props! { pending, recent, stats, aml_threshold_cents },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePayout {
    #[validate(required, one_of("paid", "rejected"))]
    pub status: String,
    #[validate(max_length(500))]
    pub admin_note: Option<String>,
    #[validate(max_length(120))]
    pub admin_reference: Option<String>,
}

pub async fn update(payout: PayoutRequest, Valid(input): Valid<UpdatePayout>) -> laravel::Result<Redirect> {
    if !matches!(payout.status, PayoutStatus::Pending) {
        invalid!(status => "This payout has already been processed.");
    }

    let mut payout = payout;

    match input.status.as_str() {
        "paid" => {
            wallets::mark_withdrawal_paid(&payout).await?;
            update!(payout {
                status: PayoutStatus::Paid,
                admin_note: input.admin_note.clone(),
                admin_reference: input.admin_reference.clone(),
                processed_at: Some(laravel::now()),
            })
            .await?;
        }
        _ => {
            wallets::refund_withdrawal(&payout, input.admin_note.as_deref().unwrap_or("Payout rejected")).await?;
            update!(payout {
                status: PayoutStatus::Rejected,
                admin_note: input.admin_note.clone(),
                admin_reference: input.admin_reference.clone(),
                processed_at: Some(laravel::now()),
            })
            .await?;
        }
    }

    inertia::flash("toast", "Payout updated.")?;

    Ok(Redirect::back())
}
