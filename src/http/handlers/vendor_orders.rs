use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage::FileResponse;

use crate::actions::merch::{fulfillment, orders};
use crate::models::{
    FulfillmentStatus, MerchFulfillment, MerchOrder, MerchOrderItem, MerchOrderStatus, MerchVendor, User,
};

async fn vendor_for(user: &User) -> laravel::Result<MerchVendor> {
    MerchVendor::query()
        .filter(MerchVendor::user_id.eq(user.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

async fn authorize(order: MerchOrder, user: Authenticated<User>) -> laravel::Result<(MerchOrder, MerchVendor)> {
    let vendor = vendor_for(&user).await?;

    laravel::abort_unless(order.vendor_id == Some(vendor.id) || user.is_admin, 404)?;

    Ok((order, vendor))
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Print queue"));

    let vendor = vendor_for(&user).await?;
    let orders = MerchOrder::query()
        .filter(MerchOrder::vendor_id.eq(vendor.id))
        .with(MerchOrder::items)
        .order_by(MerchOrder::created_at.desc())
        .order_by(MerchOrder::id.desc())
        .paginate(20)
        .await?
        .with_query_string();

    Ok(inertia::render("Vendor/Orders/Index", props! { vendor, orders }))
}

pub async fn show(merch_order: MerchOrder, user: Authenticated<User>) -> laravel::Result<Page> {
    let (order, vendor) = authorize(merch_order, user).await?;

    head::merge(Head::new().title(format!("Order {}", order.reference)));

    let order = MerchOrder::query()
        .with((MerchOrder::items, MerchOrder::fulfillments))
        .find_or_fail(order.id)
        .await?;

    Ok(inertia::render("Vendor/Orders/Show", props! { order, vendor }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateOrder {
    #[validate(required, one_of("in_production", "shipped", "delivered"))]
    pub status: String,
    #[validate(max_length(80))]
    pub courier: Option<String>,
    #[validate(max_length(120))]
    pub tracking_number: Option<String>,
    #[validate(max_length(500))]
    pub tracking_url: Option<String>,
    #[serde(default)]
    pub payment_collected: bool,
}

pub async fn update(
    merch_order: MerchOrder,
    user: Authenticated<User>,
    Valid(input): Valid<UpdateOrder>,
) -> laravel::Result<Redirect> {
    let (mut order, vendor) = authorize(merch_order, user).await?;
    let mut fulfillments = MerchFulfillment::query()
        .filter(MerchFulfillment::order_id.eq(order.id))
        .get()
        .await?;

    match input.status.as_str() {
        "in_production" => {
            orders::mark_in_production(&mut order).await?;
            for fulfillment in &mut fulfillments {
                fulfillment::mark_in_production(fulfillment).await?;
            }
        }
        "shipped" => {
            orders::mark_shipped(
                &mut order,
                input.courier.as_deref().unwrap_or_default(),
                input.tracking_number.as_deref().unwrap_or_default(),
                input.tracking_url.as_deref(),
            )
            .await?;
            for fulfillment in &mut fulfillments {
                fulfillment::mark_shipped(fulfillment).await?;
            }
        }
        _ => {
            orders::mark_delivered(&mut order).await?;

            if input.payment_collected {
                orders::collect_payment(&mut order).await?;
            }

            for fulfillment in &mut fulfillments {
                fulfillment::mark_delivered(fulfillment).await?;
            }
        }
    }

    inertia::flash("toast", format!("{} updated.", vendor.name))?;

    Ok(Redirect::back())
}

pub async fn print_file(merch_order: MerchOrder, user: Authenticated<User>) -> laravel::Result<FileResponse> {
    authorize(merch_order.clone(), user).await?;
    let order = merch_order;

    let item = MerchOrderItem::query()
        .filter(MerchOrderItem::order_id.eq(order.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let path = item.print_file_path.ok_or_else(|| laravel::abort(404))?;
    let config = laravel::config();
    let merch = config.section::<crate::config::Merch>();
    let disk = laravel::storage::disk(&merch.print_disk)?;

    Ok(disk
        .download(&path)?
        .name(format!("{}-{}.png", order.reference, item.id)))
}

pub fn open_status(status: FulfillmentStatus) -> bool {
    matches!(
        status,
        FulfillmentStatus::Queued | FulfillmentStatus::Submitted | FulfillmentStatus::InProduction
    )
}

pub fn order_open(order: &MerchOrder) -> bool {
    matches!(
        order.status,
        MerchOrderStatus::Paid | MerchOrderStatus::InProduction | MerchOrderStatus::Shipped
    )
}
