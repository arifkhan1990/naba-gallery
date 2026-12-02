use laravel::http::client;
use serde_json::{Value, json};

use crate::config::Payments;
use crate::models::{PaymentIntent, User};

use super::{Checkout, app_url, decimal_amount, same_amount};

pub async fn create(intent: &PaymentIntent, user: &User, settings: &Payments) -> laravel::Result<Checkout> {
    let base = settings.sslcommerz_base();
    let response: Value = client::post(format!("{base}/gwprocess/v4/api.php"))
        .form(json!({
            "store_id": settings.sslcommerz_store_id.as_deref().unwrap_or_default(),
            "store_passwd": settings.sslcommerz_store_password.as_deref().unwrap_or_default(),
            "total_amount": decimal_amount(intent.amount_cents),
            "currency": "BDT",
            "tran_id": intent.reference,
            "success_url": app_url("/payments/sslcommerz/success"),
            "fail_url": app_url("/payments/sslcommerz/fail"),
            "cancel_url": app_url("/payments/sslcommerz/cancel"),
            "ipn_url": app_url("/payments/sslcommerz/ipn"),
            "cus_name": user.name,
            "cus_email": user.email.clone().unwrap_or_else(|| "customer@naba.gallery".to_owned()),
            "cus_add1": "Naba Gallery",
            "cus_city": "Dhaka",
            "cus_postcode": "1000",
            "cus_country": "Bangladesh",
            "cus_phone": user.phone.clone().unwrap_or_else(|| "01700000000".to_owned()),
            "shipping_method": "NO",
            "num_of_item": 1,
            "product_name": "Naba Gallery wallet top-up",
            "product_category": "digital",
            "product_profile": "general",
        }))
        .ensure_successful()
        .await?
        .json()?;

    let url = response["GatewayPageURL"]
        .as_str()
        .ok_or_else(|| provider_error("SSLCommerz did not return a checkout URL", &response))?;

    Ok(Checkout {
        external_id: intent.reference.clone(),
        url: url.to_owned(),
        payload: json!({
            "status": response["status"],
            "sessionkey": response["sessionkey"],
            "tran_id": intent.reference,
        }),
    })
}

pub async fn validate(settings: &Payments, val_id: &str) -> laravel::Result<Value> {
    let base = settings.sslcommerz_base();

    let response: Value = client::get(format!("{base}/validator/api/validationserverAPI.php"))
        .query([
            ("val_id", val_id.to_owned()),
            ("store_id", settings.sslcommerz_store_id.clone().unwrap_or_default()),
            (
                "store_passwd",
                settings.sslcommerz_store_password.clone().unwrap_or_default(),
            ),
            ("format", "json".to_owned()),
        ])
        .ensure_successful()
        .await?
        .json()?;

    Ok(response)
}

pub fn paid(response: &Value, expected_cents: i64) -> bool {
    matches!(
        response["status"].as_str(),
        Some("VALID" | "VALIDATED" | "VALIDATION_SUCCESS")
    ) && response["currency"]
        .as_str()
        .is_some_and(|currency| currency.eq_ignore_ascii_case("BDT"))
        && response["amount"]
            .as_str()
            .is_some_and(|amount| same_amount(expected_cents, amount))
}

pub fn payload(response: &Value) -> Value {
    json!({
        "status": response["status"],
        "tran_id": response["tran_id"],
        "val_id": response["val_id"],
        "amount": response["amount"],
        "currency": response["currency"],
        "bank_tran_id": response["bank_tran_id"],
        "card_type": response["card_type"],
    })
}

fn provider_error(message: &str, response: &Value) -> laravel::Error {
    let detail = response["failedreason"]
        .as_str()
        .or_else(|| response["status"].as_str())
        .unwrap_or("unknown provider response");

    laravel::Error::msg(format!("{message}: {detail}"))
}
