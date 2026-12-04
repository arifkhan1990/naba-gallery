use laravel::model::create;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{
    KycProfile, KycStatus, PayoutMethod, PayoutRequest, PayoutStatus, User, Wallet, WalletTransaction,
    WalletTransactionKind,
};

#[derive(Clone, Debug, Serialize)]
pub struct Summary {
    pub balance_cents: i64,
    pub held_cents: i64,
    pub available_cents: i64,
    pub currency: String,
}

pub fn summary(wallet: &Wallet) -> Summary {
    Summary {
        balance_cents: wallet.balance_cents,
        held_cents: wallet.held_cents,
        available_cents: wallet.available_cents(),
        currency: wallet.currency.clone(),
    }
}

pub async fn ensure(user_id: i64) -> laravel::Result<Wallet> {
    if let Some(wallet) = Wallet::query().filter(Wallet::user_id.eq(user_id)).first().await? {
        return Ok(wallet);
    }

    let currency = laravel::config()
        .section::<crate::config::Money>()
        .base_currency()
        .to_owned();

    create!(Wallet { user_id, currency }).await
}

pub async fn credit(
    user_id: i64,
    amount_cents: i64,
    kind: WalletTransactionKind,
    reference: Option<(&str, i64)>,
    memo: impl Into<Option<String>>,
) -> laravel::Result<Wallet> {
    if amount_cents <= 0 {
        return Err(laravel::Error::msg("a wallet credit must be positive"));
    }

    laravel::db::transaction(async |_| {
        let mut wallet = lock(user_id).await?;

        laravel::model::update!(wallet {
            balance_cents += amount_cents
        })
        .await?;

        record(&wallet, kind, amount_cents, 0, reference, memo.into()).await?;

        Ok(wallet)
    })
    .await
}

pub async fn hold(
    user_id: i64,
    amount_cents: i64,
    reference: Option<(&str, i64)>,
    memo: Option<String>,
) -> laravel::Result<()> {
    if amount_cents <= 0 {
        return Err(laravel::Error::msg("a hold must be positive"));
    }

    laravel::db::transaction(async |_| {
        let mut wallet = lock(user_id).await?;

        if wallet.available_cents() < amount_cents {
            return Err(invalid(
                "amount",
                "Your wallet does not have enough available balance for this bid.",
            ));
        }

        laravel::model::update!(wallet {
            held_cents += amount_cents
        })
        .await?;

        record(
            &wallet,
            WalletTransactionKind::BidHold,
            0,
            amount_cents,
            reference,
            memo,
        )
        .await?;

        Ok(())
    })
    .await
}

pub async fn release(
    user_id: i64,
    amount_cents: i64,
    reference: Option<(&str, i64)>,
    memo: Option<String>,
) -> laravel::Result<()> {
    if amount_cents <= 0 {
        return Ok(());
    }

    laravel::db::transaction(async |_| {
        let mut wallet = lock(user_id).await?;

        let release = amount_cents.min(wallet.held_cents);
        laravel::model::update!(wallet {
            held_cents -= release
        })
        .await?;

        record(&wallet, WalletTransactionKind::BidRelease, 0, -release, reference, memo).await?;

        Ok(())
    })
    .await
}

pub async fn capture(
    user_id: i64,
    amount_cents: i64,
    reference: Option<(&str, i64)>,
    memo: Option<String>,
) -> laravel::Result<()> {
    if amount_cents <= 0 {
        return Err(laravel::Error::msg("a capture must be positive"));
    }

    laravel::db::transaction(async |_| {
        let mut wallet = lock(user_id).await?;

        if wallet.balance_cents < amount_cents || wallet.held_cents < amount_cents {
            return Err(laravel::Error::msg("the winning bid's funds are not held"));
        }

        laravel::model::update!(wallet {
            balance_cents -= amount_cents,
            held_cents -= amount_cents
        })
        .await?;

        record(
            &wallet,
            WalletTransactionKind::SaleCapture,
            -amount_cents,
            -amount_cents,
            reference,
            memo,
        )
        .await?;

        Ok(())
    })
    .await
}

pub async fn charge(
    user_id: i64,
    amount_cents: i64,
    reference: Option<(&str, i64)>,
    memo: Option<String>,
) -> laravel::Result<Wallet> {
    if amount_cents <= 0 {
        return Err(laravel::Error::msg("a charge must be positive"));
    }

    laravel::db::transaction(async |_| {
        let mut wallet = lock(user_id).await?;

        if wallet.available_cents() < amount_cents {
            return Err(invalid(
                "wallet",
                "Your wallet balance is lower than this order total. Top up before checking out.",
            ));
        }

        laravel::model::update!(wallet {
            balance_cents -= amount_cents
        })
        .await?;

        record(
            &wallet,
            WalletTransactionKind::MerchOrderPayment,
            -amount_cents,
            0,
            reference,
            memo,
        )
        .await?;

        Ok(wallet)
    })
    .await
}

