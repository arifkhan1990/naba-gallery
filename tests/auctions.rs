use laravel::notification;
use laravel::testing::prelude::*;

use app::actions::{ownership, wallets};
use app::jobs::SettleAuctions;
use app::models::{
    Auction, AuctionStatus, Bid, BidStatus, OwnershipTransfer, Photo, PhotoEvent, PhotoEventKind, PhotoOwnership, User,
    Wallet, WalletTransactionKind,
};

async fn funded_bidder(amount_cents: i64) -> laravel::Result<User> {
    let user = User::factory().create().await?;

    wallets::credit(
        user.id,
        amount_cents,
        WalletTransactionKind::TopUp,
        None,
        Some("test funds".to_owned()),
    )
    .await?;

    Ok(user)
}

#[laravel::test]
async fn an_auction_transfers_ownership_and_pays_the_seller_less_the_fee(app: Application) -> laravel::Result<()> {
    let _notifications = notification::fake();
    let seller = User::factory().create().await?;
    let first = funded_bidder(100_000).await?;
    let second = funded_bidder(100_000).await?;
    let photo = Photo::factory().create().await?;
    let mut photo = photo;
    laravel::model::update!(photo {
        author: "Original Author"
    })
    .await?;

    ownership::grant_upload(&photo, &seller).await?;

    app.post("/auctions")
        .form([
            ("photo_id", photo.id.to_string()),
            ("starting_bid", "100".to_string()),
            ("min_increment", "10".to_string()),
            ("duration_hours", "1".to_string()),
        ])
        .acting_as(&seller)
        .await
        .assert_redirect();

    let auction = Auction::first_where(Auction::photo_id.eq(photo.id))
        .await?
        .expect("the auction is created");

    let bid_response = app
        .post(format!("/auctions/{}/bids", auction.id))
        .form([("amount", "100")])
        .acting_as(&first)
        .await;
    bid_response.assert_valid(&["amount"]);
    bid_response.assert_redirect();

    let wallet = Wallet::first_where(Wallet::user_id.eq(first.id))
        .await?
        .expect("the bidder has a wallet");

    assert_eq!(wallet.held_cents, 10_000);

    app.post(format!("/auctions/{}/bids", auction.id))
        .form([("amount", "120")])
        .acting_as(&second)
        .await
        .assert_redirect();

    assert_eq!(
        Wallet::first_where(Wallet::user_id.eq(first.id))
            .await?
            .expect("the bidder has a wallet")
            .held_cents,
        0
    );

    let auction = Auction::find_or_fail(auction.id).await?;
    assert_eq!(auction.current_bid_cents, Some(12_000));
    assert_eq!(auction.status, AuctionStatus::Live);

    app.travel(2.hours());

    app.job(SettleAuctions).await.assert_succeeded();

    let auction = Auction::find_or_fail(auction.id).await?;
    assert_eq!(auction.status, AuctionStatus::Settled);
    assert_eq!(auction.winner_id, Some(second.id));

    let ownership = PhotoOwnership::first_where(PhotoOwnership::photo_id.eq(photo.id))
        .await?
        .expect("the photograph has an owner");
    assert_eq!(ownership.owner_id, second.id);

    let transfer = OwnershipTransfer::first_where(
        OwnershipTransfer::photo_id.eq(photo.id)
            & OwnershipTransfer::kind.eq(app::models::OwnershipTransferKind::AuctionSale),
    )
    .await?
    .expect("the sale has a transfer record");
    assert_eq!(transfer.from_user_id, Some(seller.id));
    assert_eq!(transfer.to_user_id, second.id);
    assert_eq!(transfer.amount_cents, 12_000);
    assert_eq!(transfer.fee_cents, 1_200);
    assert_eq!(transfer.seller_net_cents, 10_800);

    let seller_wallet = Wallet::first_where(Wallet::user_id.eq(seller.id))
        .await?
        .expect("the seller has a wallet");
    assert_eq!(seller_wallet.balance_cents, 10_800);

    let winner_wallet = Wallet::first_where(Wallet::user_id.eq(second.id))
        .await?
        .expect("the winner has a wallet");
    assert_eq!(winner_wallet.balance_cents, 88_000);
    assert_eq!(winner_wallet.held_cents, 0);

    let photo = Photo::find_or_fail(photo.id).await?;
    assert_eq!(photo.author, "Original Author");

    assert!(
        PhotoEvent::query()
            .filter(PhotoEvent::photo_id.eq(photo.id))
            .filter(PhotoEvent::kind.eq(PhotoEventKind::OwnershipTransferred))
            .exists()
            .await?
    );

    assert_eq!(
        Bid::first_where(Bid::user_id.eq(second.id))
            .await?
            .expect("the winning bid exists")
            .status,
        BidStatus::Won
    );

    app.get("/studio/photos")
        .acting_as(&second)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Studio/Photos");

    Ok(())
}

