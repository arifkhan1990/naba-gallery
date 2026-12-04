use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::actions::merch::orders;
use crate::actions::wallets;
use crate::models::{
    MerchOrder, MerchOrderStatus, MerchPaymentStatus, MerchReturn, MerchReturnKind, MerchReturnStatus, MerchRoyalty,
    RoyaltyStatus, User, WalletTransactionKind,
};

pub struct NewReturn {
    pub kind: MerchReturnKind,
    pub reason: String,
    pub evidence: Option<String>,
}

pub async fn request(user: &User, order: &MerchOrder, payload: NewReturn) -> laravel::Result<MerchReturn> {
    if order.user_id != user.id {
        return Err(laravel::abort(404));
    }

    if order.status != MerchOrderStatus::Delivered {
        return Err(invalid(
            "order",
            "A return or replacement can be requested after delivery.",
        ));
    }

    let delivered_at = order
        .delivered_at
        .ok_or_else(|| invalid("order", "The delivery date is not recorded yet."))?;

    if delivered_at < laravel::now().minus(14.days()).timestamp() {
        return Err(invalid("order", "The 14-day return window for this order has closed."));
    }

    let open = MerchReturn::query()
        .filter(MerchReturn::order_id.eq(order.id))
        .filter(MerchReturn::status.eq(MerchReturnStatus::Requested))
        .exists()
        .await?;

    if open {
        return Err(invalid("order", "A request is already open for this order."));
    }

    let reason = payload.reason.trim();

    if reason.len() < 10 {
        return Err(invalid("reason", "Describe the problem in at least 10 characters."));
    }

    create!(MerchReturn {
        order_id: order.id,
        order_item_id: None::<i64>,
        user_id: user.id,
        kind: payload.kind,
        status: MerchReturnStatus::Requested,
        reason,
        evidence: payload.evidence,
        admin_note: None::<String>,
        replacement_order_id: None::<i64>,
        requested_at: laravel::now(),
        resolved_at: None::<Timestamp>,
    })
    .await
}

pub async fn approve_refund(return_request: &mut MerchReturn, note: Option<&str>) -> laravel::Result<()> {
    if return_request.status != MerchReturnStatus::Requested {
        return Err(invalid("return", "This request has already been reviewed."));
    }

    let mut order = MerchOrder::find_or_fail(return_request.order_id).await?;

    laravel::db::transaction(async |_| {
        reverse_royalties(&order).await?;

        if order.payment_status == MerchPaymentStatus::Paid {
            wallets::credit(
                order.user_id,
                order.charge_cents,
                WalletTransactionKind::MerchOrderRefund,
                Some(("merch_return", return_request.id)),
                Some(format!("Refund for order {}", order.reference)),
            )
            .await?;
        }

        update!(order {
            status: MerchOrderStatus::Refunded,
            payment_status: MerchPaymentStatus::Refunded,
        })
        .await?;

        update!(return_request {
            status: MerchReturnStatus::Completed,
            admin_note: note.map(str::to_owned),
            resolved_at: Some(laravel::now()),
        })
        .await?;

        Ok(())
    })
    .await
}

pub async fn approve_replacement(return_request: &mut MerchReturn, note: Option<&str>) -> laravel::Result<()> {
    if return_request.status != MerchReturnStatus::Requested {
        return Err(invalid("return", "This request has already been reviewed."));
    }

    let order = MerchOrder::find_or_fail(return_request.order_id).await?;
    let replacement = orders::replacement(&order).await?;

    update!(return_request {
        status: MerchReturnStatus::Completed,
        admin_note: note.map(str::to_owned),
        replacement_order_id: Some(replacement.id),
        resolved_at: Some(laravel::now()),
    })
    .await?;

    Ok(())
}

pub async fn reject(return_request: &mut MerchReturn, note: &str) -> laravel::Result<()> {
    if return_request.status != MerchReturnStatus::Requested {
        return Err(invalid("return", "This request has already been reviewed."));
    }

    let note = note.trim();

    if note.len() < 4 {
        return Err(invalid("admin_note", "Explain why the request is rejected."));
    }

    update!(return_request {
        status: MerchReturnStatus::Rejected,
        admin_note: Some(note.to_owned()),
        resolved_at: Some(laravel::now()),
    })
    .await?;

    Ok(())
}

async fn reverse_royalties(order: &MerchOrder) -> laravel::Result<()> {
    let royalties = MerchRoyalty::query()
        .filter(MerchRoyalty::order_id.eq(order.id))
        .filter(MerchRoyalty::status.ne(RoyaltyStatus::Reversed))
        .get()
        .await?;

    for royalty in royalties {
        if royalty.status == RoyaltyStatus::Credited {
            wallets::reverse(
                royalty.owner_id,
                royalty.amount_cents,
                Some(("merch_royalty", royalty.id)),
                Some(format!("Royalty reversed for refunded order {}", order.reference)),
            )
            .await?;
        }

        let mut royalty = royalty;
        update!(royalty {
            status: RoyaltyStatus::Reversed,
        })
        .await?;
    }

    Ok(())
}

fn invalid(field: &str, message: impl Into<String>) -> laravel::Error {
    laravel::validation::InvalidInput::new().with(field, message).into()
}
