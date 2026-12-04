use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::actions::merch::{fulfillment, pricing};
use crate::actions::wallets;
use crate::models::{
    DesignStatus, MerchDesign, MerchFulfillment, MerchOrder, MerchOrderItem, MerchOrderStatus, MerchPaymentMethod,
    MerchPaymentStatus, MerchProduct, MerchRegion, MerchRoyalty, MerchVariant, OrderItemSnapshot, Photo, RoyaltyStatus,
    User, WalletTransactionKind,
};

pub struct Checkout {
    pub region: MerchRegion,
    pub payment_method: MerchPaymentMethod,
    pub quantity: i32,
    pub contact_name: String,
    pub contact_phone: String,
    pub address_line: String,
    pub city: String,
    pub postal_code: Option<String>,
    pub country: String,
    pub country_code: String,
    pub notes: Option<String>,
}

pub async fn place(user: &User, design: &MerchDesign, checkout: Checkout) -> laravel::Result<MerchOrder> {
    if design.user_id != user.id {
        return Err(laravel::abort(404));
    }

    if !matches!(design.status, DesignStatus::Draft) {
        return Err(invalid("design", "This design has already been ordered."));
    }

    if checkout.payment_method == MerchPaymentMethod::Cod && checkout.region != MerchRegion::Bd {
        return Err(invalid(
            "payment_method",
            "Cash on delivery is available in Bangladesh only.",
        ));
    }

    let photo = Photo::find_or_fail(design.photo_id).await?;
    let product = MerchProduct::find_or_fail(design.product_id).await?;
    let variant = MerchVariant::find_or_fail(design.variant_id).await?;
    let quote = pricing::quote(&photo, &product, &variant, checkout.region, checkout.quantity).await?;
    let design = design.clone();
    let user_id = user.id;
    let payment_status = match checkout.payment_method {
        MerchPaymentMethod::Wallet => MerchPaymentStatus::Paid,
        MerchPaymentMethod::Cod => MerchPaymentStatus::Unpaid,
    };

    let order = laravel::db::transaction(async |_| {
        let now = laravel::now().timestamp();
        let reference = format!("NB-{}", laravel::str::random(10).to_uppercase());
        let mut design = design.clone();
        let mut order = create!(MerchOrder {
            reference,
            user_id,
            status: MerchOrderStatus::PendingPayment,
            payment_status,
            region: quote.region,
            currency: quote.currency.clone(),
            subtotal_cents: quote.subtotal_cents,
            shipping_cents: quote.shipping_cents,
            total_cents: quote.total_cents,
            charge_cents: quote.charge_cents,
            charge_currency: quote.charge_currency.clone(),
            cost_cents: quote.cost_cents,
            royalty_cents: quote.royalty_cents,
            platform_fee_cents: quote.platform_fee_cents,
            payment_method: checkout.payment_method.slug().to_owned(),
            contact_name: checkout.contact_name.trim(),
            contact_phone: checkout.contact_phone.trim(),
            address_line: checkout.address_line.trim(),
            city: checkout.city.trim(),
            postal_code: checkout
                .postal_code
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned),
            country: checkout.country.trim(),
            country_code: checkout.country_code.trim().to_uppercase(),
            vendor_id: None::<i64>,
            replacement_for_order_id: None::<i64>,
            notes: checkout
                .notes
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned),
            placed_at: now,
            paid_at: if payment_status == MerchPaymentStatus::Paid {
                Some(now)
            } else {
                None
            },
            production_at: None::<Timestamp>,
            shipped_at: None::<Timestamp>,
            delivered_at: None::<Timestamp>,
            cancelled_at: None::<Timestamp>,
            tracking_number: None::<String>,
            tracking_url: None::<String>,
            courier: None::<String>,
        })
        .await?;

        let snapshot = OrderItemSnapshot {
            product_name: product.name.clone(),
            product_slug: product.slug.clone(),
            mockup: product.mockup,
            variant_name: variant.name.clone(),
            color_name: variant.color_name.clone(),
            color_hex: variant.color_hex.clone(),
            size: variant.size.clone(),
            photo_title: photo.title.clone(),
            photo_author: photo.author.clone(),
            photo_slug: photo.slug.clone(),
            photo_storage_path: photo.storage_path.clone(),
            transform: design.transform,
            print_x: product.print_x,
            print_y: product.print_y,
            print_width: product.print_width,
            print_height: product.print_height,
            preview_path: design.preview_path.clone(),
            royalty_percent: quote.royalty_percent,
            rights_holder: quote.rights_holder_name.clone(),
        };

        let item = create!(MerchOrderItem {
            order_id: order.id,
            design_id: Some(design.id),
            product_id: Some(product.id),
            variant_id: Some(variant.id),
            photo_id: Some(photo.id),
            quantity: quote.quantity,
            unit_price_cents: quote.unit_price_cents,
            unit_cost_cents: quote.unit_cost_cents,
            royalty_cents: quote.royalty_cents,
            currency: quote.currency.clone(),
            snapshot,
            print_file_path: design.print_file_path.clone(),
        })
        .await?;

        if let Some(owner_id) = quote.rights_holder_id
            && quote.royalty_cents > 0
        {
            create!(MerchRoyalty {
                order_id: order.id,
                order_item_id: item.id,
                photo_id: Some(photo.id),
                owner_id,
                currency: quote.currency.clone(),
                amount_cents: quote.royalty_cents,
                rate_percent: quote.royalty_percent,
                status: RoyaltyStatus::Pending,
                credited_at: None::<Timestamp>,
            })
            .await?;
        }

        if checkout.payment_method == MerchPaymentMethod::Wallet {
            wallets::charge(
                user_id,
                quote.charge_cents,
                Some(("merch_order", order.id)),
                Some(format!("Merchandise order {}", order.reference)),
            )
            .await?;
        }

        update!(order {
            status: MerchOrderStatus::Paid,
        })
        .await?;

        update!(design {
            status: DesignStatus::Ordered,
        })
        .await?;

        Ok(order)
    })
    .await?;

    if let Err(error) = fulfillment::queue(&order).await {
        tracing::error!(order = order.id, %error, "merch fulfilment could not be queued");
    }

    if let Ok(Some(item)) = MerchOrderItem::query()
        .filter(MerchOrderItem::order_id.eq(order.id))
        .first()
        .await
    {
        crate::notifications::notify_merch_order(
            user,
            order.reference.clone(),
            item.snapshot.photo_title.clone(),
            order.total_cents,
            &order.currency,
        )
        .await;
    }

    MerchOrder::find_or_fail(order.id).await
}