#[laravel::test]
async fn a_late_bid_extends_the_auction_window(app: Application) -> laravel::Result<()> {
    let _notifications = notification::fake();
    let seller = User::factory().create().await?;
    let bidder = funded_bidder(100_000).await?;
    let photo = Photo::factory().create().await?;
    ownership::grant_upload(&photo, &seller).await?;

    app.post("/auctions")
        .form([
            ("photo_id", photo.id.to_string()),
            ("starting_bid", "100".to_string()),
            ("min_increment", "10".to_string()),
            ("duration_hours", "1".to_string()),
        ])
        .acting_as(&seller)
        .await
        .assert_redirect();

    let auction = Auction::first_where(Auction::photo_id.eq(photo.id))
        .await?
        .expect("the auction is created");
    let original_ends_at = auction.ends_at;

    app.travel(59.minutes());

    app.post(format!("/auctions/{}/bids", auction.id))
        .form([("amount", "100")])
        .acting_as(&bidder)
        .await
        .assert_redirect();

    let auction = Auction::find_or_fail(auction.id).await?;
    assert!(auction.ends_at > original_ends_at);
    assert_eq!(auction.extension_count, 1);

    Ok(())
}

#[laravel::test]
async fn bids_require_funds_and_cannot_come_from_the_seller(app: Application) -> laravel::Result<()> {
    let _notifications = notification::fake();
    let seller = User::factory().create().await?;
    let broke = User::factory().create().await?;
    let photo = Photo::factory().create().await?;
    ownership::grant_upload(&photo, &seller).await?;

    app.post("/auctions")
        .form([
            ("photo_id", photo.id.to_string()),
            ("starting_bid", "100".to_string()),
            ("min_increment", "10".to_string()),
            ("duration_hours", "1".to_string()),
        ])
        .acting_as(&seller)
        .await
        .assert_redirect();

    let auction = Auction::first_where(Auction::photo_id.eq(photo.id))
        .await?
        .expect("the auction is created");

    app.post(format!("/auctions/{}/bids", auction.id))
        .form([("amount", "100")])
        .acting_as(&broke)
        .await
        .assert_invalid(&["amount"]);

    app.post(format!("/auctions/{}/bids", auction.id))
        .form([("amount", "100")])
        .acting_as(&seller)
        .await
        .assert_invalid(&["amount"]);

    assert_eq!(Auction::find_or_fail(auction.id).await?.current_bid_cents, None);

    Ok(())
}

