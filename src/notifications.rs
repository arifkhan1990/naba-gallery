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
