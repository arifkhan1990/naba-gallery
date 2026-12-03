use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::json;

use app::actions::wallets;
use app::config::Payments;
use app::models::{PaymentIntent, PaymentProvider, PaymentStatus, User, Wallet};
use app::services::payments::{self, bkash, sslcommerz, stripe};

async fn sandbox_intent(app: &Application, user: &User, amount: &str) -> laravel::Result<PaymentIntent> {
    wallets::ensure(user.id).await?;

    app.post("/studio/wallet/top-ups")
        .acting_as(user)
        .form([("provider", "bkash"), ("amount", amount)])
        .await
        .assert_redirect();

    PaymentIntent::query()
        .filter(PaymentIntent::user_id.eq(user.id))
        .order_by(PaymentIntent::created_at.desc())
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("the payment intent was not created"))
}

#[laravel::test]
async fn a_sandbox_top_up_credits_the_wallet_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let intent = sandbox_intent(&app, &user, "500").await?;

    assert_eq!(intent.status, PaymentStatus::Processing);
    assert_eq!(intent.amount_cents, 50_000);
    assert!(intent.checkout_url.is_some());

    app.get(format!("/payments/sandbox/{}", intent.reference))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Payments/Sandbox");

    app.post(format!("/payments/sandbox/{}/approve", intent.reference))
        .acting_as(&user)
        .await
        .assert_redirect_to("/studio/wallet");

    let wallet = Wallet::first_where(Wallet::user_id.eq(user.id))
        .await?
        .expect("the user has a wallet");
    assert_eq!(wallet.balance_cents, 50_000);

    let intent = PaymentIntent::find_or_fail(intent.id).await?;
    assert_eq!(intent.status, PaymentStatus::Succeeded);
    assert!(intent.paid_at.is_some());

    app.post(format!("/payments/sandbox/{}/approve", intent.reference))
        .acting_as(&user)
        .await
        .assert_redirect();

    let wallet = Wallet::first_where(Wallet::user_id.eq(user.id))
        .await?
        .expect("the user has a wallet");
    assert_eq!(wallet.balance_cents, 50_000);

    Ok(())
}

#[laravel::test]
async fn a_failed_or_cancelled_sandbox_payment_does_not_credit(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let failed = sandbox_intent(&app, &user, "300").await?;

    app.post(format!("/payments/sandbox/{}/fail", failed.reference))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert_eq!(
        PaymentIntent::find_or_fail(failed.id).await?.status,
        PaymentStatus::Failed
    );

    let cancelled = sandbox_intent(&app, &user, "700").await?;

    app.post(format!("/payments/sandbox/{}/cancel", cancelled.reference))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert_eq!(
        PaymentIntent::find_or_fail(cancelled.id).await?.status,
        PaymentStatus::Cancelled
    );

    let wallet = Wallet::first_where(Wallet::user_id.eq(user.id))
        .await?
        .expect("the user has a wallet");
    assert_eq!(wallet.balance_cents, 0);

    Ok(())
}

#[laravel::test]
async fn another_user_cannot_open_or_approve_a_sandbox_payment(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let intent = sandbox_intent(&app, &owner, "500").await?;

    app.get(format!("/payments/sandbox/{}", intent.reference))
        .await
        .assert_redirect_to("/login");

    app.get(format!("/payments/sandbox/{}", intent.reference))
        .acting_as(&other)
        .await
        .assert_not_found();

    app.post(format!("/payments/sandbox/{}/approve", intent.reference))
        .acting_as(&other)
        .await
        .assert_not_found();

    let wallet = Wallet::first_where(Wallet::user_id.eq(owner.id))
        .await?
        .expect("the user has a wallet");
    assert_eq!(wallet.balance_cents, 0);

    Ok(())
}

#[laravel::test]
async fn top_up_amounts_and_providers_are_validated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/studio/wallet/top-ups")
        .acting_as(&user)
        .form([("provider", "bkash"), ("amount", "50")])
        .await
        .assert_invalid(&["amount"]);

    app.post("/studio/wallet/top-ups")
        .acting_as(&user)
        .form([("provider", "paypal"), ("amount", "500")])
        .await
        .assert_invalid(&["provider"]);

    app.assert_database_count("payment_intents", 0).await;

    Ok(())
}

