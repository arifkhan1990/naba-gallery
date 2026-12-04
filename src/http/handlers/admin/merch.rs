use laravel::head::{self, Head};
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::storage::FileResponse;
use serde::Serialize;

use crate::actions::merch::{fulfillment, orders};
use crate::jobs::SubmitMerchFulfillment;
use crate::models::{
    FulfillmentProvider, MerchFulfillment, MerchMarketConfig, MerchOrder, MerchOrderItem, MerchProduct, MerchRoyalty,
    MerchVariant, MerchVendor, User,
};

#[derive(Serialize)]
struct Financials {
    subtotal_cents: i64,
    cost_cents: i64,
    royalty_cents: i64,
    platform_fee_cents: i64,
    shipping_cents: i64,
    total_cents: i64,
    charge_cents: i64,
    charge_currency: String,
    currency: String,
}

pub async fn products() -> laravel::Result<Page> {
    head::merge(Head::new().title("Merch products"));

    let products = MerchProduct::query()
        .with((MerchProduct::variants, MerchProduct::market_configs))
        .order_by(MerchProduct::sort_order)
        .get()
        .await?;

    Ok(inertia::render("Admin/Merch/Products", props! { products }))
}

pub async fn edit_product(merch_product: MerchProduct) -> laravel::Result<Page> {
    head::merge(Head::new().title("Edit product"));

    let product = MerchProduct::query()
        .with((MerchProduct::variants, MerchProduct::market_configs))
        .find_or_fail(merch_product.id)
        .await?;

    Ok(inertia::render("Admin/Merch/EditProduct", props! { product }))
}

#[laravel::input(fills = MerchProduct)]
#[validate(authenticated)]
pub struct EditProduct {
    #[validate(required, min_length(2), max_length(140))]
    pub name: String,
    #[validate(max_length(180))]
    pub tagline: Option<String>,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    #[serde(default)]
    pub featured: bool,
    #[serde(default)]
    pub active: bool,
    #[fill(skip)]
    #[validate(image, max_kilobytes(5120))]
    pub mockup_image: Option<UploadedFile>,
    #[fill(skip)]
    pub print_x: Option<i32>,
    #[fill(skip)]
    pub print_y: Option<i32>,
    #[fill(skip)]
    pub print_width: Option<i32>,
    #[fill(skip)]
    pub print_height: Option<i32>,
    #[fill(skip)]
    pub print_px_width: Option<i32>,
    #[fill(skip)]
    pub print_px_height: Option<i32>,
}