#[laravel::test]
async fn a_seller_can_cancel_an_open_auction_and_release_the_hold(app: Application) -> laravel::Result<()> {
    let _notifications = notification::fake();
    let seller = User::factory().create().await?;
    let bidder = funded_bidder(100_000).await?;
    let photo = Photo::factory().create().await?;
    ownership::grant_upload(&photo, &seller).await?;

    app.post("/auctions")
        .form([
            ("photo_id", photo.id.to_string()),
            ("starting_bid", "100".to_string()),
            ("min_increment", "10".to_string()),
            ("duration_hours", "1".to_string()),
        ])
        .acting_as(&seller)
        .await
        .assert_redirect();

    let auction = Auction::first_where(Auction::photo_id.eq(photo.id))
        .await?
        .expect("the auction is created");

    app.post(format!("/auctions/{}/bids", auction.id))
        .form([("amount", "100")])
        .acting_as(&bidder)
        .await
        .assert_redirect();

    app.delete(format!("/auctions/{}", auction.id))
        .acting_as(&seller)
        .await
        .assert_redirect();

    assert_eq!(
        Auction::find_or_fail(auction.id).await?.status,
        AuctionStatus::Cancelled
    );
    assert_eq!(
        Wallet::first_where(Wallet::user_id.eq(bidder.id))
            .await?
            .expect("the bidder has a wallet")
            .held_cents,
        0
    );

    Ok(())
}

#[laravel::test]
async fn meeting_the_buyout_price_settles_immediately(app: Application) -> laravel::Result<()> {
    let _notifications = notification::fake();
    let seller = User::factory().create().await?;
    let buyer = funded_bidder(100_000).await?;
    let photo = Photo::factory().create().await?;
    ownership::grant_upload(&photo, &seller).await?;

    app.post("/auctions")
        .acting_as(&seller)
        .form([
            ("photo_id", photo.id.to_string()),
            ("starting_bid", "100".to_string()),
            ("min_increment", "10".to_string()),
            ("buyout_price", "300".to_string()),
            ("duration_hours", "24".to_string()),
        ])
        .await
        .assert_redirect();

    let auction = Auction::first_where(Auction::photo_id.eq(photo.id))
        .await?
        .expect("the auction is created");

    app.post(format!("/auctions/{}/bids", auction.id))
        .acting_as(&buyer)
        .form([("amount", "300")])
        .await
        .assert_redirect();

    app.job(SettleAuctions).await.assert_succeeded();

    let auction = Auction::find_or_fail(auction.id).await?;
    assert_eq!(auction.status, AuctionStatus::Settled);
    assert_eq!(auction.winner_id, Some(buyer.id));

    let ownership = PhotoOwnership::first_where(PhotoOwnership::photo_id.eq(photo.id))
        .await?
        .expect("the photograph has an owner");
    assert_eq!(ownership.owner_id, buyer.id);

    let transfer = OwnershipTransfer::first_where(
        OwnershipTransfer::photo_id.eq(photo.id)
            & OwnershipTransfer::kind.eq(app::models::OwnershipTransferKind::AuctionSale),
    )
    .await?
    .expect("the buyout has a transfer record");
    assert_eq!(transfer.amount_cents, 30_000);
    assert_eq!(transfer.fee_cents, 3_000);

    Ok(())
}

#[laravel::test]
async fn outbid_and_win_notifications_are_queued(app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let seller = User::factory().create().await?;
    let first = funded_bidder(100_000).await?;
    let second = funded_bidder(100_000).await?;
    let photo = Photo::factory().create().await?;
    ownership::grant_upload(&photo, &seller).await?;

    app.post("/auctions")
        .acting_as(&seller)
        .form([
            ("photo_id", photo.id.to_string()),
            ("starting_bid", "100".to_string()),
            ("min_increment", "10".to_string()),
            ("duration_hours", "1".to_string()),
        ])
        .await
        .assert_redirect();

    let auction = Auction::first_where(Auction::photo_id.eq(photo.id))
        .await?
        .expect("the auction is created");

    app.post(format!("/auctions/{}/bids", auction.id))
        .acting_as(&first)
        .form([("amount", "100")])
        .await
        .assert_redirect();

    app.post(format!("/auctions/{}/bids", auction.id))
        .acting_as(&second)
        .form([("amount", "120")])
        .await
        .assert_redirect();

    notifications.assert_sent_to::<app::notifications::AuctionOutbid>(&first);

    app.travel(2.hours());
    app.job(SettleAuctions).await.assert_succeeded();

    notifications.assert_sent_to::<app::notifications::AuctionWon>(&second);
    notifications.assert_sent_to::<app::notifications::AuctionSold>(&seller);

    Ok(())
}
