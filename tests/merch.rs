use laravel::http::client;
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;

use app::actions::{ownership, wallets};
use app::jobs::SubmitMerchFulfillment;
use app::models::{
    DesignStatus, FulfillmentProvider, KycProfile, KycStatus, MerchDesign, MerchMarketConfig, MerchOrder,
    MerchOrderStatus, MerchProduct, MerchRegion, MerchReturn, MerchReturnStatus, MerchRoyalty, MerchVariant,
    MerchVendor, OwnershipTransferKind, Photo, PhotoOwnership, RoyaltyStatus, User, Wallet, WalletTransactionKind,
};

struct Fixture {
    product: MerchProduct,
    variant: MerchVariant,
}

async fn fixture() -> laravel::Result<Fixture> {
    let product = MerchProduct::factory().create().await?;
    let mut product = product;
    update!(product {
        print_px_width: 600,
        print_px_height: 600,
        featured: true,
    })
    .await?;

    let variant = create!(MerchVariant {
        product_id: product.id,
        sku: "test-tee-m".to_owned(),
        name: "Ink black / M".to_owned(),
        color_name: "Ink black".to_owned(),
        color_hex: "#161616".to_owned(),
        size: Some("M".to_owned()),
        price_delta_cents: 0_i64,
        provider_sku: None::<String>,
        active: true,
    })
    .await?;

    create!(MerchMarketConfig {
        product_id: product.id,
        region: MerchRegion::Bd,
        currency: "BDT".to_owned(),
        base_price_cents: 200_000_i64,
        unit_cost_cents: 100_000_i64,
        shipping_cents: 8_000_i64,
        fulfillment_provider: FulfillmentProvider::LocalVendor,
        provider_sku: None::<String>,
        estimated_days_min: 3_i32,
        estimated_days_max: 7_i32,
        active: true,
    })
    .await?;

    Ok(Fixture { product, variant })
}

async fn upload_photo(app: &Application, user: &User) -> laravel::Result<Photo> {
    app.post("/studio/photos")
        .attach("photo", Attachment::fake_image("merch-source.png", 1600, 1200))
        .form([("title", "Harbour light")])
        .acting_as(user)
        .await
        .assert_redirect_to("/studio/photos");

    let photo = Photo::first_where(Photo::uploaded_by_id.eq(user.id))
        .await?
        .ok_or_else(|| laravel::Error::msg("the photograph was not stored"))?;
    let mut photo = photo;

    update!(photo { merch_enabled: true }).await?;

    Ok(photo)
}

async fn create_design(
    app: &Application,
    user: &User,
    product: &MerchProduct,
    variant: &MerchVariant,
    photo: &Photo,
) -> laravel::Result<MerchDesign> {
    app.post("/merch/designs")
        .acting_as(user)
        .form([
            ("product_id", product.id.to_string()),
            ("variant_id", variant.id.to_string()),
            ("photo_id", photo.id.to_string()),
            ("scale", "1.15".to_owned()),
            ("offset_x", "0.08".to_owned()),
            ("offset_y", "-0.04".to_owned()),
            ("rotation", "2".to_owned()),
            ("background_hex", "#ffffff".to_owned()),
        ])
        .await
        .assert_redirect_contains("/merch/checkout/");

    MerchDesign::first_where(MerchDesign::user_id.eq(user.id))
        .await?
        .ok_or_else(|| laravel::Error::msg("the design was not created"))
}

async fn place_order(app: &Application, user: &User, design: &MerchDesign) -> laravel::Result<MerchOrder> {
    app.post(format!("/merch/checkout/{}", design.public_id))
        .acting_as(user)
        .form([
            ("region", "bd".to_owned()),
            ("payment_method", "wallet".to_owned()),
            ("quantity", "2".to_owned()),
            ("contact_name", "Naba Customer".to_owned()),
            ("contact_phone", "+8801700000000".to_owned()),
            ("address_line", "House 12, Road 5".to_owned()),
            ("city", "Dhaka".to_owned()),
            ("postal_code", "1207".to_owned()),
            ("country", "Bangladesh".to_owned()),
            ("country_code", "BD".to_owned()),
        ])
        .await
        .assert_redirect_contains("/merch/orders/");

    MerchOrder::first_where(MerchOrder::user_id.eq(user.id))
        .await?
        .ok_or_else(|| laravel::Error::msg("the order was not created"))
}

#[laravel::test]
async fn the_catalogue_is_public_and_product_pages_load(app: Application) -> laravel::Result<()> {
    let fixture = fixture().await?;

    app.get("/merch")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Merch/Index")
        .has("products");

    app.get(format!("/merch/{}", fixture.product.slug))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Merch/Show")
        .equals("product.name", fixture.product.name);

    Ok(())
}