pub async fn update_product(
    merch_product: MerchProduct,
    Valid(input): Valid<EditProduct>,
) -> laravel::Result<Redirect> {
    let mut product = merch_product;
    update!(product { ..&input }).await?;
    let mockup = input.mockup_image;

    for (field, value) in [
        ("print_x", input.print_x),
        ("print_y", input.print_y),
        ("print_width", input.print_width),
        ("print_height", input.print_height),
        ("print_px_width", input.print_px_width),
        ("print_px_height", input.print_px_height),
    ] {
        if let Some(value) = value {
            match field {
                "print_x" => update!(product { print_x: value }).await?,
                "print_y" => update!(product { print_y: value }).await?,
                "print_width" => update!(product { print_width: value }).await?,
                "print_height" => update!(product { print_height: value }).await?,
                "print_px_width" => update!(product { print_px_width: value }).await?,
                _ => update!(product { print_px_height: value }).await?,
            }
        }
    }

    if let Some(mockup) = mockup {
        let path = crate::services::storage::disk()?
            .put_file("merch/mockups", &mockup)
            .await?;
        update!(product {
            mockup_image_path: Some(path)
        })
        .await?;
    }

    inertia::flash("toast", "Product updated.")?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditMarket {
    #[validate(required, min_value(1))]
    pub base_price_cents: i64,
    #[validate(required, min_value(0))]
    pub unit_cost_cents: i64,
    #[validate(required, min_value(0))]
    pub shipping_cents: i64,
    #[validate(required, min_value(1), max_value(90))]
    pub estimated_days_min: i32,
    #[validate(required, min_value(1), max_value(180))]
    pub estimated_days_max: i32,
    #[serde(default)]
    pub active: bool,
}

pub async fn update_market(
    merch_market_config: MerchMarketConfig,
    Valid(input): Valid<EditMarket>,
) -> laravel::Result<Redirect> {
    let mut market = merch_market_config;

    if input.unit_cost_cents > input.base_price_cents {
        return Err(laravel::validation::InvalidInput::new()
            .with("unit_cost_cents", "Production cost cannot exceed the retail price.")
            .into());
    }

    update!(market {
        base_price_cents: input.base_price_cents,
        unit_cost_cents: input.unit_cost_cents,
        shipping_cents: input.shipping_cents,
        estimated_days_min: input.estimated_days_min,
        estimated_days_max: input.estimated_days_max,
        active: input.active,
    })
    .await?;

    inertia::flash("toast", "Market pricing updated.")?;

    Ok(Redirect::back())
}

pub async fn orders() -> laravel::Result<Page> {
    head::merge(Head::new().title("Merch orders"));

    let orders = MerchOrder::query()
        .with((MerchOrder::items, MerchOrder::user, MerchOrder::vendor))
        .order_by(MerchOrder::created_at.desc())
        .order_by(MerchOrder::id.desc())
        .paginate(20)
        .await?
        .with_query_string();

    Ok(inertia::render("Admin/Merch/Orders", props! { orders }))
}

pub async fn show_order(merch_order: MerchOrder) -> laravel::Result<Page> {
    head::merge(Head::new().title(format!("Order {}", merch_order.reference)));

    let order = MerchOrder::query()
        .with((
            MerchOrder::items,
            MerchOrder::user,
            MerchOrder::vendor,
            MerchOrder::fulfillments,
        ))
        .find_or_fail(merch_order.id)
        .await?;
    let royalties = MerchRoyalty::query()
        .filter(MerchRoyalty::order_id.eq(order.id))
        .with(MerchRoyalty::owner)
        .get()
        .await?;
    let vendors = MerchVendor::query()
        .filter(MerchVendor::active.eq(true))
        .order_by(MerchVendor::name)
        .get()
        .await?;
    let financials = Financials {
        subtotal_cents: order.subtotal_cents,
        cost_cents: order.cost_cents,
        royalty_cents: order.royalty_cents,
        platform_fee_cents: order.platform_fee_cents,
        shipping_cents: order.shipping_cents,
        total_cents: order.total_cents,
        charge_cents: order.charge_cents,
        charge_currency: order.charge_currency.clone(),
        currency: order.currency.clone(),
    };

    Ok(inertia::render(
        "Admin/Merch/Order",
        props! {
            order,
            royalties,
            financials,
            vendors,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateOrder {
    #[validate(required, one_of("in_production", "shipped", "delivered", "cancelled"))]
    pub status: String,
    pub vendor_id: Option<i64>,
    #[validate(max_length(80))]
    pub courier: Option<String>,
    #[validate(max_length(120))]
    pub tracking_number: Option<String>,
    #[validate(max_length(500))]
    pub tracking_url: Option<String>,
    #[serde(default)]
    pub payment_collected: bool,
}

pub async fn update_order(merch_order: MerchOrder, Valid(input): Valid<UpdateOrder>) -> laravel::Result<Redirect> {
    let mut order = merch_order;
    let mut fulfillments = crate::models::MerchFulfillment::query()
        .filter(crate::models::MerchFulfillment::order_id.eq(order.id))
        .get()
        .await?;

    if let Some(vendor_id) = input.vendor_id {
        let vendor = MerchVendor::find_or_fail(vendor_id).await?;

        update!(order {
            vendor_id: Some(vendor.id)
        })
        .await?;

        for fulfillment in &mut fulfillments {
            update!(fulfillment {
                vendor_id: Some(vendor.id),
                provider: FulfillmentProvider::LocalVendor,
            })
            .await?;
        }
    }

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
        "delivered" => {
            orders::mark_delivered(&mut order).await?;

            if input.payment_collected {
                orders::collect_payment(&mut order).await?;
            }

            for fulfillment in &mut fulfillments {
                fulfillment::mark_delivered(fulfillment).await?;
            }
        }
        _ => {
            orders::cancel(&mut order, Some("Cancelled by the studio")).await?;
        }
    }

    inertia::flash("toast", "Order updated.")?;

    Ok(Redirect::back())
}

pub async fn print_file(merch_order: MerchOrder) -> laravel::Result<FileResponse> {
    let order = merch_order;
    let item = MerchOrderItem::query()
        .filter(MerchOrderItem::order_id.eq(order.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let path = item.print_file_path.ok_or_else(|| laravel::abort(404))?;
    let config = laravel::config();
    let merch = config.section::<crate::config::Merch>();

    Ok(laravel::storage::disk(&merch.print_disk)?
        .download(&path)?
        .name(format!("{}-{}.png", order.reference, item.id)))
}

pub async fn vendors() -> laravel::Result<Page> {
    head::merge(Head::new().title("Print partners"));

    let vendors = MerchVendor::query()
        .with(MerchVendor::user)
        .order_by(MerchVendor::name)
        .get()
        .await?;

    Ok(inertia::render("Admin/Merch/Vendors", props! { vendors }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditVendor {
    #[validate(required, min_length(2), max_length(140))]
    pub name: String,
    #[validate(max_length(180))]
    pub email: Option<String>,
    #[validate(max_length(40))]
    pub phone: Option<String>,
    #[validate(max_length(100))]
    pub city: Option<String>,
    #[validate(max_length(180))]
    pub user_email: Option<String>,
    #[validate(max_length(300))]
    pub capabilities: Option<String>,
    #[serde(default)]
    pub active: bool,
}

pub async fn update_vendor(merch_vendor: MerchVendor, Valid(input): Valid<EditVendor>) -> laravel::Result<Redirect> {
    let mut vendor = merch_vendor;
    let user_id = match input
        .user_email
        .as_deref()
        .map(str::trim)
        .filter(|email| !email.is_empty())
    {
        Some(email) => {
            let user = User::query()
                .filter(User::email.eq(email))
                .first()
                .await?
                .ok_or_else(|| {
                    laravel::validation::InvalidInput::new().with("user_email", "No member uses that email address.")
                })?;

            let taken = MerchVendor::query()
                .filter(MerchVendor::user_id.eq(user.id))
                .filter(MerchVendor::id.ne(vendor.id))
                .exists()
                .await?;

            if taken {
                return Err(laravel::validation::InvalidInput::new()
                    .with("user_email", "That member already manages another print partner.")
                    .into());
            }

            Some(user.id)
        }
        None => None,
    };
    let capabilities = input
        .capabilities
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let capabilities = if capabilities.is_empty() {
        serde_json::json!(["all"])
    } else {
        serde_json::json!(capabilities)
    };

    update!(vendor {
        name: input.name.trim(),
        email: input
            .email
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned),
        phone: input
            .phone
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned),
        city: input
            .city
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned),
        user_id,
        capabilities,
        active: input.active,
    })
    .await?;

    inertia::flash("toast", "Print partner updated.")?;

    Ok(Redirect::back())
}

pub async fn submit_order(merch_order: MerchOrder) -> laravel::Result<Redirect> {
    let mut fulfillments = MerchFulfillment::query()
        .filter(MerchFulfillment::order_id.eq(merch_order.id))
        .get()
        .await?;

    if fulfillments.is_empty() {
        return Err(laravel::validation::InvalidInput::new()
            .with("order", "This order has no fulfilment record yet.")
            .into());
    }

    for fulfillment in &mut fulfillments {
        if fulfillment.provider.is_local() {
            continue;
        }

        if fulfillment.download_token.is_none() {
            update!(fulfillment {
                download_token: Some(laravel::str::random(48)),
                download_expires_at: Some(laravel::now().plus(14.days()).timestamp()),
            })
            .await?;
        }

        (SubmitMerchFulfillment {
            fulfillment_id: fulfillment.id,
        })
        .dispatch()
        .await?;

        update!(fulfillment { error: None::<String> }).await?;
    }

    inertia::flash("toast", "Print partner submission queued.")?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditVariant {
    #[validate(max_length(100))]
    pub provider_sku: Option<String>,
    #[validate(required, min_value(0))]
    pub price_delta_cents: i64,
    #[serde(default)]
    pub active: bool,
}

pub async fn update_variant(
    merch_variant: MerchVariant,
    Valid(input): Valid<EditVariant>,
) -> laravel::Result<Redirect> {
    let mut variant = merch_variant;

    update!(variant {
        provider_sku: input
            .provider_sku
            .as_deref()
            .map(str::trim)
            .filter(|sku| !sku.is_empty())
            .map(str::to_owned),
        price_delta_cents: input.price_delta_cents,
        active: input.active,
    })
    .await?;

    inertia::flash("toast", "Variant updated.")?;

    Ok(Redirect::back())
}
