use std::collections::HashSet;

use laravel::head::{self, Head};
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage::FileResponse;
use serde::Serialize;

use crate::actions::merch::{fulfillment, orders};
use crate::config::Merch;
use crate::jobs::SubmitMerchFulfillment;
use crate::models::{
    FulfillmentProvider, MerchCategory, MerchFulfillment, MerchMarketConfig, MerchMockup, MerchOrder, MerchOrderItem,
    MerchProduct, MerchRegion, MerchRoyalty, MerchVariant, MerchVendor, User,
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

pub async fn create_product() -> laravel::Result<Page> {
    head::merge(Head::new().title("New merch product"));

    Ok(inertia::render("Admin/Merch/CreateProduct", props! {}))
}

#[laravel::input]
pub struct NewMerchMarket {
    #[validate(required, min_value(1))]
    pub base_price_cents: i64,
    #[validate(required, min_value(0))]
    pub unit_cost_cents: i64,
    #[serde(default)]
    #[validate(min_value(0))]
    pub shipping_cents: i64,
    #[validate(required, min_value(1), max_value(90))]
    pub estimated_days_min: i32,
    #[validate(required, min_value(1), max_value(180))]
    pub estimated_days_max: i32,
    pub fulfillment_provider: Option<FulfillmentProvider>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewMerchVariant {
    #[validate(required, max_length(80))]
    pub name: String,
    #[validate(required, max_length(60), unique(MerchVariant::sku))]
    pub sku: String,
    #[validate(required, max_length(60))]
    pub color_name: String,
    #[validate(required, hex_color)]
    pub color_hex: String,
    #[validate(max_length(20))]
    pub size: Option<String>,
    #[serde(default)]
    #[validate(min_value(0))]
    pub price_delta_cents: i64,
    #[validate(max_length(120))]
    pub provider_sku: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewMerchProduct {
    #[validate(required, min_length(2), max_length(140), unique(MerchProduct::name))]
    pub name: String,
    #[validate(max_length(180))]
    pub tagline: Option<String>,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    pub category: MerchCategory,
    pub mockup: MerchMockup,
    #[serde(default)]
    pub featured: bool,
    #[serde(default)]
    pub active: bool,
    #[validate(required, min_value(0), max_value(10000))]
    pub print_x: i32,
    #[validate(required, min_value(0), max_value(10000))]
    pub print_y: i32,
    #[validate(required, min_value(100), max_value(10000))]
    pub print_width: i32,
    #[validate(required, min_value(100), max_value(10000))]
    pub print_height: i32,
    #[validate(required, min_value(100), max_value(20000))]
    pub print_px_width: i32,
    #[validate(required, min_value(100), max_value(20000))]
    pub print_px_height: i32,
    pub bd: NewMerchMarket,
    pub global: NewMerchMarket,
    #[validate(required, min_items(1), max_items(20))]
    pub variants: Vec<NewMerchVariant>,
}

pub async fn store_product(Valid(input): Valid<NewMerchProduct>) -> laravel::Result<Redirect> {
    check_market("bd", &input.bd)?;
    check_market("global", &input.global)?;
    check_variants(&input.variants)?;

    let slug = unique_product_slug(&input.name).await?;
    let royalty = laravel::config().section::<Merch>().royalty_percent();
    let sort_order = MerchProduct::query()
        .order_by(MerchProduct::sort_order.desc())
        .first()
        .await?
        .map(|product| product.sort_order + 1)
        .unwrap_or(1);

    let product = laravel::db::transaction(async |_| {
        let product = create!(MerchProduct {
            slug: slug.clone(),
            name: input.name.clone(),
            tagline: input.tagline.clone(),
            description: input.description.clone(),
            category: input.category,
            mockup: input.mockup,
            print_x: input.print_x,
            print_y: input.print_y,
            print_width: input.print_width,
            print_height: input.print_height,
            print_px_width: input.print_px_width,
            print_px_height: input.print_px_height,
            default_royalty_percent: royalty,
            mockup_image_path: None::<String>,
            featured: input.featured,
            active: input.active,
            sort_order,
        })
        .await?;

        for (region, market, currency, provider) in [
            (MerchRegion::Bd, &input.bd, "BDT", FulfillmentProvider::LocalVendor),
            (
                MerchRegion::Global,
                &input.global,
                "USD",
                input.global.fulfillment_provider.unwrap_or(FulfillmentProvider::Gelato),
            ),
        ] {
            create!(MerchMarketConfig {
                product_id: product.id,
                region,
                currency: currency.to_owned(),
                base_price_cents: market.base_price_cents,
                unit_cost_cents: market.unit_cost_cents,
                shipping_cents: market.shipping_cents,
                fulfillment_provider: provider,
                provider_sku: None::<String>,
                estimated_days_min: market.estimated_days_min,
                estimated_days_max: market.estimated_days_max,
                active: true,
            })
            .await?;
        }

        for variant in &input.variants {
            create!(MerchVariant {
                product_id: product.id,
                sku: variant.sku.trim().to_owned(),
                name: variant.name.trim().to_owned(),
                color_name: variant.color_name.trim().to_owned(),
                color_hex: variant.color_hex.to_owned(),
                size: variant.size.clone(),
                price_delta_cents: variant.price_delta_cents,
                provider_sku: variant.provider_sku.clone(),
                active: true,
            })
            .await?;
        }

        Ok(product)
    })
    .await?;

    inertia::flash("toast", "Product created. Add a mockup photo and partner SKUs next.")?;

    Ok(Redirect::to(format!("/admin/merch/products/{}/edit", product.id)))
}

pub async fn store_variant(
    merch_product: MerchProduct,
    Valid(input): Valid<NewMerchVariant>,
) -> laravel::Result<Redirect> {
    create!(MerchVariant {
        product_id: merch_product.id,
        sku: input.sku.trim().to_owned(),
        name: input.name.trim().to_owned(),
        color_name: input.color_name.trim().to_owned(),
        color_hex: input.color_hex.to_owned(),
        size: input.size.clone(),
        price_delta_cents: input.price_delta_cents,
        provider_sku: input.provider_sku.clone(),
        active: true,
    })
    .await?;

    inertia::flash("toast", "Variant added.")?;

    Ok(Redirect::back())
}

fn check_market(field: &str, market: &NewMerchMarket) -> laravel::Result<()> {
    if market.unit_cost_cents > market.base_price_cents {
        return Err(invalid(
            &format!("{field}.unit_cost_cents"),
            "Production cost cannot exceed the retail price.",
        ));
    }

    if market.estimated_days_min > market.estimated_days_max {
        return Err(invalid(
            &format!("{field}.estimated_days_max"),
            "The maximum delivery time must be at least the minimum.",
        ));
    }

    Ok(())
}

fn check_variants(variants: &[NewMerchVariant]) -> laravel::Result<()> {
    let mut seen = HashSet::new();

    for (index, variant) in variants.iter().enumerate() {
        if !seen.insert(variant.sku.trim().to_ascii_lowercase()) {
            return Err(invalid(
                &format!("variants.{index}.sku"),
                "Each variant needs a unique SKU.",
            ));
        }
    }

    Ok(())
}

async fn unique_product_slug(name: &str) -> laravel::Result<String> {
    let slug = name.slug();
    let base = if slug.is_empty() {
        "product".to_owned()
    } else {
        slug.chars().take(80).collect()
    };
    let mut candidate = base.clone();
    let mut suffix = 2;

    while MerchProduct::query()
        .filter(MerchProduct::slug.eq(&candidate))
        .exists()
        .await?
    {
        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }

    Ok(candidate)
}

fn invalid(field: &str, message: impl Into<String>) -> laravel::Error {
    laravel::validation::InvalidInput::new().with(field, message).into()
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