#[laravel::test]
async fn the_bkash_sandbox_checkout_uses_the_tokenized_api(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with(
            "tokenized.sandbox.bka.sh/*tokenized/checkout/token/grant*",
            json!({ "id_token": "token-123" }),
        )
        .with(
            "tokenized.sandbox.bka.sh/*tokenized/checkout/create*",
            json!({
                "paymentID": "TR0011",
                "bkashURL": "https://sandbox.bka.sh/checkout/TR0011",
                "statusCode": "0000",
                "statusMessage": "Successful"
            }),
        );
    let intent = PaymentIntent::factory()
        .state(|intent, _| {
            intent
                .provider(PaymentProvider::Bkash)
                .amount_cents(50_000)
                .provider_amount_cents(50_000)
                .provider_currency("BDT")
        })
        .create()
        .await?;
    let user = User::find_or_fail(intent.user_id).await?;
    let settings = Payments {
        bkash_app_key: Some("key".to_owned()),
        bkash_app_secret: Some("secret".to_owned()),
        bkash_username: Some("user".to_owned()),
        bkash_password: Some("pass".to_owned()),
        ..Default::default()
    };

    let checkout = bkash::create(&intent, &user, &settings).await?;

    assert_eq!(checkout.external_id, "TR0011");
    assert_eq!(checkout.url, "https://sandbox.bka.sh/checkout/TR0011");

    Ok(())
}

#[laravel::test]
async fn the_sslcommerz_sandbox_checkout_returns_a_gateway_url(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "sandbox.sslcommerz.com/gwprocess/v4/api.php",
        json!({
            "status": "SUCCESS",
            "sessionkey": "session-123",
            "GatewayPageURL": "https://sandbox.sslcommerz.com/gwprocess/gateway"
        }),
    );
    let intent = PaymentIntent::factory()
        .state(|intent, _| {
            intent
                .provider(PaymentProvider::Sslcommerz)
                .amount_cents(50_000)
                .provider_amount_cents(50_000)
                .provider_currency("BDT")
        })
        .create()
        .await?;
    let user = User::find_or_fail(intent.user_id).await?;
    let settings = Payments {
        sslcommerz_store_id: Some("store".to_owned()),
        sslcommerz_store_password: Some("password".to_owned()),
        ..Default::default()
    };

    let checkout = sslcommerz::create(&intent, &user, &settings).await?;

    assert_eq!(checkout.url, "https://sandbox.sslcommerz.com/gwprocess/gateway");
    assert_eq!(checkout.external_id, intent.reference);

    Ok(())
}

#[laravel::test]
async fn the_stripe_test_checkout_is_created_in_minor_units(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "api.stripe.com/v1/checkout/sessions",
        json!({
            "id": "cs_test_123",
            "url": "https://checkout.stripe.com/c/pay/cs_test_123",
            "status": "open",
            "payment_status": "unpaid"
        }),
    );
    let intent = PaymentIntent::factory()
        .state(|intent, _| {
            intent
                .provider(PaymentProvider::Stripe)
                .amount_cents(120_000)
                .provider_amount_cents(1_000)
                .provider_currency("USD")
        })
        .create()
        .await?;
    let user = User::find_or_fail(intent.user_id).await?;
    let settings = Payments {
        stripe_secret_key: Some("sk_test_123".to_owned()),
        stripe_currency: "USD".to_owned(),
        ..Default::default()
    };

    let checkout = stripe::create(&intent, &user, &settings).await?;

    assert_eq!(checkout.external_id, "cs_test_123");
    assert_eq!(checkout.url, "https://checkout.stripe.com/c/pay/cs_test_123");

    Ok(())
}

