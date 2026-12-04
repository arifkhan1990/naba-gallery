use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::Page as InertiaPage;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage::FileResponse;

use crate::actions::merch::{orders, returns};
use crate::models::{
    MerchFulfillment, MerchOrder, MerchOrderItem, MerchOrderStatus, MerchReturn, MerchReturnKind, MerchReturnStatus,
    User,
};

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Your merchandise orders"));

    let orders = MerchOrder::query()
        .filter(MerchOrder::user_id.eq(user.id))
        .with(MerchOrder::items)
        .order_by(MerchOrder::created_at.desc())
        .order_by(MerchOrder::id.desc())
        .paginate(12)
        .await?
        .with_query_string();

    Ok(inertia::render("Merch/Orders/Index", props! { orders }))
}

pub async fn show(merch_order: MerchOrder, user: Authenticated<User>) -> laravel::Result<Page> {
    laravel::abort_unless(merch_order.user_id == user.id || user.is_admin, 404)?;

    head::merge(Head::new().title(format!("Order {}", merch_order.reference)));

    let order = MerchOrder::query()
        .with((MerchOrder::items, MerchOrder::fulfillments))
        .find_or_fail(merch_order.id)
        .await?;
    let can_cancel = order.status.can_cancel_before_production();
    let returns = MerchReturn::query()
        .filter(MerchReturn::order_id.eq(order.id))
        .order_by(MerchReturn::created_at.desc())
        .get()
        .await?;
    let can_request_return = order.status == MerchOrderStatus::Delivered
        && order
            .delivered_at
            .is_some_and(|delivered| delivered > laravel::now().minus(14.days()).timestamp())
        && !returns.iter().any(|entry| entry.status == MerchReturnStatus::Requested);

    Ok(inertia::render(
        "Merch/Orders/Show",
        props! {
            order,
            can_cancel,
            returns,
            can_request_return,
        },
    ))
}

pub async fn invoice(merch_order: MerchOrder, user: Authenticated<User>) -> laravel::Result<InertiaPage> {
    laravel::abort_unless(merch_order.user_id == user.id || user.is_admin, 404)?;

    head::merge(Head::new().title(format!("Invoice {}", merch_order.reference)));

    let order = MerchOrder::query()
        .with(MerchOrder::items)
        .find_or_fail(merch_order.id)
        .await?;
    let config = laravel::config();

    Ok(inertia::render(
        "Merch/Invoice",
        props! {
            order,
            seller_name => config.app.name.clone(),
            seller_url => config.app.url.clone(),
        },
    ))
}

pub async fn destroy(merch_order: MerchOrder, user: Authenticated<User>) -> laravel::Result<Redirect> {
    laravel::abort_unless(merch_order.user_id == user.id, 404)?;

    let mut order = merch_order;
    orders::cancel(&mut order, Some("Cancelled by the customer")).await?;

    inertia::flash("toast", "Order cancelled and refunded to your wallet.")?;

    Ok(Redirect::to(format!("/merch/orders/{}", order.reference)))
}

pub fn status_label(status: MerchOrderStatus) -> &'static str {
    status.label()
}

pub async fn print_file(Params(token): Params<String>) -> laravel::Result<FileResponse> {
    let fulfillment = MerchFulfillment::query()
        .filter(MerchFulfillment::download_token.eq(&token))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let expires = fulfillment.download_expires_at.ok_or_else(|| laravel::abort(404))?;

    laravel::abort_unless(expires > laravel::now().timestamp(), 404)?;

    let item = MerchOrderItem::query()
        .filter(MerchOrderItem::order_id.eq(fulfillment.order_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let path = item.print_file_path.ok_or_else(|| laravel::abort(404))?;
    let config = laravel::config();
    let merch = config.section::<crate::config::Merch>();

    Ok(laravel::storage::disk(&merch.print_disk)?
        .download(&path)?
        .name(format!("naba-{}.png", fulfillment.order_id)))
}

#[laravel::input]
#[validate(authenticated)]
pub struct RequestReturn {
    #[validate(required, one_of("refund", "replacement"))]
    pub kind: String,
    #[validate(required, min_length(10), max_length(2000))]
    pub reason: String,
    #[validate(max_length(2000))]
    pub evidence: Option<String>,
}

pub async fn store_return(
    merch_order: MerchOrder,
    user: Authenticated<User>,
    Valid(input): Valid<RequestReturn>,
) -> laravel::Result<Redirect> {
    let kind = match input.kind.as_str() {
        "replacement" => MerchReturnKind::Replacement,
        _ => MerchReturnKind::Refund,
    };

    returns::request(
        &user,
        &merch_order,
        returns::NewReturn {
            kind,
            reason: input.reason,
            evidence: input.evidence,
        },
    )
    .await?;

    inertia::flash("toast", "Return request sent. The studio will review it.")?;

    Ok(Redirect::back())
}
