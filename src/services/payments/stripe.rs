use laravel::http::client;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::config::Payments;
use crate::models::{PaymentIntent, User};

use super::{Checkout, app_url};

pub async fn create(intent: &PaymentIntent, user: &User, settings: &Payments) -> laravel::Result<Checkout> {
    let base = settings.stripe_base();
    let currency = intent.provider_currency.to_ascii_lowercase();
    let mut fields = vec![
        ("mode".to_owned(), "payment".to_owned()),
        (
            "success_url".to_owned(),
            app_url("/payments/stripe/return?session_id={CHECKOUT_SESSION_ID}"),
        ),
        ("cancel_url".to_owned(), app_url("/studio/wallet?payment=cancelled")),
        ("client_reference_id".to_owned(), intent.reference.clone()),
        ("metadata[reference]".to_owned(), intent.reference.clone()),
        ("metadata[user_id]".to_owned(), intent.user_id.to_string()),
        (
            "payment_intent_data[metadata][reference]".to_owned(),
            intent.reference.clone(),
        ),
        (
            "payment_intent_data[metadata][user_id]".to_owned(),
            intent.user_id.to_string(),
        ),
        ("line_items[0][quantity]".to_owned(), "1".to_owned()),
        ("line_items[0][price_data][currency]".to_owned(), currency.clone()),
        (
            "line_items[0][price_data][unit_amount]".to_owned(),
            intent.provider_amount_cents.to_string(),
        ),
        (
            "line_items[0][price_data][product_data][name]".to_owned(),
            "Naba Gallery wallet top-up".to_owned(),
        ),
    ];

    if let Some(email) = user.email.as_deref().filter(|email| !email.trim().is_empty()) {
        fields.push(("customer_email".to_owned(), email.to_owned()));
    }

    let response: Value = client::post(format!("{base}/v1/checkout/sessions"))
        .header(
            "authorization",
            format!("Bearer {}", settings.stripe_secret_key.as_deref().unwrap_or_default()),
        )
        .form(fields)
        .ensure_successful()
        .await?
        .json()?;

    let session_id = response["id"]
        .as_str()
        .ok_or_else(|| provider_error("Stripe did not return a session ID", &response))?;
    let url = response["url"]
        .as_str()
        .ok_or_else(|| provider_error("Stripe did not return a checkout URL", &response))?;

    Ok(Checkout {
        external_id: session_id.to_owned(),
        url: url.to_owned(),
        payload: json!({
            "session_id": session_id,
            "status": response["status"],
            "payment_status": response["payment_status"],
        }),
    })
}

pub async fn retrieve(settings: &Payments, session_id: &str) -> laravel::Result<Value> {
    let session: Value = client::get(format!("{}/v1/checkout/sessions/{session_id}", settings.stripe_base()))
        .header(
            "authorization",
            format!("Bearer {}", settings.stripe_secret_key.as_deref().unwrap_or_default()),
        )
        .ensure_successful()
        .await?
        .json()?;

    Ok(session)
}

pub fn paid(session: &Value, expected_cents: i64, expected_currency: &str) -> bool {
    session["payment_status"].as_str() == Some("paid")
        && session["amount_total"].as_i64() == Some(expected_cents)
        && session["currency"]
            .as_str()
            .is_some_and(|currency| currency.eq_ignore_ascii_case(expected_currency))
}

pub fn payload(session: &Value) -> Value {
    json!({
        "session_id": session["id"],
        "status": session["status"],
        "payment_status": session["payment_status"],
        "amount_total": session["amount_total"],
        "currency": session["currency"],
        "payment_intent": session["payment_intent"],
    })
}