#[laravel::test]
async fn provider_amounts_and_currencies_are_verified(_app: Application) -> laravel::Result<()> {
    let bkash_response = json!({
        "transactionStatus": "Completed",
        "statusCode": "0000",
        "amount": "500.00",
        "currency": "BDT"
    });
    assert!(bkash::paid(&bkash_response, 50_000));
    assert!(!bkash::paid(&bkash_response, 40_000));
    assert!(!bkash::paid(
        &json!({
            "transactionStatus": "Completed",
            "statusCode": "0000",
            "amount": "500.00",
            "currency": "USD"
        }),
        50_000
    ));

    let ssl_response = json!({
        "status": "VALID",
        "amount": "500.00",
        "currency": "BDT"
    });
    assert!(sslcommerz::paid(&ssl_response, 50_000));
    assert!(!sslcommerz::paid(&ssl_response, 40_000));

    let stripe_event = json!({
        "type": "checkout.session.completed",
        "data": {
            "object": {
                "client_reference_id": "pi_test",
                "payment_status": "paid",
                "amount_total": 1_000,
                "currency": "usd",
                "id": "cs_test_123"
            }
        }
    });
    assert!(stripe::paid_event(&stripe_event, 1_000, "USD").is_some());
    assert!(stripe::paid_event(&stripe_event, 900, "USD").is_none());

    Ok(())
}

#[laravel::test]
async fn a_late_failure_does_not_overwrite_a_succeeded_payment(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let intent = sandbox_intent(&app, &user, "500").await?;

    app.post(format!("/payments/sandbox/{}/approve", intent.reference))
        .acting_as(&user)
        .await
        .assert_redirect_to("/studio/wallet");

    let mut stale = PaymentIntent::find_or_fail(intent.id).await?;
    payments::mark_failed(&mut stale, json!({ "status": "failed" })).await?;
    payments::mark_cancelled(&mut stale, json!({ "status": "cancelled" })).await?;

    let intent = PaymentIntent::find_or_fail(intent.id).await?;
    assert_eq!(intent.status, PaymentStatus::Succeeded);

    let wallet = Wallet::first_where(Wallet::user_id.eq(user.id))
        .await?
        .expect("the user has a wallet");
    assert_eq!(wallet.balance_cents, 50_000);

    Ok(())
}

#[laravel::test]
async fn a_signed_stripe_webhook_credits_the_wallet_once(app: Application) -> laravel::Result<()> {
    let intent = PaymentIntent::factory()
        .state(|intent, _| {
            intent
                .provider(PaymentProvider::Stripe)
                .amount_cents(120_000)
                .provider_amount_cents(1_000)
                .provider_currency("USD")
        })
        .create()
        .await?;
    let event = json!({
        "type": "checkout.session.completed",
        "data": {
            "object": {
                "client_reference_id": intent.reference,
                "payment_status": "paid",
                "amount_total": 1_000,
                "currency": "usd",
                "id": "cs_test_123"
            }
        }
    });
    let payload = serde_json::to_vec(&event)?;
    let signature = stripe::signature_header("whsec_test", &payload, laravel::now().timestamp().as_second());

    app.post("/payments/stripe/webhook")
        .header("content-type", "application/json")
        .header("stripe-signature", signature)
        .body(payload)
        .await
        .assert_ok();

    let wallet = Wallet::first_where(Wallet::user_id.eq(intent.user_id))
        .await?
        .expect("the webhook creates the wallet");
    assert_eq!(wallet.balance_cents, 120_000);
    assert_eq!(
        PaymentIntent::find_or_fail(intent.id).await?.status,
        PaymentStatus::Succeeded
    );

    let payload = serde_json::to_vec(&event)?;
    let signature = stripe::signature_header("whsec_test", &payload, laravel::now().timestamp().as_second());

    app.post("/payments/stripe/webhook")
        .header("content-type", "application/json")
        .header("stripe-signature", signature)
        .body(payload)
        .await
        .assert_ok();

    let wallet = Wallet::first_where(Wallet::user_id.eq(intent.user_id))
        .await?
        .expect("the webhook creates the wallet");
    assert_eq!(wallet.balance_cents, 120_000);

    Ok(())
}
