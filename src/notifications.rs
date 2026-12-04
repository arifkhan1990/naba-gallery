use laravel::mail::{Address, Message};
use laravel::notification;
use laravel::notification::{ReceivesMail, ReceivesSms};
use laravel::sms::PhoneNumber;

use crate::models::User;
use crate::services::money::format_money;

pub struct AuctionOutbid {
    pub auction_id: i64,
    pub title: String,
    pub amount_cents: i64,
    pub currency: String,
}

pub struct AuctionWon {
    pub auction_id: i64,
    pub title: String,
    pub amount_cents: i64,
    pub currency: String,
}

pub struct AuctionSold {
    pub auction_id: i64,
    pub title: String,
    pub amount_cents: i64,
    pub net_cents: i64,
    pub fee_percent: i32,
    pub currency: String,
}

#[notification]
impl AuctionOutbid {
    fn mail(&self, user: &User) -> Message {
        Message::new()
            .subject(format!("You were outbid on “{}”", self.title))
            .text(format!(
                "Hi {},\n\nSomeone placed a higher bid on “{}”. The current bid is {}.\n\n\
                 Open the auction to raise your bid: {}/auctions/{}\n",
                user.name,
                self.title,
                format_money(self.amount_cents, &self.currency),
                laravel::config().app.url.trim_end_matches('/'),
                self.auction_id,
            ))
    }

    fn sms(&self, _user: &User) -> String {
        format!(
            "Naba Gallery: you were outbid on \"{}\". Current bid {}.",
            self.title,
            format_money(self.amount_cents, &self.currency)
        )
    }
}

#[notification]
impl AuctionWon {
    fn mail(&self, user: &User) -> Message {
        Message::new()
            .subject(format!("You won “{}”", self.title))
            .text(format!(
                "Hi {},\n\nYou won “{}” for {}. Ownership has moved to your account; you can exhibit, \
                 download the original, or resell it.\n\nView the work: {}/auctions/{}\n",
                user.name,
                self.title,
                format_money(self.amount_cents, &self.currency),
                laravel::config().app.url.trim_end_matches('/'),
                self.auction_id,
            ))
    }

    fn sms(&self, _user: &User) -> String {
        format!(
            "Naba Gallery: you won \"{}\" for {}. Ownership is now yours.",
            self.title,
            format_money(self.amount_cents, &self.currency)
        )
    }
}

#[notification]
impl AuctionSold {
    fn mail(&self, user: &User) -> Message {
        Message::new().subject(format!("“{}” sold", self.title)).text(format!(
            "Hi {},\n\n“{}” sold for {}. {} was credited to your wallet after the {}% platform fee.\n\n\
                 Open your wallet: {}/studio/wallet\n",
            user.name,
            self.title,
            format_money(self.amount_cents, &self.currency),
            format_money(self.net_cents, &self.currency),
            self.fee_percent,
            laravel::config().app.url.trim_end_matches('/'),
        ))
    }

    fn sms(&self, _user: &User) -> String {
        format!(
            "Naba Gallery: \"{}\" sold for {}. {} credited after the {}% fee.",
            self.title,
            format_money(self.amount_cents, &self.currency),
            format_money(self.net_cents, &self.currency),
            self.fee_percent
        )
    }
}

impl ReceivesMail for User {
    fn mail_address(&self) -> Option<Address> {
        self.email
            .as_deref()
            .map(|email| Address::new(email).with_name(&self.name))
    }
}

impl ReceivesSms for User {
    fn sms_number(&self) -> Option<PhoneNumber> {
        self.phone.as_deref().map(PhoneNumber::new)
    }
}