pub async fn cancel(order: &mut MerchOrder, reason: Option<&str>) -> laravel::Result<()> {
    if !order.status.can_cancel_before_production() {
        return Err(invalid("order", "This order has already entered production."));
    }

    laravel::db::transaction(async |_| {
        if order.payment_status == MerchPaymentStatus::Paid {
            wallets::credit(
                order.user_id,
                order.charge_cents,
                WalletTransactionKind::MerchOrderRefund,
                Some(("merch_order", order.id)),
                Some(reason.unwrap_or("Merchandise order cancelled").to_owned()),
            )
            .await?;
        }

        reverse_pending_royalties(order).await?;

        let mut fulfillments = MerchFulfillment::query()
            .filter(MerchFulfillment::order_id.eq(order.id))
            .get()
            .await?;

        for fulfillment in &mut fulfillments {
            fulfillment::mark_cancelled(fulfillment, reason.unwrap_or("Order cancelled")).await?;
        }

        update!(order {
            status: MerchOrderStatus::Cancelled,
            payment_status: if order.payment_status == MerchPaymentStatus::Paid {
                MerchPaymentStatus::Refunded
            } else {
                order.payment_status
            },
            cancelled_at: Some(laravel::now().timestamp()),
        })
        .await?;

        if let Some(design_id) = MerchOrderItem::query()
            .filter(MerchOrderItem::order_id.eq(order.id))
            .value(MerchOrderItem::design_id)
            .await?
            .flatten()
            && let Some(mut design) = MerchDesign::query().find(design_id).await?
        {
            update!(design {
                status: DesignStatus::Draft
            })
            .await?;
        }

        Ok(())
    })
    .await
}

