use laravel::testing::prelude::*;

use app::actions::wallets;
use app::models::{PayoutMethod, PayoutStatus, User, Wallet, WalletTransactionKind};

#[laravel::test]
async fn an_admin_can_mark_a_withdrawal_paid(app: Application) -> laravel::Result<()> {
    let seller = User::factory().create().await?;
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;

    wallets::credit(
        seller.id,
        500_000,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;

    let payout = wallets::request_withdrawal(&seller, 50_000, PayoutMethod::Bkash, "+8801712345678").await?;

    app.get("/admin/payouts")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Payouts/Index");

    app.patch(format!("/admin/payouts/{}", payout.id))
        .acting_as(&admin)
        .form([("status", "paid"), ("admin_note", "Sent via bKash")])
        .await
        .assert_redirect();

    let payout = app::models::PayoutRequest::find_or_fail(payout.id).await?;
    assert_eq!(payout.status, PayoutStatus::Paid);
    assert!(payout.processed_at.is_some());

    let wallet = Wallet::first_where(Wallet::user_id.eq(seller.id))
        .await?
        .expect("the seller has a wallet");
    assert_eq!(wallet.balance_cents, 450_000);

    Ok(())
}

#[laravel::test]
async fn rejecting_a_withdrawal_refunds_the_available_balance(app: Application) -> laravel::Result<()> {
    let seller = User::factory().create().await?;
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;

    wallets::credit(
        seller.id,
        500_000,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;

    let payout = wallets::request_withdrawal(&seller, 50_000, PayoutMethod::Nagad, "+8801712345678").await?;

    app.patch(format!("/admin/payouts/{}", payout.id))
        .acting_as(&admin)
        .form([("status", "rejected"), ("admin_note", "Wrong number")])
        .await
        .assert_redirect();

    let payout = app::models::PayoutRequest::find_or_fail(payout.id).await?;
    assert_eq!(payout.status, PayoutStatus::Rejected);

    let wallet = Wallet::first_where(Wallet::user_id.eq(seller.id))
        .await?
        .expect("the seller has a wallet");
    assert_eq!(wallet.balance_cents, 500_000);

    Ok(())
}
