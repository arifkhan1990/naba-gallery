use laravel::model::{create, update};
use serde_json::json;

use crate::models::{
    OwnershipTransfer, OwnershipTransferKind, Photo, PhotoEvent, PhotoEventKind, PhotoOwnership, User,
};

pub async fn grant_upload(photo: &Photo, owner: &User) -> laravel::Result<()> {
    let currency = laravel::config()
        .section::<crate::config::Money>()
        .base_currency()
        .to_owned();

    laravel::db::transaction(async |_| {
        create!(PhotoOwnership {
            photo_id: photo.id,
            owner_id: owner.id,
            currency: &currency,
            acquired_at: laravel::now(),
        })
        .await?;

        create!(OwnershipTransfer {
            photo_id: photo.id,
            from_user_id: None::<i64>,
            to_user_id: owner.id,
            kind: OwnershipTransferKind::Upload,
            currency: &currency,
            amount_cents: 0_i64,
            fee_cents: 0_i64,
            seller_net_cents: 0_i64,
            auction_id: None::<i64>,
        })
        .await?;

        record(
            photo,
            Some(owner),
            PhotoEventKind::Uploaded,
            "Uploaded to the archive",
            None,
        )
        .await?;

        Ok(())
    })
    .await
}

pub struct Transfer<'a> {
    pub photo: &'a Photo,
    pub from: Option<&'a User>,
    pub to: &'a User,
    pub kind: OwnershipTransferKind,
    pub amount_cents: i64,
    pub fee_cents: i64,
    pub seller_net_cents: i64,
    pub auction_id: Option<i64>,
    pub summary: &'a str,
}

pub async fn transfer(payload: Transfer<'_>) -> laravel::Result<()> {
    let Transfer {
        photo,
        from,
        to,
        kind,
        amount_cents,
        fee_cents,
        seller_net_cents,
        auction_id,
        summary,
    } = payload;

    let currency = laravel::config()
        .section::<crate::config::Money>()
        .base_currency()
        .to_owned();

    laravel::db::transaction(async |_| {
        let ownership = PhotoOwnership::query()
            .filter(PhotoOwnership::photo_id.eq(photo.id))
            .lock_for_update()
            .first()
            .await?;

        match ownership {
            Some(mut ownership) => {
                update!(ownership {
                    owner_id: to.id,
                    acquired_at: laravel::now()
                })
                .await?;
            }
            None => {
                create!(PhotoOwnership {
                    photo_id: photo.id,
                    owner_id: to.id,
                    currency: &currency,
                    acquired_at: laravel::now(),
                })
                .await?;
            }
        }

        create!(OwnershipTransfer {
            photo_id: photo.id,
            from_user_id: from.map(|user| user.id),
            to_user_id: to.id,
            kind,
            currency: &currency,
            amount_cents,
            fee_cents,
            seller_net_cents,
            auction_id,
        })
        .await?;

        record(
            photo,
            Some(to),
            PhotoEventKind::OwnershipTransferred,
            summary,
            Some(json!({
                "from_user_id": from.map(|user| user.id),
                "to_user_id": to.id,
                "amount_cents": amount_cents,
                "fee_cents": fee_cents,
                "seller_net_cents": seller_net_cents,
                "auction_id": auction_id,
            })),
        )
        .await?;

        Ok(())
    })
    .await
}

pub async fn record(
    photo: &Photo,
    actor: Option<&User>,
    kind: PhotoEventKind,
    summary: impl Into<String>,
    data: Option<serde_json::Value>,
) -> laravel::Result<()> {
    create!(PhotoEvent {
        photo_id: photo.id,
        actor_id: actor.map(|user| user.id),
        actor_name: actor.map(|user| user.name.clone()),
        kind,
        summary: summary.into(),
        data,
    })
    .await?;

    Ok(())
}

pub async fn owner_id(photo_id: i64) -> laravel::Result<Option<i64>> {
    PhotoOwnership::query()
        .filter(PhotoOwnership::photo_id.eq(photo_id))
        .value(PhotoOwnership::owner_id)
        .await
}