pub async fn reverse(
    user_id: i64,
    amount_cents: i64,
    reference: Option<(&str, i64)>,
    memo: Option<String>,
) -> laravel::Result<Wallet> {
    if amount_cents <= 0 {
        return Err(laravel::Error::msg("a reversal must be positive"));
    }

    laravel::db::transaction(async |_| {
        let mut wallet = lock(user_id).await?;

        laravel::model::update!(wallet {
            balance_cents -= amount_cents
        })
        .await?;

        record(
            &wallet,
            WalletTransactionKind::MerchRoyaltyReversal,
            -amount_cents,
            0,
            reference,
            memo,
        )
        .await?;

        Ok(wallet)
    })
    .await
}

pub async fn request_withdrawal(
    user: &User,
    amount_cents: i64,
    method: PayoutMethod,
    destination: &str,
) -> laravel::Result<PayoutRequest> {
    let config = laravel::config();
    let money = config.section::<crate::config::Money>();

    if money.kyc_required() {
        let verified = KycProfile::query()
            .filter(KycProfile::user_id.eq(user.id))
            .filter(KycProfile::status.eq(KycStatus::Verified))
            .exists()
            .await?;

        if !verified {
            return Err(invalid("kyc", "Verify your identity before requesting a withdrawal."));
        }
    }

    if amount_cents < money.min_withdrawal_cents {
        return Err(invalid(
            "amount",
            format!(
                "The smallest withdrawal is {}.",
                crate::services::money::format_money(money.min_withdrawal_cents, money.base_currency())
            ),
        ));
    }

    let destination = destination.trim().to_owned();

    if destination.len() < 4 {
        return Err(invalid(
            "destination",
            "Enter the account number or bank details that should receive the payout.",
        ));
    }

    laravel::db::transaction(async |_| {
        let mut wallet = lock(user.id).await?;

        if wallet.available_cents() < amount_cents {
            return Err(invalid(
                "amount",
                "Your available balance is lower than this withdrawal.",
            ));
        }

        laravel::model::update!(wallet {
            balance_cents -= amount_cents
        })
        .await?;

        let payout = create!(PayoutRequest {
            user_id: user.id,
            amount_cents,
            method,
            destination: &destination,
            status: PayoutStatus::Pending,
            admin_note: None::<String>,
            requested_at: laravel::now(),
            processed_at: None::<Timestamp>,
        })
        .await?;

        record(
            &wallet,
            WalletTransactionKind::WithdrawalRequested,
            -amount_cents,
            0,
            Some(("payout_request", payout.id)),
            Some(format!("Withdrawal requested to {destination}")),
        )
        .await?;

        Ok(payout)
    })
    .await
}

pub async fn refund_withdrawal(payout: &PayoutRequest, note: &str) -> laravel::Result<()> {
    credit(
        payout.user_id,
        payout.amount_cents,
        WalletTransactionKind::WithdrawalRefunded,
        Some(("payout_request", payout.id)),
        Some(note.to_owned()),
    )
    .await?;

    Ok(())
}

pub async fn mark_withdrawal_paid(payout: &PayoutRequest) -> laravel::Result<()> {
    let wallet = ensure(payout.user_id).await?;

    record(
        &wallet,
        WalletTransactionKind::WithdrawalPaid,
        0,
        0,
        Some(("payout_request", payout.id)),
        Some("Withdrawal paid out".to_owned()),
    )
    .await?;

    Ok(())
}

async fn lock(user_id: i64) -> laravel::Result<Wallet> {
    if let Some(wallet) = Wallet::query()
        .filter(Wallet::user_id.eq(user_id))
        .lock_for_update()
        .first()
        .await?
    {
        return Ok(wallet);
    }

    ensure(user_id).await?;

    Wallet::query()
        .filter(Wallet::user_id.eq(user_id))
        .lock_for_update()
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("the wallet could not be created"))
}

async fn record(
    wallet: &Wallet,
    kind: WalletTransactionKind,
    amount_cents: i64,
    held_delta_cents: i64,
    reference: Option<(&str, i64)>,
    memo: Option<String>,
) -> laravel::Result<()> {
    create!(WalletTransaction {
        wallet_id: wallet.id,
        user_id: wallet.user_id,
        kind,
        amount_cents,
        held_delta_cents,
        balance_after: wallet.balance_cents,
        held_after: wallet.held_cents,
        reference_type: reference.map(|(kind, _)| kind.to_owned()),
        reference_id: reference.map(|(_, id)| id),
        memo,
    })
    .await?;

    Ok(())
}

fn invalid(field: &str, message: impl Into<String>) -> laravel::Error {
    laravel::validation::InvalidInput::new().with(field, message).into()
}