pub async fn notify_outbid(previous_bidder: &User, auction_id: i64, title: String, amount_cents: i64, currency: &str) {
    if let Err(error) = notification::to(previous_bidder)
        .queue(AuctionOutbid {
            auction_id,
            title,
            amount_cents,
            currency: currency.to_owned(),
        })
        .await
    {
        tracing::warn!(%error, auction_id, "could not queue outbid notification");
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn notify_sold(
    winner: &User,
    seller: &User,
    auction_id: i64,
    title: String,
    amount_cents: i64,
    net_cents: i64,
    fee_percent: i32,
    currency: &str,
) {
    if let Err(error) = notification::to(winner)
        .queue(AuctionWon {
            auction_id,
            title: title.clone(),
            amount_cents,
            currency: currency.to_owned(),
        })
        .await
    {
        tracing::warn!(%error, auction_id, "could not queue winner notification");
    }

    if let Err(error) = notification::to(seller)
        .queue(AuctionSold {
            auction_id,
            title,
            amount_cents,
            net_cents,
            fee_percent,
            currency: currency.to_owned(),
        })
        .await
    {
        tracing::warn!(%error, auction_id, "could not queue seller notification");
    }
}

pub struct MerchOrderPlaced {
    pub reference: String,
    pub item_title: String,
    pub total_cents: i64,
    pub currency: String,
}

pub struct MerchOrderShipped {
    pub reference: String,
    pub courier: String,
    pub tracking_number: String,
    pub tracking_url: Option<String>,
}

pub struct MerchRoyaltyEarned {
    pub title: String,
    pub amount_cents: i64,
    pub currency: String,
}

#[notification]
impl MerchOrderPlaced {
    fn mail(&self, user: &User) -> Message {
        Message::new()
            .subject(format!("Order {} confirmed", self.reference))
            .text(format!(
                "Hi {},\n\nYour order for “{}” is confirmed. Total: {}.\n\n                 We will email tracking details when the print partner hands the parcel to the courier.\n\n                 View the order: {}/merch/orders/{}\n",
                user.name,
                self.item_title,
                format_money(self.total_cents, &self.currency),
                laravel::config().app.url.trim_end_matches('/'),
                self.reference,
            ))
    }

    fn sms(&self, _user: &User) -> String {
        format!(
            "Naba Gallery: order {} confirmed for {}. We will send tracking when it ships.",
            self.reference,
            format_money(self.total_cents, &self.currency)
        )
    }
}

#[notification]
impl MerchOrderShipped {
    fn mail(&self, user: &User) -> Message {
        let tracking = self
            .tracking_url
            .as_deref()
            .map(|url| format!("\nTrack the parcel: {url}\n"))
            .unwrap_or_default();

        Message::new()
            .subject(format!("Order {} has shipped", self.reference))
            .text(format!(
                "Hi {},\n\nOrder {} is on its way with {}. Tracking number: {}.\n{}\n                 View the order: {}/merch/orders/{}\n",
                user.name,
                self.reference,
                self.courier,
                self.tracking_number,
                tracking,
                laravel::config().app.url.trim_end_matches('/'),
                self.reference,
            ))
    }

    fn sms(&self, _user: &User) -> String {
        format!(
            "Naba Gallery: order {} shipped via {}. Tracking: {}.",
            self.reference, self.courier, self.tracking_number
        )
    }
}

#[notification]
impl MerchRoyaltyEarned {
    fn mail(&self, user: &User) -> Message {
        Message::new()
            .subject(format!("Royalty earned from “{}”", self.title))
            .text(format!(
                "Hi {},\n\n{} was added to your wallet from a merchandise sale of “{}”.\n\n                 Open your wallet: {}/studio/wallet\n",
                user.name,
                format_money(self.amount_cents, &self.currency),
                self.title,
                laravel::config().app.url.trim_end_matches('/'),
            ))
    }

    fn sms(&self, _user: &User) -> String {
        format!(
            "Naba Gallery: {} royalty credited for \"{}\".",
            format_money(self.amount_cents, &self.currency),
            self.title
        )
    }
}

pub async fn notify_merch_order(user: &User, reference: String, item_title: String, total_cents: i64, currency: &str) {
    if let Err(error) = notification::to(user)
        .queue(MerchOrderPlaced {
            reference,
            item_title,
            total_cents,
            currency: currency.to_owned(),
        })
        .await
    {
        tracing::warn!(%error, "could not queue merch order notification");
    }
}

pub async fn notify_merch_shipped(order: &crate::models::MerchOrder) {
    let Ok(Some(user)) = crate::models::User::query().find(order.user_id).await else {
        return;
    };
    let Some(courier) = order.courier.clone() else {
        return;
    };
    let Some(tracking_number) = order.tracking_number.clone() else {
        return;
    };

    if let Err(error) = notification::to(&user)
        .queue(MerchOrderShipped {
            reference: order.reference.clone(),
            courier,
            tracking_number,
            tracking_url: order.tracking_url.clone(),
        })
        .await
    {
        tracing::warn!(%error, "could not queue merch shipment notification");
    }
}

pub async fn notify_merch_royalty(user: &User, title: String, amount_cents: i64, currency: &str) {
    if let Err(error) = notification::to(user)
        .queue(MerchRoyaltyEarned {
            title,
            amount_cents,
            currency: currency.to_owned(),
        })
        .await
    {
        tracing::warn!(%error, "could not queue royalty notification");
    }
}
