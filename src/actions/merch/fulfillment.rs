use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::jobs::SubmitMerchFulfillment;
use crate::models::{
    FulfillmentProvider, FulfillmentStatus, MerchFulfillment, MerchFulfillmentEvent, MerchMarketConfig, MerchOrder,
    MerchOrderItem, MerchVendor,
};

pub async fn queue(order: &MerchOrder) -> laravel::Result<MerchFulfillment> {
    let item = MerchOrderItem::query()
        .filter(MerchOrderItem::order_id.eq(order.id))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("the order has no items"))?;
    let product_id = item
        .product_id
        .ok_or_else(|| laravel::Error::msg("the order item has no product"))?;
    let market = MerchMarketConfig::query()
        .filter(MerchMarketConfig::product_id.eq(product_id))
        .filter(MerchMarketConfig::region.eq(order.region))
        .first()
        .await?;
    let provider = market
        .as_ref()
        .map(|market| market.fulfillment_provider)
        .unwrap_or(FulfillmentProvider::LocalVendor);
    let vendor = if provider.is_local() {
        vendor_for(&item).await?
    } else {
        None
    };

    let download_token = laravel::str::random(48);
    let mut fulfillment = create!(MerchFulfillment {
        order_id: order.id,
        provider,
        vendor_id: vendor.as_ref().map(|vendor| vendor.id),
        status: FulfillmentStatus::Queued,
        external_id: None::<String>,
        request_payload: Some(json!({
            "order_reference": order.reference,
            "region": order.region,
            "currency": order.currency,
            "quantity": item.quantity,
        })),
        response_payload: None::<serde_json::Value>,
        error: None::<String>,
        submitted_at: None::<laravel::time::Timestamp>,
        completed_at: None::<laravel::time::Timestamp>,
        download_token: Some(download_token),
        download_expires_at: Some(laravel::now().plus(14.days()).timestamp()),
        attempts: 0_i32,
        next_attempt_at: None::<laravel::time::Timestamp>,
    })
    .await?;

    if let Some(vendor) = &vendor {
        let mut order = order.clone();

        update!(order {
            vendor_id: Some(vendor.id)
        })
        .await?;
    }

    record(
        &fulfillment,
        FulfillmentStatus::Queued,
        if provider.is_local() {
            "Order placed in the local partner queue"
        } else {
            "Order queued for the international print partner"
        },
        Some(json!({ "provider": provider.slug(), "vendor_id": vendor.as_ref().map(|vendor| vendor.id) })),
    )
    .await?;

    fulfillment.vendor_id = vendor.as_ref().map(|vendor| vendor.id);

    if !provider.is_local()
        && let Err(error) = (SubmitMerchFulfillment {
            fulfillment_id: fulfillment.id,
        })
        .dispatch()
        .await
    {
        tracing::warn!(fulfillment = fulfillment.id, %error, "could not queue partner submission");
    }

    Ok(fulfillment)
}

pub async fn record(
    fulfillment: &MerchFulfillment,
    status: FulfillmentStatus,
    message: &str,
    data: Option<serde_json::Value>,
) -> laravel::Result<()> {
    create!(MerchFulfillmentEvent {
        fulfillment_id: fulfillment.id,
        status,
        message,
        data,
    })
    .await?;

    Ok(())
}

pub async fn mark_in_production(fulfillment: &mut MerchFulfillment) -> laravel::Result<()> {
    update!(fulfillment {
        status: FulfillmentStatus::InProduction,
        submitted_at: Some(fulfillment.submitted_at.unwrap_or_else(|| laravel::now().timestamp())),
    })
    .await?;

    record(
        fulfillment,
        FulfillmentStatus::InProduction,
        "The print partner started production",
        None,
    )
    .await
}

pub async fn mark_shipped(fulfillment: &mut MerchFulfillment) -> laravel::Result<()> {
    update!(fulfillment {
        status: FulfillmentStatus::Shipped,
        completed_at: Some(laravel::now()),
    })
    .await?;

    record(
        fulfillment,
        FulfillmentStatus::Shipped,
        "Parcel handed to the courier",
        None,
    )
    .await
}

pub async fn mark_delivered(fulfillment: &mut MerchFulfillment) -> laravel::Result<()> {
    update!(fulfillment {
        status: FulfillmentStatus::Delivered,
        completed_at: Some(fulfillment.completed_at.unwrap_or_else(|| laravel::now().timestamp())),
    })
    .await?;

    record(
        fulfillment,
        FulfillmentStatus::Delivered,
        "Parcel delivered to the customer",
        None,
    )
    .await
}

pub async fn mark_cancelled(fulfillment: &mut MerchFulfillment, reason: &str) -> laravel::Result<()> {
    update!(fulfillment {
        status: FulfillmentStatus::Cancelled,
        error: Some(reason.to_owned()),
    })
    .await?;

    record(fulfillment, FulfillmentStatus::Cancelled, reason, None).await
}

async fn vendor_for(item: &MerchOrderItem) -> laravel::Result<Option<MerchVendor>> {
    let vendors = MerchVendor::query()
        .filter(MerchVendor::active.eq(true))
        .order_by(MerchVendor::id)
        .get()
        .await?;

    Ok(vendors.into_iter().find(|vendor| vendor.handles(item.snapshot.mockup)))
}