pub async fn mark_in_production(order: &mut MerchOrder) -> laravel::Result<()> {
    if matches!(
        order.status,
        MerchOrderStatus::Cancelled | MerchOrderStatus::Refunded | MerchOrderStatus::Delivered
    ) {
        return Err(invalid("order", "This order can no longer move into production."));
    }

    update!(order {
        status: MerchOrderStatus::InProduction,
        production_at: Some(order.production_at.unwrap_or_else(|| laravel::now().timestamp())),
    })
    .await?;

    Ok(())
}

pub async fn mark_shipped(
    order: &mut MerchOrder,
    courier: &str,
    tracking_number: &str,
    tracking_url: Option<&str>,
) -> laravel::Result<()> {
    if matches!(
        order.status,
        MerchOrderStatus::Cancelled | MerchOrderStatus::Refunded | MerchOrderStatus::Delivered
    ) {
        return Err(invalid("order", "This order can no longer be shipped."));
    }

    let courier = courier.trim();
    let tracking_number = tracking_number.trim();

    if courier.len() < 2 {
        return Err(invalid("courier", "Enter the courier that is carrying this parcel."));
    }

    if tracking_number.len() < 4 {
        return Err(invalid("tracking_number", "Enter the parcel's tracking number."));
    }

    laravel::db::transaction(async |_| {
        update!(order {
            status: MerchOrderStatus::Shipped,
            shipped_at: Some(order.shipped_at.unwrap_or_else(|| laravel::now().timestamp())),
            courier: Some(courier.to_owned()),
            tracking_number: Some(tracking_number.to_owned()),
            tracking_url: tracking_url.map(str::to_owned),
        })
        .await?;

        if order.payment_status == MerchPaymentStatus::Paid {
            release_royalties(order).await?;
        }

        Ok(())
    })
    .await?;

    crate::notifications::notify_merch_shipped(order).await;

    Ok(())
}

pub async fn mark_delivered(order: &mut MerchOrder) -> laravel::Result<()> {
    if matches!(
        order.status,
        MerchOrderStatus::Cancelled | MerchOrderStatus::Refunded | MerchOrderStatus::Delivered
    ) {
        return Err(invalid("order", "This order can no longer be marked delivered."));
    }

    laravel::db::transaction(async |_| {
        update!(order {
            status: MerchOrderStatus::Delivered,
            delivered_at: Some(order.delivered_at.unwrap_or_else(|| laravel::now().timestamp())),
        })
        .await?;

        if order.payment_status == MerchPaymentStatus::Paid {
            release_royalties(order).await?;
        }

        Ok(())
    })
    .await
}

pub async fn collect_payment(order: &mut MerchOrder) -> laravel::Result<()> {
    if order.payment_status == MerchPaymentStatus::Paid {
        return Ok(());
    }

    laravel::db::transaction(async |_| {
        update!(order {
            payment_status: MerchPaymentStatus::Paid,
            paid_at: Some(order.paid_at.unwrap_or_else(|| laravel::now().timestamp())),
        })
        .await?;

        release_royalties(order).await?;

        Ok(())
    })
    .await
}

pub async fn release_royalties(order: &MerchOrder) -> laravel::Result<()> {
    laravel::db::transaction(async |_| {
        let royalties = MerchRoyalty::query()
            .filter(MerchRoyalty::order_id.eq(order.id))
            .filter(MerchRoyalty::status.eq(RoyaltyStatus::Pending))
            .lock_for_update()
            .get()
            .await?;

        for royalty in royalties {
            wallets::credit(
                royalty.owner_id,
                royalty.amount_cents,
                WalletTransactionKind::MerchRoyalty,
                Some(("merch_royalty", royalty.id)),
                Some(format!("Royalty for order {}", order.reference)),
            )
            .await?;

            let mut royalty = royalty;
            let owner_id = royalty.owner_id;
            let amount_cents = royalty.amount_cents;
            let currency = royalty.currency.clone();
            let photo_title = Photo::query()
                .filter(Photo::id.eq(royalty.photo_id.unwrap_or(0)))
                .value(Photo::title)
                .await?
                .unwrap_or_else(|| order.reference.clone());

            update!(royalty {
                status: RoyaltyStatus::Credited,
                credited_at: Some(laravel::now().timestamp()),
            })
            .await?;

            if let Ok(Some(owner)) = User::query().find(owner_id).await {
                crate::notifications::notify_merch_royalty(&owner, photo_title, amount_cents, &currency).await;
            }
        }

        Ok(())
    })
    .await
}

