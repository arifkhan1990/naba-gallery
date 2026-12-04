use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::merch::{orders, pricing};
use crate::models::{DesignStatus, MerchDesign, MerchPaymentMethod, MerchProduct, MerchRegion, MerchVariant, User};

#[laravel::query]
#[derive(Clone, Default, Serialize)]
pub struct CheckoutQuery {
    #[validate(one_of("bd", "global"))]
    pub region: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PlaceOrder {
    #[validate(required, one_of("bd", "global"))]
    pub region: String,
    #[validate(required, one_of("wallet", "cod"))]
    pub payment_method: String,
    #[validate(required, min_value(1), max_value(10))]
    pub quantity: i32,
    #[validate(required, min_length(2), max_length(140))]
    pub contact_name: String,
    #[validate(required, min_length(6), max_length(40))]
    pub contact_phone: String,
    #[validate(required, min_length(6), max_length(500))]
    pub address_line: String,
    #[validate(required, min_length(2), max_length(120))]
    pub city: String,
    #[validate(max_length(30))]
    pub postal_code: Option<String>,
    #[validate(required, min_length(2), max_length(80))]
    pub country: String,
    #[transform(uppercase)]
    #[validate(required, min_length(2), max_length(2))]
    pub country_code: String,
    #[validate(max_length(500))]
    pub notes: Option<String>,
}

pub async fn show(
    merch_design: MerchDesign,
    user: Authenticated<User>,
    Query(query): Query<CheckoutQuery>,
) -> laravel::Result<Response> {
    laravel::abort_unless(merch_design.user_id == user.id, 404)?;

    if !matches!(merch_design.status, DesignStatus::Draft) {
        return Ok(Redirect::to("/merch/orders").into_response());
    }

    head::merge(Head::new().title("Checkout"));

    let photo = crate::models::Photo::find_or_fail(merch_design.photo_id).await?;
    let product = MerchProduct::find_or_fail(merch_design.product_id).await?;
    let variant = MerchVariant::find_or_fail(merch_design.variant_id).await?;
    let region = query
        .region
        .as_deref()
        .and_then(MerchRegion::from_slug)
        .unwrap_or(MerchRegion::Bd);
    let quote = pricing::quote(&photo, &product, &variant, region, 1).await?;
    let wallet = crate::actions::wallets::ensure(user.id).await?;
    let wallet = crate::actions::wallets::summary(&wallet);

    Ok(inertia::render(
        "Merch/Checkout",
        props! {
            design => merch_design,
            photo,
            product,
            variant,
            quote,
            wallet,
            region,
            money => crate::services::money::settings(),
        },
    )
    .into_response())
}

pub async fn store(
    merch_design: MerchDesign,
    user: Authenticated<User>,
    Valid(input): Valid<PlaceOrder>,
) -> laravel::Result<Redirect> {
    let region = MerchRegion::from_slug(&input.region)
        .ok_or_else(|| laravel::validation::InvalidInput::new().with("region", "Choose a delivery market."))?;
    let payment_method = MerchPaymentMethod::from_slug(&input.payment_method)
        .ok_or_else(|| laravel::validation::InvalidInput::new().with("payment_method", "Choose how to pay."))?;

    let order = orders::place(
        &user,
        &merch_design,
        orders::Checkout {
            region,
            payment_method,
            quantity: input.quantity,
            contact_name: input.contact_name,
            contact_phone: input.contact_phone,
            address_line: input.address_line,
            city: input.city,
            postal_code: input.postal_code,
            country: input.country,
            country_code: input.country_code,
            notes: input.notes,
        },
    )
    .await?;

    inertia::flash("toast", "Order placed. The print partner has been notified.")?;

    Ok(Redirect::to(format!("/merch/orders/{}", order.reference)))
}
