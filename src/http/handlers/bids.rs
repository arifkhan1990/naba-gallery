use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

use crate::actions::auctions;
use crate::models::{Auction, Photo, User};

#[laravel::input]
#[validate(authenticated)]
pub struct PlaceBid {
    #[validate(required, min_value(1))]
    pub amount: i64,
}

pub async fn store(
    auction: Auction,
    user: Authenticated<User>,
    Valid(input): Valid<PlaceBid>,
) -> laravel::Result<Redirect> {
    rate_limit::attempt(&format!("auction:bid:{}", user.id), Limit::per_minute(30)).await??;

    let amount_cents = input
        .amount
        .checked_mul(100)
        .ok_or_else(|| laravel::validation::InvalidInput::new().with("amount", "That bid is too large."))?;

    let outcome = auctions::place_bid(auction.id, &user, amount_cents).await?;

    if let (Some(previous_bidder_id), Some(previous_amount)) =
        (outcome.previous_bidder_id, outcome.previous_amount_cents)
        && previous_bidder_id != user.id
        && let Ok(previous) = User::find_or_fail(previous_bidder_id).await
        && let Ok(photo) = Photo::find_or_fail(auction.photo_id).await
    {
        crate::notifications::notify_outbid(&previous, auction.id, photo.title, previous_amount, &outcome.currency)
            .await;
    }

    if outcome.settled_now {
        inertia::flash("toast", "You met the buyout price. Ownership settles momentarily.")?;
    } else {
        inertia::flash("toast", "Bid placed.")?;
    }

    Ok(Redirect::back())
}
