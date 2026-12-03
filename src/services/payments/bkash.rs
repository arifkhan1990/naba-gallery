use laravel::http::client;
use serde_json::{Value, json};

use crate::config::Payments;
use crate::models::{PaymentIntent, User};

use super::{Checkout, app_url, decimal_amount, same_amount};

pub async fn create(intent: &PaymentIntent, user: &User, settings: &Payments) -> laravel::Result<Checkout> {
    let base = settings.bkash_base();
    let token = grant_token(&base, settings).await?;
    let app_key = settings.bkash_app_key.as_deref().unwrap_or_default();
    let response: Value = client::post(format!("{base}/tokenized/checkout/create"))
        .header("authorization", token)
        .header("x-app-key", app_key)
        .header("content-type", "application/json")
        .json(json!({
            "mode": "0011",
            "payerReference": format!("user-{}", user.id),
            "callbackURL": app_url("/payments/bkash/callback"),
            "amount": decimal_amount(intent.amount_cents),
            "currency": "BDT",
            "intent": "sale",
            "merchantInvoiceNumber": intent.reference,
        }))
        .ensure_successful()
        .await?
        .json()?;

    let payment_id = response["paymentID"]
        .as_str()
        .ok_or_else(|| provider_error("bKash did not return a payment ID", &response))?;
    let url = response["bkashURL"]
        .as_str()
        .ok_or_else(|| provider_error("bKash did not return a checkout URL", &response))?;

    Ok(Checkout {
        external_id: payment_id.to_owned(),
        url: url.to_owned(),
        payload: json!({
            "statusCode": response["statusCode"],
            "statusMessage": response["statusMessage"],
            "paymentID": payment_id,
        }),
    })
}

pub async fn execute(settings: &Payments, payment_id: &str) -> laravel::Result<Value> {
    let base = settings.bkash_base();
    let token = grant_token(&base, settings).await?;
    let app_key = settings.bkash_app_key.as_deref().unwrap_or_default();

    let response: Value = client::post(format!("{base}/tokenized/checkout/execute"))
        .header("authorization", token)
        .header("x-app-key", app_key)
        .header("content-type", "application/json")
        .json(json!({ "paymentID": payment_id }))
        .ensure_successful()
        .await?
        .json()?;

    Ok(response)
}

pub fn paid(response: &Value, expected_cents: i64) -> bool {
    response["transactionStatus"].as_str() == Some("Completed")
        && response["statusCode"].as_str() == Some("0000")
        && response["currency"]
            .as_str()
            .is_some_and(|currency| currency.eq_ignore_ascii_case("BDT"))
        && response["amount"]
            .as_str()
            .is_some_and(|amount| same_amount(expected_cents, amount))
}

pub fn payload(response: &Value) -> Value {
    json!({
        "transactionStatus": response["transactionStatus"],
        "statusCode": response["statusCode"],
        "statusMessage": response["statusMessage"],
        "trxID": response["trxID"],
        "paymentID": response["paymentID"],
        "amount": response["amount"],
        "currency": response["currency"],
    })
}

async fn grant_token(base: &str, settings: &Payments) -> laravel::Result<String> {
    let response: Value = client::post(format!("{base}/tokenized/checkout/token/grant"))
        .header("username", settings.bkash_username.as_deref().unwrap_or_default())
        .header("password", settings.bkash_password.as_deref().unwrap_or_default())
        .header("content-type", "application/json")
        .json(json!({
            "app_key": settings.bkash_app_key.as_deref().unwrap_or_default(),
            "app_secret": settings.bkash_app_secret.as_deref().unwrap_or_default(),
        }))
        .ensure_successful()
        .await?
        .json()?;

    response["id_token"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| provider_error("bKash did not return an access token", &response))
}

fn provider_error(message: &str, response: &Value) -> laravel::Error {
    let detail = response["statusMessage"]
        .as_str()
        .or_else(|| response["errorMessage"].as_str())
        .unwrap_or("unknown provider response");

    laravel::Error::msg(format!("{message}: {detail}"))
}
