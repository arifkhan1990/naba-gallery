use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::merch::returns;
use crate::models::{MerchReturn, MerchReturnStatus};

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("Merch returns"));

    let pending = MerchReturn::query()
        .filter(MerchReturn::status.eq(MerchReturnStatus::Requested))
        .with((MerchReturn::order, MerchReturn::user))
        .order_by(MerchReturn::requested_at)
        .get()
        .await?;
    let recent = MerchReturn::query()
        .filter(MerchReturn::status.ne(MerchReturnStatus::Requested))
        .with((MerchReturn::order, MerchReturn::user))
        .order_by(MerchReturn::resolved_at.desc())
        .limit(40)
        .get()
        .await?;

    Ok(inertia::render("Admin/Merch/Returns", props! { pending, recent }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateReturn {
    #[validate(required, one_of("refund", "replacement", "reject"))]
    pub action: String,
    #[validate(max_length(1000))]
    pub admin_note: Option<String>,
}

pub async fn update(merch_return: MerchReturn, Valid(input): Valid<UpdateReturn>) -> laravel::Result<Redirect> {
    let mut merch_return = merch_return;

    match input.action.as_str() {
        "refund" => returns::approve_refund(&mut merch_return, input.admin_note.as_deref()).await?,
        "replacement" => returns::approve_replacement(&mut merch_return, input.admin_note.as_deref()).await?,
        _ => returns::reject(&mut merch_return, input.admin_note.as_deref().unwrap_or_default()).await?,
    }

    inertia::flash("toast", "Return request updated.")?;

    Ok(Redirect::back())
}