pub async fn reverse_pending_royalties(order: &MerchOrder) -> laravel::Result<()> {
    MerchRoyalty::query()
        .filter(MerchRoyalty::order_id.eq(order.id))
        .filter(MerchRoyalty::status.eq(RoyaltyStatus::Pending))
        .update_values(laravel::db::values! { "status": "reversed" })
        .await?;

    Ok(())
}

fn invalid(field: &str, message: impl Into<String>) -> laravel::Error {
    laravel::validation::InvalidInput::new().with(field, message).into()
}

pub async fn replacement(original: &MerchOrder) -> laravel::Result<MerchOrder> {
    let item = MerchOrderItem::query()
        .filter(MerchOrderItem::order_id.eq(original.id))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("the original order has no items"))?;
    let reference = format!("NB-R-{}", laravel::str::random(8).to_uppercase());
    let order = laravel::db::transaction(async |_| {
        let now = laravel::now().timestamp();
        let mut order = create!(MerchOrder {
            reference,
            user_id: original.user_id,
            status: MerchOrderStatus::Paid,
            payment_status: MerchPaymentStatus::Paid,
            region: original.region,
            currency: original.currency.clone(),
            subtotal_cents: 0_i64,
            shipping_cents: 0_i64,
            total_cents: 0_i64,
            charge_cents: 0_i64,
            charge_currency: original.charge_currency.clone(),
            cost_cents: item.unit_cost_cents.saturating_mul(i64::from(item.quantity)),
            royalty_cents: item.royalty_cents,
            platform_fee_cents: item
                .unit_cost_cents
                .saturating_mul(i64::from(item.quantity))
                .saturating_add(item.royalty_cents)
                .saturating_neg(),
            payment_method: "replacement".to_owned(),
            contact_name: original.contact_name.clone(),
            contact_phone: original.contact_phone.clone(),
            address_line: original.address_line.clone(),
            city: original.city.clone(),
            postal_code: original.postal_code.clone(),
            country: original.country.clone(),
            country_code: original.country_code.clone(),
            vendor_id: None::<i64>,
            notes: Some(format!("Replacement for {}", original.reference)),
            replacement_for_order_id: Some(original.id),
            placed_at: now,
            paid_at: Some(now),
            production_at: None::<Timestamp>,
            shipped_at: None::<Timestamp>,
            delivered_at: None::<Timestamp>,
            cancelled_at: None::<Timestamp>,
            tracking_number: None::<String>,
            tracking_url: None::<String>,
            courier: None::<String>,
        })
        .await?;
        let replaced = create!(MerchOrderItem {
            order_id: order.id,
            design_id: item.design_id,
            product_id: item.product_id,
            variant_id: item.variant_id,
            photo_id: item.photo_id,
            quantity: item.quantity,
            unit_price_cents: 0_i64,
            unit_cost_cents: item.unit_cost_cents,
            royalty_cents: item.royalty_cents,
            currency: item.currency.clone(),
            snapshot: item.snapshot.clone(),
            print_file_path: item.print_file_path.clone(),
        })
        .await?;
        let royalties = MerchRoyalty::query()
            .filter(MerchRoyalty::order_id.eq(original.id))
            .get()
            .await?;

        for royalty in royalties {
            create!(MerchRoyalty {
                order_id: order.id,
                order_item_id: replaced.id,
                photo_id: royalty.photo_id,
                owner_id: royalty.owner_id,
                currency: royalty.currency.clone(),
                amount_cents: royalty.amount_cents,
                rate_percent: royalty.rate_percent,
                status: RoyaltyStatus::Pending,
                credited_at: None::<Timestamp>,
            })
            .await?;
        }

        update!(order {
            status: MerchOrderStatus::Paid
        })
        .await?;

        Ok(order)
    })
    .await?;

    if let Err(error) = fulfillment::queue(&order).await {
        tracing::error!(order = order.id, %error, "replacement fulfilment could not be queued");
    }

    MerchOrder::find_or_fail(order.id).await
}