pub fn paid_event(event: &Value, provider_amount_cents: i64, provider_currency: &str) -> Option<Value> {
    let event_type = event["type"].as_str()?;

    if !matches!(event_type, "checkout.session.completed" | "payment_intent.succeeded") {
        return None;
    }

    let object = &event["data"]["object"];

    if event_type == "checkout.session.completed" && object["payment_status"].as_str() != Some("paid") {
        return None;
    }

    let reference = object["client_reference_id"]
        .as_str()
        .or_else(|| object["metadata"]["reference"].as_str())?;
    let amount = object["amount_total"]
        .as_i64()
        .or_else(|| object["amount_received"].as_i64())
        .or_else(|| object["amount"].as_i64())?;
    let currency = object["currency"]
        .as_str()
        .or_else(|| object["metadata"]["currency"].as_str())
        .unwrap_or(provider_currency);

    if amount != provider_amount_cents || !currency.eq_ignore_ascii_case(provider_currency) {
        return None;
    }

    Some(json!({
        "reference": reference,
        "amount": amount,
        "currency": currency,
        "event_type": event_type,
        "session_id": object["id"],
        "payment_intent": object["payment_intent"],
    }))
}

pub fn signature_header(secret: &str, payload: &[u8], timestamp: i64) -> String {
    let signed = format!("{timestamp}.{}", String::from_utf8_lossy(payload));
    let signature = hex(&hmac_sha256(secret.as_bytes(), signed.as_bytes()));

    format!("t={timestamp},v1={signature}")
}

pub fn verify_signature(secret: &str, header: &str, payload: &[u8], now: i64) -> bool {
    let mut timestamp = None;
    let mut signatures = Vec::new();

    for part in header.split(',') {
        let Some((key, value)) = part.split_once('=') else {
            continue;
        };

        match key.trim() {
            "t" => timestamp = value.trim().parse::<i64>().ok(),
            "v1" => signatures.push(value.trim().to_owned()),
            _ => {}
        }
    }

    let Some(timestamp) = timestamp else {
        return false;
    };

    if (now - timestamp).abs() > 300 {
        return false;
    }

    let signed = format!("{timestamp}.{}", String::from_utf8_lossy(payload));
    let expected = hex(&hmac_sha256(secret.as_bytes(), signed.as_bytes()));

    signatures
        .iter()
        .any(|signature| constant_time_eq(signature.as_bytes(), expected.as_bytes()))
}

fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut block = [0_u8; 64];

    if key.len() > 64 {
        block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }

    let mut inner = Sha256::new();
    inner.update(block.map(|byte| byte ^ 0x36));
    inner.update(message);
    let inner = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(block.map(|byte| byte ^ 0x5c));
    outer.update(inner);

    let digest = outer.finalize();
    let mut result = [0_u8; 32];
    result.copy_from_slice(&digest);

    result
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }

    let mut difference = 0_u8;

    for (left, right) in left.iter().zip(right) {
        difference |= left ^ right;
    }

    difference == 0
}

fn provider_error(message: &str, response: &Value) -> laravel::Error {
    let detail = response["error"]["message"]
        .as_str()
        .or_else(|| response["message"].as_str())
        .unwrap_or("unknown provider response");

    laravel::Error::msg(format!("{message}: {detail}"))
}

#[cfg(test)]
mod tests {
    use super::{hex, hmac_sha256, verify_signature};

    #[test]
    fn a_valid_stripe_signature_is_accepted() {
        let secret = "whsec_test";
        let payload = br#"{"id":"evt_1"}"#;
        let timestamp = 1_700_000_000_i64;
        let signed = format!("{timestamp}.{}", String::from_utf8_lossy(payload));
        let signature = hex(&hmac_sha256(secret.as_bytes(), signed.as_bytes()));
        let header = format!("t={timestamp},v1={signature}");

        assert!(verify_signature(secret, &header, payload, timestamp));
    }

    #[test]
    fn a_stale_or_wrong_signature_is_rejected() {
        let secret = "whsec_test";
        let payload = br#"{"id":"evt_1"}"#;
        let timestamp = 1_700_000_000_i64;
        let header = format!("t={timestamp},v1=deadbeef");

        assert!(!verify_signature(secret, &header, payload, timestamp));
        assert!(!verify_signature("wrong", &header, payload, timestamp));
        assert!(!verify_signature(secret, &header, payload, timestamp + 3_600));
    }
}
