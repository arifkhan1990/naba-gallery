use std::time::Duration;

use laravel::http::client;
use serde_json::{Value, json};

use crate::config::Merch;
use crate::models::{
    FulfillmentProvider, MerchFulfillment, MerchMarketConfig, MerchOrder, MerchOrderItem, MerchVariant, User,
};

pub struct Submission {
    pub external_id: String,
    pub payload: Value,
}

pub async fn submit(fulfillment: &MerchFulfillment) -> laravel::Result<Submission> {
    if fulfillment.provider.is_local() {
        return Err(laravel::Error::msg("local partners do not use a remote API"));
    }

    let order = MerchOrder::find_or_fail(fulfillment.order_id).await?;
    let items = MerchOrderItem::query()
        .filter(MerchOrderItem::order_id.eq(order.id))
        .get()
        .await?;
    let user = User::find_or_fail(order.user_id).await?;
    let config = laravel::config();
    let merch = config.section::<Merch>();
    let token = fulfillment
        .download_token
        .as_deref()
        .ok_or_else(|| laravel::Error::msg("the fulfillment has no print-file token"))?;
    let print_url = format!("{}/partner/print-files/{token}", config.app.url.trim_end_matches('/'));
    let (base, key) = match fulfillment.provider {
        FulfillmentProvider::Gelato => (merch.gelato_base(), merch.gelato_api_key.clone()),
        FulfillmentProvider::Printful => (merch.printful_base(), merch.printful_api_key.clone()),
        FulfillmentProvider::LocalVendor => return Err(laravel::Error::msg("local partner")),
    };
    let key = key
        .filter(|key| !key.trim().is_empty())
        .ok_or_else(|| laravel::Error::msg("the print partner API key is not configured"))?;
    let provider_items = provider_items(&items, &print_url, fulfillment.provider, order.region).await?;
    let payload = match fulfillment.provider {
        FulfillmentProvider::Gelato => json!({
            "orderType": "order",
            "orderReferenceId": order.reference,
            "customerReferenceId": order.user_id.to_string(),
            "currency": order.currency,
            "items": provider_items,
            "shippingAddress": {
                "firstName": first_name(&order.contact_name),
                "lastName": last_name(&order.contact_name),
                "addressLine1": order.address_line,
                "city": order.city,
                "postcode": order.postal_code.clone().unwrap_or_default(),
                "country": order.country_code,
                "email": user.email.clone().unwrap_or_default(),
                "phone": order.contact_phone,
            },
        }),
        FulfillmentProvider::Printful => json!({
            "external_id": order.reference,
            "recipient": {
                "name": order.contact_name,
                "address1": order.address_line,
                "city": order.city,
                "zip": order.postal_code.clone().unwrap_or_default(),
                "country_code": order.country_code,
                "phone": order.contact_phone,
                "email": user.email.clone().unwrap_or_default(),
            },
            "items": provider_items,
        }),
        FulfillmentProvider::LocalVendor => unreachable!(),
    };
    let response = match fulfillment.provider {
        FulfillmentProvider::Gelato => {
            client::post(format!("{base}/orders"))
                .header("x-api-key", key)
                .json(payload)
                .timeout(Duration::from_secs(60))
                .ensure_successful()
                .await?
        }
        FulfillmentProvider::Printful => {
            client::post(format!("{base}/orders"))
                .header("authorization", format!("Bearer {key}"))
                .json(payload)
                .timeout(Duration::from_secs(60))
                .ensure_successful()
                .await?
        }
        FulfillmentProvider::LocalVendor => unreachable!(),
    };
    let body: Value = response.json()?;
    let external_id = match fulfillment.provider {
        FulfillmentProvider::Gelato => body
            .get("id")
            .or_else(|| body.get("orderId"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        FulfillmentProvider::Printful => body
            .get("result")
            .and_then(|result| result.get("id"))
            .and_then(Value::as_i64)
            .map(|id| id.to_string()),
        FulfillmentProvider::LocalVendor => None,
    }
    .ok_or_else(|| laravel::Error::msg("the print partner response did not include an order id"))?;

    Ok(Submission {
        external_id,
        payload: body,
    })
}

async fn provider_items(
    items: &[MerchOrderItem],
    print_url: &str,
    provider: FulfillmentProvider,
    region: crate::models::MerchRegion,
) -> laravel::Result<Vec<Value>> {
    let mut result = Vec::with_capacity(items.len());

    for item in items {
        let variant_id = item
            .variant_id
            .ok_or_else(|| laravel::Error::msg("the order item has no variant"))?;
        let variant = MerchVariant::find_or_fail(variant_id).await?;
        let market = MerchMarketConfig::query()
            .filter(MerchMarketConfig::product_id.eq(variant.product_id))
            .filter(MerchMarketConfig::region.eq(region))
            .first()
            .await?;
        let sku = variant
            .provider_sku
            .clone()
            .or_else(|| market.and_then(|market| market.provider_sku))
            .ok_or_else(|| laravel::Error::msg(format!("variant {} has no print-partner SKU", variant.sku)))?;

        result.push(match provider {
            FulfillmentProvider::Gelato => json!({
                "itemReferenceId": format!("{}-{}", item.order_id, item.id),
                "productUid": sku,
                "files": [{ "type": "default", "url": print_url }],
                "quantity": item.quantity,
            }),
            FulfillmentProvider::Printful => {
                let variant_id: i64 = sku.parse().map_err(|_| {
                    laravel::Error::msg(format!("Printful variant SKU `{sku}` must be a numeric catalog id"))
                })?;

                json!({
                    "variant_id": variant_id,
                    "quantity": item.quantity,
                    "name": &item.snapshot.product_name,
                    "files": [{ "url": print_url }],
                })
            }
            FulfillmentProvider::LocalVendor => unreachable!(),
        });
    }

    Ok(result)
}

fn first_name(name: &str) -> String {
    name.split_whitespace().next().unwrap_or(name).to_owned()
}

fn last_name(name: &str) -> String {
    let mut parts = name.split_whitespace();
    parts.next();

    let rest = parts.collect::<Vec<_>>().join(" ");

    if rest.is_empty() { "Customer".to_owned() } else { rest }
}
