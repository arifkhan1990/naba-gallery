use laravel::auth::Auth;
use laravel::head::{self, Head, OgImage, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::url;
use serde::Serialize;

use crate::actions::merch::pricing;
use crate::models::{
    MerchCategory, MerchMarketConfig, MerchMockup, MerchProduct, MerchRegion, MerchVariant, Photo, User,
};

#[laravel::query]
#[derive(Clone, Default, Serialize)]
pub struct CatalogQuery {
    #[validate(one_of("bd", "global"))]
    pub region: Option<String>,
    #[validate(max_length(140))]
    pub photo: Option<String>,
}

#[laravel::query]
#[derive(Clone, Default, Serialize)]
pub struct ProductQuery {
    #[validate(one_of("bd", "global"))]
    pub region: Option<String>,
    #[validate(max_length(140))]
    pub photo: Option<String>,
    pub variant: Option<i64>,
}

#[derive(Serialize)]
struct VariantView {
    id: i64,
    sku: String,
    name: String,
    color_name: String,
    color_hex: String,
    size: Option<String>,
    price_delta_cents: i64,
}

#[derive(Serialize)]
struct MarketView {
    region: MerchRegion,
    currency: String,
    base_price_cents: i64,
    shipping_cents: i64,
    estimated_days_min: i32,
    estimated_days_max: i32,
    fulfillment_provider: String,
}

#[derive(Serialize)]
struct ProductView {
    id: i64,
    slug: String,
    name: String,
    tagline: Option<String>,
    description: Option<String>,
    category: MerchCategory,
    mockup: MerchMockup,
    print_x: i32,
    print_y: i32,
    print_width: i32,
    print_height: i32,
    featured: bool,
    mockup_image_path: Option<String>,
    variants: Vec<VariantView>,
    markets: Vec<MarketView>,
    from_price_cents: i64,
    currency: String,
}

pub async fn index(Query(query): Query<CatalogQuery>) -> laravel::Result<Page> {
    head::merge(
        Head::new()
            .title("Merch studio")
            .description("Turn photographs from the Naba archive into print-on-demand apparel, art prints, and objects. Artist royalties included.")
            .og_type(OgType::Website),
    );

    let region = query
        .region
        .as_deref()
        .and_then(MerchRegion::from_slug)
        .unwrap_or(MerchRegion::Bd);
    let products = MerchProduct::query()
        .filter(MerchProduct::active.eq(true))
        .with((MerchProduct::variants, MerchProduct::market_configs))
        .order_by(MerchProduct::sort_order)
        .order_by(MerchProduct::id)
        .get()
        .await?;
    let products = products
        .into_iter()
        .map(|product| product_view(product, region))
        .collect::<Vec<_>>();
    let photos = merchandise_photos(6).await?;
    let selected_photo = select_photo(query.photo.as_deref(), &photos).await?;

    Ok(inertia::render(
        "Merch/Index",
        props! {
            products,
            photos,
            selected_photo,
            region,
            money => crate::services::money::settings(),
        },
    ))
}

pub async fn show(
    merch_product: MerchProduct,
    Query(query): Query<ProductQuery>,
    auth: Auth<User>,
) -> laravel::Result<Page> {
    head::merge(Head::new().title(&merch_product.name));

    let product = MerchProduct::query()
        .with((MerchProduct::variants, MerchProduct::market_configs))
        .find_or_fail(merch_product.id)
        .await?;
    laravel::abort_unless(product.active, 404)?;
    let region = query
        .region
        .as_deref()
        .and_then(MerchRegion::from_slug)
        .unwrap_or(MerchRegion::Bd);
    let variants = active_variants(&product);
    let markets = active_markets(&product);
    let view = ProductView {
        id: product.id,
        slug: product.slug.clone(),
        name: product.name.clone(),
        tagline: product.tagline.clone(),
        description: product.description.clone(),
        category: product.category,
        mockup: product.mockup,
        print_x: product.print_x,
        print_y: product.print_y,
        print_width: product.print_width,
        print_height: product.print_height,
        featured: product.featured,
        mockup_image_path: product.mockup_image_path.clone(),
        variants: variants.iter().map(variant_view).collect(),
        markets: markets.iter().map(market_view).collect(),
        from_price_cents: from_price(&product, region),
        currency: currency_for(region),
    };
    let photos = merchandise_photos(36).await?;
    let selected_photo = select_photo(query.photo.as_deref(), &photos).await?;

    if let Some(photo) = selected_photo.as_ref().or_else(|| photos.first()) {
        head::merge(
            Head::new()
                .description(format!(
                    "{} — printed on demand with a royalty for {}. Choose a product and compose it in the live studio.",
                    photo.title, photo.author
                ))
                .og_type(OgType::Article)
                .og_image(
                    OgImage::new(url::to(&crate::services::storage::public_image_url(
                        &photo.storage_path,
                        "large.jpg",
                    )))
                    .alt(&photo.title),
                ),
        );
    }
    let selected_variant_id = query
        .variant
        .filter(|id| variants.iter().any(|variant| variant.id == *id))
        .or_else(|| variants.first().map(|variant| variant.id));
    let quote = match (&selected_photo, selected_variant_id) {
        (Some(photo), Some(variant_id)) => {
            let variant = variants.iter().find(|variant| variant.id == variant_id).unwrap();

            pricing::quote(photo, &product, variant, region, 1).await.ok()
        }
        _ => None,
    };
    let wallet = match auth.user().await? {
        Some(user) => {
            let wallet = crate::actions::wallets::ensure(user.id).await?;

            Some(crate::actions::wallets::summary(&wallet))
        }
        None => None,
    };

    Ok(inertia::render(
        "Merch/Show",
        props! {
            product => view,
            photos,
            selected_photo,
            selected_variant_id,
            quote,
            region,
            wallet,
            money => crate::services::money::settings(),
        },
    ))
}

pub async fn merchandise_photos(limit: u64) -> laravel::Result<Vec<Photo>> {
    Photo::query()
        .filter(Photo::merch_enabled.eq(true))
        .order_by(Photo::featured.desc())
        .order_by(Photo::views_count.desc())
        .order_by(Photo::id.desc())
        .limit(limit)
        .get()
        .await
}

async fn select_photo(slug: Option<&str>, photos: &[Photo]) -> laravel::Result<Option<Photo>> {
    let Some(slug) = slug.filter(|slug| !slug.trim().is_empty()) else {
        return Ok(None);
    };

    if let Some(photo) = photos.iter().find(|photo| photo.slug == slug) {
        return Ok(Some(photo.clone()));
    }

    Photo::query()
        .filter(Photo::slug.eq(slug))
        .filter(Photo::merch_enabled.eq(true))
        .first()
        .await
}

fn product_view(product: MerchProduct, region: MerchRegion) -> ProductView {
    let variants = active_variants(&product);
    let markets = active_markets(&product);

    ProductView {
        id: product.id,
        slug: product.slug.clone(),
        name: product.name.clone(),
        tagline: product.tagline.clone(),
        description: product.description.clone(),
        category: product.category,
        mockup: product.mockup,
        print_x: product.print_x,
        print_y: product.print_y,
        print_width: product.print_width,
        print_height: product.print_height,
        featured: product.featured,
        mockup_image_path: product.mockup_image_path.clone(),
        variants: variants.iter().map(variant_view).collect(),
        markets: markets.iter().map(market_view).collect(),
        from_price_cents: from_price(&product, region),
        currency: currency_for(region),
    }
}

fn active_variants(product: &MerchProduct) -> Vec<MerchVariant> {
    product
        .variants
        .iter()
        .filter(|variant| variant.active)
        .cloned()
        .collect()
}

fn active_markets(product: &MerchProduct) -> Vec<MerchMarketConfig> {
    product
        .market_configs
        .iter()
        .filter(|market| market.active)
        .cloned()
        .collect()
}

fn from_price(product: &MerchProduct, region: MerchRegion) -> i64 {
    let market = product
        .market_configs
        .iter()
        .find(|market| market.region == region && market.active);
    let Some(market) = market else {
        return 0;
    };
    let delta = product
        .variants
        .iter()
        .filter(|variant| variant.active)
        .map(|variant| variant.price_delta_cents)
        .min()
        .unwrap_or(0);

    market.base_price_cents.saturating_add(delta)
}

fn currency_for(region: MerchRegion) -> String {
    region.default_currency().to_owned()
}

fn variant_view(variant: &MerchVariant) -> VariantView {
    VariantView {
        id: variant.id,
        sku: variant.sku.clone(),
        name: variant.name.clone(),
        color_name: variant.color_name.clone(),
        color_hex: variant.color_hex.clone(),
        size: variant.size.clone(),
        price_delta_cents: variant.price_delta_cents,
    }
}

fn market_view(market: &MerchMarketConfig) -> MarketView {
    MarketView {
        region: market.region,
        currency: market.currency.clone(),
        base_price_cents: market.base_price_cents,
        shipping_cents: market.shipping_cents,
        estimated_days_min: market.estimated_days_min,
        estimated_days_max: market.estimated_days_max,
        fulfillment_provider: market.fulfillment_provider.slug().to_owned(),
    }
}
