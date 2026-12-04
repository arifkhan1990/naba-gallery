use serde::Serialize;

use crate::config::Money;
use crate::models::{MerchMarketConfig, MerchProduct, MerchRegion, MerchVariant, Photo, PhotoOwnership};

#[derive(Clone, Debug, Serialize)]
pub struct Quote {
    pub product_id: i64,
    pub variant_id: i64,
    pub region: MerchRegion,
    pub currency: String,
    pub quantity: i32,
    pub unit_price_cents: i64,
    pub unit_cost_cents: i64,
    pub royalty_per_unit_cents: i64,
    pub subtotal_cents: i64,
    pub shipping_cents: i64,
    pub total_cents: i64,
    pub charge_cents: i64,
    pub charge_currency: String,
    pub cost_cents: i64,
    pub royalty_cents: i64,
    pub platform_fee_cents: i64,
    pub estimated_days_min: i32,
    pub estimated_days_max: i32,
    pub rights_holder_id: Option<i64>,
    pub rights_holder_name: Option<String>,
    pub royalty_percent: i32,
}

pub async fn market_for(product_id: i64, region: MerchRegion) -> laravel::Result<MerchMarketConfig> {
    MerchMarketConfig::query()
        .filter(MerchMarketConfig::product_id.eq(product_id))
        .filter(MerchMarketConfig::region.eq(region))
        .filter(MerchMarketConfig::active.eq(true))
        .first()
        .await?
        .ok_or_else(|| invalid("region", "This product is not available in the selected market yet."))
}

pub async fn quote(
    photo: &Photo,
    product: &MerchProduct,
    variant: &MerchVariant,
    region: MerchRegion,
    quantity: i32,
) -> laravel::Result<Quote> {
    ensure_available(photo, product, variant, quantity)?;

    let market = market_for(product.id, region).await?;
    let ownership = PhotoOwnership::query()
        .filter(PhotoOwnership::photo_id.eq(photo.id))
        .with(PhotoOwnership::owner)
        .first()
        .await?;
    let rights_holder_id = ownership.as_ref().map(|ownership| ownership.owner_id);
    let rights_holder_name = ownership.as_ref().map(|ownership| ownership.owner.name.clone());
    let royalty_percent = if rights_holder_id.is_some() {
        photo.merch_royalty_percent.clamp(0, 60)
    } else {
        0
    };

    let unit_price_cents = market.unit_price_cents(variant);
    let unit_cost_cents = market.unit_cost_cents;
    let royalty_per_unit_cents = unit_price_cents.saturating_mul(i64::from(royalty_percent)) / 100;
    let quantity = i64::from(quantity);
    let subtotal_cents = unit_price_cents.saturating_mul(quantity);
    let cost_cents = unit_cost_cents.saturating_mul(quantity);
    let royalty_cents = royalty_per_unit_cents.saturating_mul(quantity);
    let shipping_cents = market.shipping_cents;
    let total_cents = subtotal_cents.saturating_add(shipping_cents);
    let platform_fee_cents = subtotal_cents.saturating_sub(cost_cents).saturating_sub(royalty_cents);
    let (charge_cents, charge_currency) = wallet_charge(total_cents, &market.currency)?;

    if unit_price_cents < unit_cost_cents {
        return Err(laravel::Error::msg(
            "the product's retail price is below its production cost",
        ));
    }

    Ok(Quote {
        product_id: product.id,
        variant_id: variant.id,
        region,
        currency: market.currency.clone(),
        quantity: quantity as i32,
        unit_price_cents,
        unit_cost_cents,
        royalty_per_unit_cents,
        subtotal_cents,
        shipping_cents,
        total_cents,
        charge_cents,
        charge_currency,
        cost_cents,
        royalty_cents,
        platform_fee_cents,
        estimated_days_min: market.estimated_days_min,
        estimated_days_max: market.estimated_days_max,
        rights_holder_id,
        rights_holder_name,
        royalty_percent,
    })
}

pub fn ensure_available(
    photo: &Photo,
    product: &MerchProduct,
    variant: &MerchVariant,
    quantity: i32,
) -> laravel::Result<()> {
    let config = laravel::config();
    let merch = config.section::<crate::config::Merch>();

    if !merch.enabled() {
        return Err(invalid("product", "The merchandise studio is not open yet."));
    }

    if !photo.merch_enabled {
        return Err(invalid(
            "photo",
            "The rights holder has not enabled merchandise for this photograph.",
        ));
    }

    if !product.active {
        return Err(invalid("product", "This product is no longer available."));
    }

    if !variant.active || variant.product_id != product.id {
        return Err(invalid("variant", "Choose an available colour and size."));
    }

    if quantity < 1 {
        return Err(invalid("quantity", "Choose at least one item."));
    }

    if quantity > merch.max_quantity() {
        return Err(invalid(
            "quantity",
            format!("A single order can hold up to {} items.", merch.max_quantity()),
        ));
    }

    if product.print_px_width < 300 || product.print_px_height < 300 {
        return Err(laravel::Error::msg("the product's print area is not configured"));
    }

    Ok(())
}

fn wallet_charge(total_cents: i64, currency: &str) -> laravel::Result<(i64, String)> {
    let config = laravel::config();
    let money = config.section::<Money>();
    let base = money.base_currency().to_owned();

    if currency.eq_ignore_ascii_case(&base) {
        return Ok((total_cents, base));
    }

    if currency.eq_ignore_ascii_case("USD") && money.usd_rate > 0.0 {
        return Ok(((total_cents as f64 * money.usd_rate).round() as i64, base));
    }

    Err(invalid(
        "region",
        "This market's currency cannot be settled through the wallet yet.",
    ))
}

pub fn platform_fee_percent() -> i32 {
    let config = laravel::config();

    config.section::<Money>().platform_fee_percent.clamp(0, 100)
}

fn invalid(field: &str, message: impl Into<String>) -> laravel::Error {
    laravel::validation::InvalidInput::new().with(field, message).into()
}
