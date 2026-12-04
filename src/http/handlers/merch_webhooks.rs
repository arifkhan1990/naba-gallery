use laravel::http::{Json, Request};
use laravel::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::actions::merch::{fulfillment, orders};
use crate::models::{FulfillmentStatus, MerchFulfillment, MerchOrder, MerchOrderStatus};

#[laravel::query]
#[derive(Clone, Default)]
pub struct WebhookQuery {
    pub token: Option<String>,
}

pub async fn store(
    Params(provider): Params<String>,
    Query(query): Query<WebhookQuery>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let config = laravel::config();
    let merch = config.section::<crate::config::Merch>();
    let expected = merch.webhook_secret().ok_or_else(|| laravel::abort(404))?;
    let token = request
        .header("x-merch-webhook-secret")
        .or(query.token.as_deref())
        .ok_or_else(|| laravel::abort(404))?;

    laravel::abort_unless(secure_eq(expected, token), 404)?;

    let payload: Value = request.json()?;
    let order = order_for(&payload).await?.ok_or_else(|| laravel::abort(404))?;
    let mut fulfillments = MerchFulfillment::query()
        .filter(MerchFulfillment::order_id.eq(order.id))
        .get()
        .await?;
    let status = status_for(&payload);
    let courier = string_at(&payload, &["carrier"])
        .or_else(|| string_at(&payload, &["courier"]))
        .or_else(|| string_at(&payload, &["shipment", "carrier"]))
        .or_else(|| string_at(&payload, &["data", "shipment", "carrier"]))
        .unwrap_or_else(|| "Print partner".to_owned());
    let tracking = string_at(&payload, &["trackingCode"])
        .or_else(|| string_at(&payload, &["tracking_number"]))
        .or_else(|| string_at(&payload, &["shipment", "tracking_number"]))
        .or_else(|| string_at(&payload, &["shipment", "trackingCode"]))
        .or_else(|| string_at(&payload, &["data", "shipment", "tracking_number"]))
        .or_else(|| string_at(&payload, &["data", "shipment", "trackingCode"]))
        .unwrap_or_else(|| order.reference.clone());
    let tracking_url = string_at(&payload, &["trackingUrl"])
        .or_else(|| string_at(&payload, &["tracking_url"]))
        .or_else(|| string_at(&payload, &["shipment", "tracking_url"]))
        .or_else(|| string_at(&payload, &["data", "shipment", "tracking_url"]));
    let mut order = order;

    match status.as_str() {
        "shipped" | "fulfilled" | "completed" => {
            if order.status != MerchOrderStatus::Shipped && order.status != MerchOrderStatus::Delivered {
                orders::mark_shipped(&mut order, &courier, &tracking, tracking_url.as_deref()).await?;
            }

            if order.status != MerchOrderStatus::Delivered {
                for fulfillment in &mut fulfillments {
                    if fulfillment.status != FulfillmentStatus::Delivered {
                        fulfillment::mark_shipped(fulfillment).await?;
                    }
                }
            }
        }
        "delivered" => {
            if order.status != MerchOrderStatus::Delivered {
                orders::mark_delivered(&mut order).await?;
            }

            for fulfillment in &mut fulfillments {
                fulfillment::mark_delivered(fulfillment).await?;
            }
        }
        "in_production" | "printing" | "processing" | "submitted" => {
            if order.status != MerchOrderStatus::InProduction {
                orders::mark_in_production(&mut order).await?;
            }

            for fulfillment in &mut fulfillments {
                fulfillment::mark_in_production(fulfillment).await?;
            }
        }
        "cancelled" | "canceled" => {
            if order.status.can_cancel_before_production() {
                orders::cancel(&mut order, Some("Cancelled by the print partner")).await?;
            } else {
                for fulfillment in &mut fulfillments {
                    fulfillment::mark_cancelled(fulfillment, "Cancelled by the print partner").await?;
                }
            }
        }
        _ => {
            for fulfillment in &mut fulfillments {
                fulfillment::record(
                    fulfillment,
                    fulfillment.status,
                    &format!("{provider} webhook: {status}"),
                    Some(payload.clone()),
                )
                .await?;
            }
        }
    }

    Ok(Json(json!({ "ok": true, "status": status })))
}

async fn order_for(payload: &Value) -> laravel::Result<Option<MerchOrder>> {
    if let Some(reference) = payload
        .get("orderReferenceId")
        .and_then(value_string)
        .or_else(|| payload.get("external_id").and_then(value_string))
        .or_else(|| {
            payload
                .get("data")
                .and_then(|data| data.get("order"))
                .and_then(|order| order.get("external_id"))
                .and_then(value_string)
        })
    {
        return MerchOrder::query()
            .filter(MerchOrder::reference.eq(reference))
            .first()
            .await;
    }

    if let Some(external_id) = payload
        .get("orderId")
        .and_then(value_string)
        .or_else(|| payload.get("id").and_then(value_string))
    {
        let fulfillment = MerchFulfillment::query()
            .filter(MerchFulfillment::external_id.eq(external_id))
            .first()
            .await?;

        if let Some(fulfillment) = fulfillment {
            return MerchOrder::query().find(fulfillment.order_id).await;
        }
    }

    Ok(None)
}

fn value_string(value: &Value) -> Option<String> {
    value
        .as_str()
        .map(str::to_owned)
        .or_else(|| value.as_i64().map(|number| number.to_string()))
}

fn status_for(payload: &Value) -> String {
    let status = payload
        .get("fulfillmentStatus")
        .and_then(Value::as_str)
        .or_else(|| payload.get("status").and_then(Value::as_str))
        .or_else(|| payload.get("type").and_then(Value::as_str))
        .unwrap_or("unknown")
        .to_ascii_lowercase();

    if status == "order_updated"
        && let Some(inner) = payload
            .get("data")
            .and_then(|data| data.get("order"))
            .and_then(|order| order.get("status"))
            .and_then(Value::as_str)
    {
        return inner.to_ascii_lowercase();
    }

    if status.contains("shipment") || status.contains("shipped") {
        return "shipped".to_owned();
    }

    status
}

fn string_at(payload: &Value, path: &[&str]) -> Option<String> {
    let mut current = payload;

    for key in path {
        current = current.get(*key)?;
    }

    current.as_str().map(str::to_owned)
}

fn secure_eq(expected: &str, actual: &str) -> bool {
    Sha256::digest(expected.as_bytes()) == Sha256::digest(actual.as_bytes())
}