#[laravel::test]
async fn a_design_is_rendered_at_print_resolution(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let fixture = fixture().await?;
    let owner = User::factory().create().await?;
    let photo = upload_photo(&app, &owner).await?;

    assert!(photo.merch_enabled);
    assert_eq!(photo.merch_royalty_percent, 15);

    let design = create_design(&app, &owner, &fixture.product, &fixture.variant, &photo).await?;

    assert_eq!(design.status, DesignStatus::Draft);
    assert_eq!(design.photo_id, photo.id);
    assert!(design.print_file_path.is_some());
    let preview_path = design.preview_path.clone().expect("the preview exists");
    let print_path = design.print_file_path.clone().expect("the print file exists");

    app.get(format!("/images/{preview_path}")).await.assert_ok();

    app.get(format!("/images/{print_path}")).await.assert_not_found();

    app.get(format!("/merch/checkout/{}", design.public_id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Merch/Checkout")
        .has("quote.charge_cents")
        .equals("design.public_id", &design.public_id);

    Ok(())
}

#[laravel::test]
async fn an_unlicensed_photograph_cannot_be_printed(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let fixture = fixture().await?;
    let owner = User::factory().create().await?;
    let mut photo = upload_photo(&app, &owner).await?;

    update!(photo { merch_enabled: false }).await?;

    app.post("/merch/designs")
        .acting_as(&owner)
        .form([
            ("product_id", fixture.product.id.to_string()),
            ("variant_id", fixture.variant.id.to_string()),
            ("photo_id", photo.id.to_string()),
        ])
        .await
        .assert_invalid(&["photo"]);

    assert_eq!(MerchDesign::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn checkout_charges_the_wallet_and_holds_the_artist_royalty(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let fixture = fixture().await?;
    let owner = User::factory().create().await?;
    let buyer = User::factory().create().await?;
    let photo = upload_photo(&app, &owner).await?;
    let design = create_design(&app, &buyer, &fixture.product, &fixture.variant, &photo).await?;

    wallets::credit(
        buyer.id,
        500_000,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;

    let order = place_order(&app, &buyer, &design).await?;

    assert_eq!(order.status, MerchOrderStatus::Paid);
    assert_eq!(order.subtotal_cents, 400_000);
    assert_eq!(order.shipping_cents, 8_000);
    assert_eq!(order.total_cents, 408_000);
    assert_eq!(order.royalty_cents, 60_000);
    assert_eq!(order.cost_cents, 200_000);
    assert_eq!(order.platform_fee_cents, 140_000);
    let item = app::models::MerchOrderItem::first_where(app::models::MerchOrderItem::order_id.eq(order.id))
        .await?
        .expect("the order has an item");
    assert_eq!(item.quantity, 2);
    let fulfillment = app::models::MerchFulfillment::first_where(app::models::MerchFulfillment::order_id.eq(order.id))
        .await?
        .expect("the order is queued for fulfilment");
    assert_eq!(fulfillment.status, app::models::FulfillmentStatus::Queued);

    let design = MerchDesign::find_or_fail(design.id).await?;
    assert_eq!(design.status, DesignStatus::Ordered);

    let wallet = Wallet::first_where(Wallet::user_id.eq(buyer.id))
        .await?
        .expect("the buyer has a wallet");
    assert_eq!(wallet.balance_cents, 92_000);

    let royalty = MerchRoyalty::first_where(MerchRoyalty::order_id.eq(order.id))
        .await?
        .expect("the royalty is recorded");
    assert_eq!(royalty.status, RoyaltyStatus::Pending);
    assert_eq!(royalty.amount_cents, 60_000);
    assert_eq!(royalty.owner_id, owner.id);

    app.get(format!("/merch/orders/{}", order.reference))
        .acting_as(&buyer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Merch/Orders/Show");

    app.get(format!("/merch/orders/{}/invoice", order.reference))
        .acting_as(&buyer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Merch/Invoice");

    Ok(())
}

#[laravel::test]
async fn shipping_releases_the_royalty_once_and_exposes_the_print_file(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let fixture = fixture().await?;
    let owner = User::factory().create().await?;
    let buyer = User::factory().create().await?;
    let vendor_user = User::factory().create().await?;
    let photo = upload_photo(&app, &owner).await?;
    let design = create_design(&app, &buyer, &fixture.product, &fixture.variant, &photo).await?;

    create!(MerchVendor {
        user_id: Some(vendor_user.id),
        name: "Test Press".to_owned(),
        slug: "test-press".to_owned(),
        email: Some("press@example.com".to_owned()),
        phone: None::<String>,
        city: Some("Dhaka".to_owned()),
        capabilities: serde_json::json!(["all"]),
        active: true,
    })
    .await?;

    wallets::credit(
        buyer.id,
        500_000,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;

    let order = place_order(&app, &buyer, &design).await?;

    app.get(format!("/vendor/orders/{}", order.reference))
        .acting_as(&vendor_user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Vendor/Orders/Show");

    app.get(format!("/vendor/orders/{}/print-file", order.reference))
        .acting_as(&vendor_user)
        .await
        .assert_ok();

    app.patch(format!("/vendor/orders/{}", order.reference))
        .acting_as(&vendor_user)
        .form([
            ("status", "shipped".to_owned()),
            ("courier", "Pathao".to_owned()),
            ("tracking_number", "NABA-12345".to_owned()),
        ])
        .await
        .assert_redirect();

    let order = MerchOrder::find_or_fail(order.id).await?;
    assert_eq!(order.status, MerchOrderStatus::Shipped);
    assert_eq!(order.tracking_number.as_deref(), Some("NABA-12345"));

    let owner_wallet = Wallet::first_where(Wallet::user_id.eq(owner.id))
        .await?
        .expect("the artist has a wallet");
    assert_eq!(owner_wallet.balance_cents, 60_000);

    let royalty = MerchRoyalty::first_where(MerchRoyalty::order_id.eq(order.id))
        .await?
        .expect("the royalty exists");
    assert_eq!(royalty.status, RoyaltyStatus::Credited);
    assert!(royalty.credited_at.is_some());

    app.patch(format!("/vendor/orders/{}", order.reference))
        .acting_as(&vendor_user)
        .form([
            ("status", "shipped".to_owned()),
            ("courier", "Pathao".to_owned()),
            ("tracking_number", "NABA-12345".to_owned()),
        ])
        .await
        .assert_redirect();

    let owner_wallet = Wallet::first_where(Wallet::user_id.eq(owner.id))
        .await?
        .expect("the artist has a wallet");
    assert_eq!(owner_wallet.balance_cents, 60_000);

    Ok(())
}

#[laravel::test]
async fn the_artist_controls_the_merchandise_licence(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let photo = upload_photo(&app, &owner).await?;

    app.patch(format!("/studio/merch/{}", photo.slug))
        .acting_as(&stranger)
        .form([("enabled", "true".to_owned()), ("royalty_percent", "25".to_owned())])
        .await
        .assert_not_found();

    app.patch(format!("/studio/merch/{}", photo.slug))
        .acting_as(&owner)
        .form([
            ("enabled", "true".to_owned()),
            ("royalty_percent", "25".to_owned()),
            ("note", "Apparel only".to_owned()),
        ])
        .await
        .assert_redirect();

    let photo = Photo::find_or_fail(photo.id).await?;
    assert!(photo.merch_enabled);
    assert_eq!(photo.merch_royalty_percent, 25);
    assert_eq!(photo.merch_note.as_deref(), Some("Apparel only"));

    Ok(())
}

#[laravel::test]
async fn a_new_owner_receives_future_royalties(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let fixture = fixture().await?;
    let artist = User::factory().create().await?;
    let collector = User::factory().create().await?;
    let buyer = User::factory().create().await?;
    let photo = upload_photo(&app, &artist).await?;

    ownership::transfer(ownership::Transfer {
        photo: &photo,
        from: Some(&artist),
        to: &collector,
        kind: OwnershipTransferKind::DirectSale,
        amount_cents: 100_000,
        fee_cents: 10_000,
        seller_net_cents: 90_000,
        auction_id: None,
        summary: "Sold privately",
    })
    .await?;

    let design = create_design(&app, &buyer, &fixture.product, &fixture.variant, &photo).await?;
    wallets::credit(
        buyer.id,
        500_000,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;
    let order = place_order(&app, &buyer, &design).await?;

    let ownership = PhotoOwnership::first_where(PhotoOwnership::photo_id.eq(photo.id))
        .await?
        .expect("ownership exists");
    assert_eq!(ownership.owner_id, collector.id);

    let royalty = MerchRoyalty::first_where(MerchRoyalty::order_id.eq(order.id))
        .await?
        .expect("the royalty exists");
    assert_eq!(royalty.owner_id, collector.id);

    Ok(())
}

#[laravel::test]
async fn a_buyer_can_cancel_before_production_and_get_a_refund(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let fixture = fixture().await?;
    let owner = User::factory().create().await?;
    let buyer = User::factory().create().await?;
    let photo = upload_photo(&app, &owner).await?;
    let design = create_design(&app, &buyer, &fixture.product, &fixture.variant, &photo).await?;

    wallets::credit(
        buyer.id,
        500_000,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;
    let order = place_order(&app, &buyer, &design).await?;

    app.delete(format!("/merch/orders/{}", order.reference))
        .acting_as(&buyer)
        .await
        .assert_redirect();

    let order = MerchOrder::find_or_fail(order.id).await?;
    assert_eq!(order.status, MerchOrderStatus::Cancelled);

    let wallet = Wallet::first_where(Wallet::user_id.eq(buyer.id))
        .await?
        .expect("the buyer has a wallet");
    assert_eq!(wallet.balance_cents, 500_000);

    let royalty = MerchRoyalty::first_where(MerchRoyalty::order_id.eq(order.id))
        .await?
        .expect("the royalty exists");
    assert_eq!(royalty.status, RoyaltyStatus::Reversed);

    let design = MerchDesign::find_or_fail(design.id).await?;
    assert_eq!(design.status, DesignStatus::Draft);

    let fulfillment = app::models::MerchFulfillment::first_where(app::models::MerchFulfillment::order_id.eq(order.id))
        .await?
        .expect("the fulfilment exists");
    assert_eq!(fulfillment.status, app::models::FulfillmentStatus::Cancelled);

    Ok(())
}

#[laravel::test]
async fn printing_is_rejected_when_the_market_is_missing(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let fixture = fixture().await?;
    let owner = User::factory().create().await?;
    let photo = upload_photo(&app, &owner).await?;
    let design = create_design(&app, &owner, &fixture.product, &fixture.variant, &photo).await?;

    wallets::credit(
        owner.id,
        500_000,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;

    app.post(format!("/merch/checkout/{}", design.public_id))
        .acting_as(&owner)
        .form([
            ("region", "global".to_owned()),
            ("payment_method", "wallet".to_owned()),
            ("quantity", "1".to_owned()),
            ("contact_name", "Naba Customer".to_owned()),
            ("contact_phone", "+8801700000000".to_owned()),
            ("address_line", "House 12, Road 5".to_owned()),
            ("city", "Dhaka".to_owned()),
            ("country", "Bangladesh".to_owned()),
            ("country_code", "BD".to_owned()),
        ])
        .await
        .assert_invalid(&["region"]);

    Ok(())
}

#[laravel::test]
async fn a_global_order_is_charged_in_the_wallet_currency(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let fixture = fixture().await?;
    let owner = User::factory().create().await?;
    let buyer = User::factory().create().await?;
    let photo = upload_photo(&app, &owner).await?;

    create!(MerchMarketConfig {
        product_id: fixture.product.id,
        region: MerchRegion::Global,
        currency: "USD".to_owned(),
        base_price_cents: 2_900_i64,
        unit_cost_cents: 1_600_i64,
        shipping_cents: 700_i64,
        fulfillment_provider: FulfillmentProvider::Gelato,
        provider_sku: None::<String>,
        estimated_days_min: 7_i32,
        estimated_days_max: 14_i32,
        active: true,
    })
    .await?;

    let design = create_design(&app, &buyer, &fixture.product, &fixture.variant, &photo).await?;
    wallets::credit(
        buyer.id,
        500_000,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;

    app.post(format!("/merch/checkout/{}", design.public_id))
        .acting_as(&buyer)
        .form([
            ("region", "global".to_owned()),
            ("payment_method", "wallet".to_owned()),
            ("quantity", "1".to_owned()),
            ("contact_name", "Naba Customer".to_owned()),
            ("contact_phone", "+8801700000000".to_owned()),
            ("address_line", "12 Example Street".to_owned()),
            ("city", "London".to_owned()),
            ("country", "United Kingdom".to_owned()),
            ("country_code", "GB".to_owned()),
        ])
        .await
        .assert_redirect_contains("/merch/orders/");

    let order = MerchOrder::first_where(MerchOrder::user_id.eq(buyer.id))
        .await?
        .expect("the order exists");
    let usd_rate = laravel::config().section::<app::config::Money>().usd_rate;

    assert_eq!(order.currency, "USD");
    assert_eq!(order.total_cents, 3_600);
    assert_eq!(order.charge_currency, "BDT");
    assert_eq!(order.charge_cents, (3_600.0 * usd_rate).round() as i64);

    let wallet = Wallet::first_where(Wallet::user_id.eq(buyer.id))
        .await?
        .expect("the buyer has a wallet");
    assert_eq!(wallet.balance_cents, 500_000 - order.charge_cents);

    Ok(())
}

#[laravel::test]
async fn the_merch_admin_console_is_admin_only(app: Application) -> laravel::Result<()> {
    let fixture = fixture().await?;
    let member = User::factory().create().await?;
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;

    app.get("/admin/merch/products")
        .acting_as(&member)
        .await
        .assert_forbidden();

    app.post("/admin/merch/products")
        .acting_as(&member)
        .json(new_product_payload())
        .await
        .assert_forbidden();

    app.get("/admin/merch/products")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Merch/Products")
        .has("products.0.market_configs");

    app.get("/admin/merch/products/create")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Merch/CreateProduct");

    app.get(format!("/admin/merch/products/{}/edit", fixture.product.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Merch/EditProduct")
        .has("product.market_configs");

    app.get("/admin/merch/orders")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Merch/Orders");

    app.get("/admin/merch/vendors")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Merch/Vendors");

    Ok(())
}

#[laravel::test]
async fn a_member_without_a_print_partnership_cannot_open_the_vendor_queue(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.get("/vendor/orders").acting_as(&member).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn an_admin_can_edit_catalogue_pricing(app: Application) -> laravel::Result<()> {
    let fixture = fixture().await?;
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    let market = MerchMarketConfig::first_where(MerchMarketConfig::product_id.eq(fixture.product.id))
        .await?
        .expect("the market exists");

    app.put(format!("/admin/merch/markets/{}", market.id))
        .acting_as(&admin)
        .form([
            ("base_price_cents", "250000".to_owned()),
            ("unit_cost_cents", "120000".to_owned()),
            ("shipping_cents", "9000".to_owned()),
            ("estimated_days_min", "2".to_owned()),
            ("estimated_days_max", "5".to_owned()),
            ("active", "true".to_owned()),
        ])
        .await
        .assert_redirect();

    let market = MerchMarketConfig::find_or_fail(market.id).await?;
    assert_eq!(market.base_price_cents, 250_000);
    assert_eq!(market.unit_cost_cents, 120_000);
    assert_eq!(market.shipping_cents, 9_000);

    app.put(format!("/admin/merch/products/{}", fixture.product.id))
        .acting_as(&admin)
        .form([
            ("name", "Renamed tee".to_owned()),
            ("tagline", "A new line".to_owned()),
            ("featured", "true".to_owned()),
            ("active", "true".to_owned()),
        ])
        .await
        .assert_redirect();

    let product = MerchProduct::find_or_fail(fixture.product.id).await?;
    assert_eq!(product.name, "Renamed tee");
    assert!(product.featured);

    Ok(())
}

#[laravel::test]
async fn an_admin_can_create_a_product_with_markets_and_variants(app: Application) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;

    app.post("/admin/merch/products")
        .acting_as(&admin)
        .json(new_product_payload())
        .await
        .assert_redirect_contains("/admin/merch/products/");

    let product = MerchProduct::first_where(MerchProduct::name.eq("Silk scarf"))
        .await?
        .expect("the product was created");
    assert_eq!(product.slug, "silk-scarf");
    assert!(product.active);
    assert!(product.featured);
    assert_eq!(product.print_px_width, 2_400);

    let markets = MerchMarketConfig::query()
        .filter(MerchMarketConfig::product_id.eq(product.id))
        .get()
        .await?;
    assert_eq!(markets.len(), 2);
    assert!(markets.iter().any(|market| {
        market.region == MerchRegion::Bd
            && market.currency == "BDT"
            && market.fulfillment_provider == FulfillmentProvider::LocalVendor
    }));
    assert!(markets.iter().any(|market| {
        market.region == MerchRegion::Global
            && market.currency == "USD"
            && market.fulfillment_provider == FulfillmentProvider::Printful
    }));

    let variant = MerchVariant::first_where(MerchVariant::product_id.eq(product.id))
        .await?
        .expect("the variant was created");
    assert_eq!(variant.sku, "silk-scarf-black");
    assert_eq!(variant.provider_sku.as_deref(), Some("PF-123"));
    assert_eq!(variant.price_delta_cents, 2_500);

    Ok(())
}

#[laravel::test]
async fn creating_a_product_rejects_invalid_markets_and_duplicate_skus(app: Application) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;

    let mut payload = new_product_payload();
    payload["bd"]["unit_cost_cents"] = serde_json::json!(200_000);
    app.post("/admin/merch/products")
        .acting_as(&admin)
        .json(payload)
        .await
        .assert_invalid(&["bd.unit_cost_cents"]);

    let mut payload = new_product_payload();
    payload["global"]["estimated_days_max"] = serde_json::json!(2);
    app.post("/admin/merch/products")
        .acting_as(&admin)
        .json(payload)
        .await
        .assert_invalid(&["global.estimated_days_max"]);

    let mut payload = new_product_payload();
    payload["variants"] = serde_json::json!([new_variant_payload("same-sku"), new_variant_payload("same-sku")]);
    app.post("/admin/merch/products")
        .acting_as(&admin)
        .json(payload)
        .await
        .assert_invalid(&["variants.1.sku"]);

    assert!(
        MerchProduct::first_where(MerchProduct::name.eq("Silk scarf"))
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn an_admin_can_add_a_variant_to_an_existing_product(app: Application) -> laravel::Result<()> {
    let fixture = fixture().await?;
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;

    app.post(format!("/admin/merch/products/{}/variants", fixture.product.id))
        .acting_as(&admin)
        .json(new_variant_payload("test-tee-l"))
        .await
        .assert_redirect();

    let variant = MerchVariant::first_where(MerchVariant::sku.eq("test-tee-l"))
        .await?
        .expect("the variant was added");
    assert_eq!(variant.product_id, fixture.product.id);
    assert_eq!(variant.name, "Silk white / One size");
    assert!(variant.active);

    Ok(())
}

fn new_product_payload() -> serde_json::Value {
    serde_json::json!({
        "name": "Silk scarf",
        "tagline": "Hand-rolled edge.",
        "description": "A lightweight silk scarf printed with archival ink.",
        "category": "accessory",
        "mockup": "poster",
        "featured": true,
        "active": true,
        "print_x": 1_800,
        "print_y": 1_800,
        "print_width": 6_400,
        "print_height": 6_400,
        "print_px_width": 2_400,
        "print_px_height": 2_400,
        "bd": {
            "base_price_cents": 120_000,
            "unit_cost_cents": 60_000,
            "shipping_cents": 8_000,
            "estimated_days_min": 3,
            "estimated_days_max": 7
        },
        "global": {
            "base_price_cents": 2_900,
            "unit_cost_cents": 1_600,
            "shipping_cents": 700,
            "estimated_days_min": 7,
            "estimated_days_max": 14,
            "fulfillment_provider": "printful"
        },
        "variants": [new_variant_payload("silk-scarf-black")]
    })
}

fn new_variant_payload(sku: &str) -> serde_json::Value {
    serde_json::json!({
        "sku": sku,
        "name": "Silk white / One size",
        "color_name": "Silk white",
        "color_hex": "#f7f7f4",
        "size": "One size",
        "price_delta_cents": 2_500,
        "provider_sku": "PF-123"
    })
}

#[laravel::test]
async fn a_new_upload_is_not_licensed_for_merchandise_until_the_artist_opts_in(
    app: Application,
) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let artist = User::factory().create().await?;

    app.post("/studio/photos")
        .attach("photo", Attachment::fake_image("unlicensed.png", 1600, 1200))
        .form([("title", "Not yet licensed")])
        .acting_as(&artist)
        .await
        .assert_redirect_to("/studio/photos");

    let photo = Photo::first_where(Photo::uploaded_by_id.eq(artist.id))
        .await?
        .expect("the photograph is stored");

    assert!(!photo.merch_enabled);
    assert_eq!(photo.merch_royalty_percent, 15);

    Ok(())
}

async fn create_vendor(app: &Application, user: &User) -> laravel::Result<()> {
    let _ = app;

    create!(MerchVendor {
        user_id: Some(user.id),
        name: "Ops Press".to_owned(),
        slug: format!("ops-press-{}", user.id),
        email: Some("ops@example.com".to_owned()),
        phone: None::<String>,
        city: Some("Dhaka".to_owned()),
        capabilities: serde_json::json!(["all"]),
        active: true,
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn cash_on_delivery_orders_are_collected_before_the_royalty_is_released(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let fixture = fixture().await?;
    let owner = User::factory().create().await?;
    let buyer = User::factory().create().await?;
    let vendor_user = User::factory().create().await?;
    let photo = upload_photo(&app, &owner).await?;
    let design = create_design(&app, &buyer, &fixture.product, &fixture.variant, &photo).await?;
    create_vendor(&app, &vendor_user).await?;

    app.post(format!("/merch/checkout/{}", design.public_id))
        .acting_as(&buyer)
        .form([
            ("region", "bd".to_owned()),
            ("payment_method", "cod".to_owned()),
            ("quantity", "1".to_owned()),
            ("contact_name", "Naba Customer".to_owned()),
            ("contact_phone", "+8801700000000".to_owned()),
            ("address_line", "House 12, Road 5".to_owned()),
            ("city", "Dhaka".to_owned()),
            ("country", "Bangladesh".to_owned()),
            ("country_code", "BD".to_owned()),
        ])
        .await
        .assert_redirect_contains("/merch/orders/");

    let order = MerchOrder::first_where(MerchOrder::user_id.eq(buyer.id))
        .await?
        .expect("the order exists");
    assert_eq!(order.payment_method, "cod");
    assert_eq!(order.payment_status, app::models::MerchPaymentStatus::Unpaid);
    assert_eq!(order.total_cents, 208_000);

    let buyer_wallet = Wallet::first_where(Wallet::user_id.eq(buyer.id)).await?;
    assert!(buyer_wallet.is_none());

    app.patch(format!("/vendor/orders/{}", order.reference))
        .acting_as(&vendor_user)
        .form([
            ("status", "shipped".to_owned()),
            ("courier", "Pathao".to_owned()),
            ("tracking_number", "COD-12345".to_owned()),
        ])
        .await
        .assert_redirect();

    let royalty = MerchRoyalty::first_where(MerchRoyalty::order_id.eq(order.id))
        .await?
        .expect("the royalty exists");
    assert_eq!(royalty.status, RoyaltyStatus::Pending);

    app.patch(format!("/vendor/orders/{}", order.reference))
        .acting_as(&vendor_user)
        .form([
            ("status", "delivered".to_owned()),
            ("payment_collected", "true".to_owned()),
        ])
        .await
        .assert_redirect();

    let order = MerchOrder::find_or_fail(order.id).await?;
    assert_eq!(order.payment_status, app::models::MerchPaymentStatus::Paid);
    assert!(order.paid_at.is_some());

    let royalty = MerchRoyalty::first_where(MerchRoyalty::order_id.eq(order.id))
        .await?
        .expect("the royalty exists");
    assert_eq!(royalty.status, RoyaltyStatus::Credited);

    let owner_wallet = Wallet::first_where(Wallet::user_id.eq(owner.id))
        .await?
        .expect("the artist has a wallet");
    assert_eq!(owner_wallet.balance_cents, 30_000);

    Ok(())
}

#[laravel::test]
async fn a_delivered_order_can_be_refunded_and_the_royalty_reversed(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let fixture = fixture().await?;
    let owner = User::factory().create().await?;
    let buyer = User::factory().create().await?;
    let vendor_user = User::factory().create().await?;
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    let photo = upload_photo(&app, &owner).await?;
    let design = create_design(&app, &buyer, &fixture.product, &fixture.variant, &photo).await?;
    create_vendor(&app, &vendor_user).await?;

    wallets::credit(
        buyer.id,
        500_000,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;
    let order = place_order(&app, &buyer, &design).await?;

    app.patch(format!("/vendor/orders/{}", order.reference))
        .acting_as(&vendor_user)
        .form([
            ("status", "shipped".to_owned()),
            ("courier", "Pathao".to_owned()),
            ("tracking_number", "RET-12345".to_owned()),
        ])
        .await
        .assert_redirect();

    app.patch(format!("/vendor/orders/{}", order.reference))
        .acting_as(&vendor_user)
        .form([("status", "delivered".to_owned())])
        .await
        .assert_redirect();

    app.post(format!("/merch/orders/{}/returns", order.reference))
        .acting_as(&buyer)
        .form([
            ("kind", "refund".to_owned()),
            (
                "reason",
                "The print arrived with a deep scratch across the image.".to_owned(),
            ),
        ])
        .await
        .assert_redirect();

    let request = MerchReturn::first_where(MerchReturn::order_id.eq(order.id))
        .await?
        .expect("the return request exists");
    assert_eq!(request.status, MerchReturnStatus::Requested);

    app.patch(format!("/admin/merch/returns/{}", request.id))
        .acting_as(&admin)
        .form([
            ("action", "refund".to_owned()),
            ("admin_note", "Approved after photo review".to_owned()),
        ])
        .await
        .assert_redirect();

    let request = MerchReturn::find_or_fail(request.id).await?;
    assert_eq!(request.status, MerchReturnStatus::Completed);

    let order = MerchOrder::find_or_fail(order.id).await?;
    assert_eq!(order.status, MerchOrderStatus::Refunded);
    assert_eq!(order.payment_status, app::models::MerchPaymentStatus::Refunded);

    let buyer_wallet = Wallet::first_where(Wallet::user_id.eq(buyer.id))
        .await?
        .expect("the buyer has a wallet");
    assert_eq!(buyer_wallet.balance_cents, 500_000);

    let royalty = MerchRoyalty::first_where(MerchRoyalty::order_id.eq(order.id))
        .await?
        .expect("the royalty exists");
    assert_eq!(royalty.status, RoyaltyStatus::Reversed);

    let owner_wallet = Wallet::first_where(Wallet::user_id.eq(owner.id))
        .await?
        .expect("the artist has a wallet");
    assert_eq!(owner_wallet.balance_cents, 0);

    Ok(())
}

#[laravel::test]
async fn an_approved_replacement_creates_a_new_fulfilment(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let fixture = fixture().await?;
    let owner = User::factory().create().await?;
    let buyer = User::factory().create().await?;
    let vendor_user = User::factory().create().await?;
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    let photo = upload_photo(&app, &owner).await?;
    let design = create_design(&app, &buyer, &fixture.product, &fixture.variant, &photo).await?;
    create_vendor(&app, &vendor_user).await?;

    wallets::credit(
        buyer.id,
        500_000,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;
    let order = place_order(&app, &buyer, &design).await?;

    app.patch(format!("/vendor/orders/{}", order.reference))
        .acting_as(&vendor_user)
        .form([
            ("status", "shipped".to_owned()),
            ("courier", "Pathao".to_owned()),
            ("tracking_number", "REP-12345".to_owned()),
        ])
        .await
        .assert_redirect();

    app.patch(format!("/vendor/orders/{}", order.reference))
        .acting_as(&vendor_user)
        .form([("status", "delivered".to_owned())])
        .await
        .assert_redirect();

    app.post(format!("/merch/orders/{}/returns", order.reference))
        .acting_as(&buyer)
        .form([
            ("kind", "replacement".to_owned()),
            ("reason", "The product colour is different from the preview.".to_owned()),
        ])
        .await
        .assert_redirect();

    let request = MerchReturn::first_where(MerchReturn::order_id.eq(order.id))
        .await?
        .expect("the return request exists");

    app.patch(format!("/admin/merch/returns/{}", request.id))
        .acting_as(&admin)
        .form([("action", "replacement".to_owned())])
        .await
        .assert_redirect();

    let request = MerchReturn::find_or_fail(request.id).await?;
    let replacement_id = request.replacement_order_id.expect("a replacement order was created");
    let replacement = MerchOrder::find_or_fail(replacement_id).await?;
    assert_eq!(replacement.replacement_for_order_id, Some(order.id));
    assert_eq!(replacement.payment_method, "replacement");
    assert_eq!(replacement.charge_cents, 0);
    assert_eq!(replacement.total_cents, 0);

    let fulfillment =
        app::models::MerchFulfillment::first_where(app::models::MerchFulfillment::order_id.eq(replacement.id))
            .await?
            .expect("the replacement is queued for fulfilment");
    assert_eq!(fulfillment.status, app::models::FulfillmentStatus::Queued);

    Ok(())
}

fn app_requiring_kyc() -> Application {
    app::testing::configure().with_env("MONEY_REQUIRE_KYC", "true").create()
}

#[laravel::test(app = app_requiring_kyc)]
async fn withdrawals_require_an_approved_identity_profile(app: Application) -> laravel::Result<()> {
    let seller = User::factory().create().await?;

    wallets::credit(
        seller.id,
        500_000,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;

    app.post("/studio/wallet/payouts")
        .acting_as(&seller)
        .form([
            ("amount", "1000".to_owned()),
            ("method", "bkash".to_owned()),
            ("destination", "+8801712345678".to_owned()),
        ])
        .await
        .assert_invalid(&["kyc"]);

    let profile = KycProfile::factory()
        .state(|profile, _| profile.status(KycStatus::Verified))
        .create()
        .await?;
    // Attach the verified profile to the seller rather than the factory's user.
    let mut profile = profile;
    laravel::model::update!(profile { user_id: seller.id }).await?;

    app.post("/studio/wallet/payouts")
        .acting_as(&seller)
        .form([
            ("amount", "1000".to_owned()),
            ("method", "bkash".to_owned()),
            ("destination", "+8801712345678".to_owned()),
        ])
        .await
        .assert_redirect();

    let profile = KycProfile::first_where(KycProfile::user_id.eq(seller.id))
        .await?
        .expect("the profile exists");
    assert_eq!(profile.status, KycStatus::Verified);

    Ok(())
}

fn app_with_gelato() -> Application {
    app::testing::configure()
        .with_env("MERCH_GELATO_API_KEY", "test-key")
        .with_env("MERCH_GELATO_BASE_URL", "https://order.gelatoapis.com/v4")
        .create()
}

#[laravel::test(app = app_with_gelato)]
async fn a_global_order_is_submitted_to_gelato_with_a_signed_print_file(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let http = client::fake().with("order.gelatoapis.com/*", |request: &client::Request| {
        assert_eq!(request.header("x-api-key"), Some("test-key"));
        let body = String::from_utf8_lossy(request.body());
        assert!(body.contains("\"productUid\":\"gelato-tee-uid\""));
        assert!(body.contains("/partner/print-files/"));

        serde_json::json!({ "id": "gelato-order-1" })
    });
    let fixture = fixture().await?;
    let owner = User::factory().create().await?;
    let buyer = User::factory().create().await?;
    let photo = upload_photo(&app, &owner).await?;
    let mut variant = MerchVariant::find_or_fail(fixture.variant.id).await?;

    update!(variant {
        provider_sku: Some("gelato-tee-uid".to_owned())
    })
    .await?;
    create!(MerchMarketConfig {
        product_id: fixture.product.id,
        region: MerchRegion::Global,
        currency: "USD".to_owned(),
        base_price_cents: 2_900_i64,
        unit_cost_cents: 1_600_i64,
        shipping_cents: 700_i64,
        fulfillment_provider: FulfillmentProvider::Gelato,
        provider_sku: None::<String>,
        estimated_days_min: 7_i32,
        estimated_days_max: 14_i32,
        active: true,
    })
    .await?;

    let design = create_design(&app, &buyer, &fixture.product, &variant, &photo).await?;
    wallets::credit(
        buyer.id,
        500_000,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;

    app.post(format!("/merch/checkout/{}", design.public_id))
        .acting_as(&buyer)
        .form([
            ("region", "global".to_owned()),
            ("payment_method", "wallet".to_owned()),
            ("quantity", "1".to_owned()),
            ("contact_name", "Naba Customer".to_owned()),
            ("contact_phone", "+8801700000000".to_owned()),
            ("address_line", "12 Example Street".to_owned()),
            ("city", "London".to_owned()),
            ("country", "United Kingdom".to_owned()),
            ("country_code", "GB".to_owned()),
        ])
        .await
        .assert_redirect_contains("/merch/orders/");

    let order = MerchOrder::first_where(MerchOrder::user_id.eq(buyer.id))
        .await?
        .expect("the order exists");
    let fulfillment = app::models::MerchFulfillment::first_where(app::models::MerchFulfillment::order_id.eq(order.id))
        .await?
        .expect("the fulfillment exists");

    SubmitMerchFulfillment {
        fulfillment_id: fulfillment.id,
    }
    .handle()
    .await?;

    let fulfillment = app::models::MerchFulfillment::find_or_fail(fulfillment.id).await?;
    assert_eq!(fulfillment.status, app::models::FulfillmentStatus::Submitted);
    assert_eq!(fulfillment.external_id.as_deref(), Some("gelato-order-1"));
    assert!(fulfillment.download_token.is_some());

    app.get(format!("/partner/print-files/{}", fulfillment.download_token.unwrap()))
        .await
        .assert_ok();

    http.assert_sent_count(1);

    Ok(())
}

fn app_with_webhook_secret() -> Application {
    app::testing::configure()
        .with_env("MERCH_WEBHOOK_SECRET", "whsec_test")
        .create()
}

#[laravel::test(app = app_with_webhook_secret)]
async fn a_print_partner_webhook_updates_the_order_and_releases_the_royalty(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let fixture = fixture().await?;
    let owner = User::factory().create().await?;
    let buyer = User::factory().create().await?;
    let photo = upload_photo(&app, &owner).await?;
    let design = create_design(&app, &buyer, &fixture.product, &fixture.variant, &photo).await?;

    wallets::credit(
        buyer.id,
        500_000,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;
    let order = place_order(&app, &buyer, &design).await?;

    app.post("/webhooks/merch/gelato?token=wrong")
        .json(serde_json::json!({ "orderReferenceId": order.reference, "fulfillmentStatus": "shipped" }))
        .await
        .assert_not_found();

    app.post("/webhooks/merch/gelato?token=whsec_test")
        .json(serde_json::json!({
            "orderReferenceId": order.reference,
            "fulfillmentStatus": "shipped",
            "trackingCode": "GEL-9988",
            "trackingUrl": "https://example.com/track/GEL-9988",
            "carrier": "DHL"
        }))
        .await
        .assert_ok();

    let order = MerchOrder::find_or_fail(order.id).await?;
    assert_eq!(order.status, MerchOrderStatus::Shipped);
    assert_eq!(order.tracking_number.as_deref(), Some("GEL-9988"));

    let royalty = MerchRoyalty::first_where(MerchRoyalty::order_id.eq(order.id))
        .await?
        .expect("the royalty exists");
    assert_eq!(royalty.status, RoyaltyStatus::Credited);

    Ok(())
}

fn app_with_printful() -> Application {
    app::testing::configure()
        .with_env("MERCH_PRINTFUL_API_KEY", "printful-key")
        .create()
}

#[laravel::test(app = app_with_printful)]
async fn a_global_order_is_submitted_to_printful(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let _originals = storage::fake("gallery-originals")?;
    let http = client::fake().with("api.printful.com/*", |request: &client::Request| {
        assert_eq!(request.header("authorization"), Some("Bearer printful-key"));
        let body = String::from_utf8_lossy(request.body());
        assert!(body.contains("\"variant_id\":12345"));

        serde_json::json!({ "result": { "id": 987 } })
    });
    let fixture = fixture().await?;
    let owner = User::factory().create().await?;
    let buyer = User::factory().create().await?;
    let photo = upload_photo(&app, &owner).await?;
    let mut variant = MerchVariant::find_or_fail(fixture.variant.id).await?;

    update!(variant {
        provider_sku: Some("12345".to_owned())
    })
    .await?;
    create!(MerchMarketConfig {
        product_id: fixture.product.id,
        region: MerchRegion::Global,
        currency: "USD".to_owned(),
        base_price_cents: 2_900_i64,
        unit_cost_cents: 1_600_i64,
        shipping_cents: 700_i64,
        fulfillment_provider: FulfillmentProvider::Printful,
        provider_sku: None::<String>,
        estimated_days_min: 7_i32,
        estimated_days_max: 14_i32,
        active: true,
    })
    .await?;

    let design = create_design(&app, &buyer, &fixture.product, &variant, &photo).await?;
    wallets::credit(
        buyer.id,
        500_000,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;

    app.post(format!("/merch/checkout/{}", design.public_id))
        .acting_as(&buyer)
        .form([
            ("region", "global".to_owned()),
            ("payment_method", "wallet".to_owned()),
            ("quantity", "1".to_owned()),
            ("contact_name", "Naba Customer".to_owned()),
            ("contact_phone", "+8801700000000".to_owned()),
            ("address_line", "12 Example Street".to_owned()),
            ("city", "London".to_owned()),
            ("country", "United Kingdom".to_owned()),
            ("country_code", "GB".to_owned()),
        ])
        .await
        .assert_redirect_contains("/merch/orders/");

    let order = MerchOrder::first_where(MerchOrder::user_id.eq(buyer.id))
        .await?
        .expect("the order exists");
    let fulfillment = app::models::MerchFulfillment::first_where(app::models::MerchFulfillment::order_id.eq(order.id))
        .await?
        .expect("the fulfillment exists");

    SubmitMerchFulfillment {
        fulfillment_id: fulfillment.id,
    }
    .handle()
    .await?;

    let fulfillment = app::models::MerchFulfillment::find_or_fail(fulfillment.id).await?;
    assert_eq!(fulfillment.status, app::models::FulfillmentStatus::Submitted);
    assert_eq!(fulfillment.external_id.as_deref(), Some("987"));
    http.assert_sent_count(1);

    Ok(())
}
