use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::wallets;
use crate::models::{PayoutRequest, PayoutStatus};

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("Payouts"));

    let pending = PayoutRequest::query()
        .filter(PayoutRequest::status.eq(PayoutStatus::Pending))
        .with(PayoutRequest::user)
        .order_by(PayoutRequest::requested_at)
        .get()
        .await?;

    let recent = PayoutRequest::query()
        .filter(PayoutRequest::status.ne(PayoutStatus::Pending))
        .with(PayoutRequest::user)
        .order_by(PayoutRequest::processed_at.desc())
        .limit(40)
        .get()
        .await?;

    Ok(inertia::render("Admin/Payouts/Index", props! { pending, recent }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePayout {
    #[validate(required, one_of("paid", "rejected"))]
    pub status: String,
    #[validate(max_length(500))]
    pub admin_note: Option<String>,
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
                processed_at: Some(laravel::now()),
            })
            .await?;
        }
        _ => {
            wallets::refund_withdrawal(&payout, input.admin_note.as_deref().unwrap_or("Payout rejected")).await?;
            update!(payout {
                status: PayoutStatus::Rejected,
                admin_note: input.admin_note.clone(),
                processed_at: Some(laravel::now()),
            })
            .await?;
        }
    }

    inertia::flash("toast", "Payout updated.")?;

    Ok(Redirect::back())
}
