use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::{ownership, wallets};
use app::jobs::SettleAuctions;
use app::models::{
    Auction, Exhibition, ExhibitionItem, ExhibitionMember, ExhibitionMemberStatus, ExhibitionRole, ExhibitionStatus,
    ExhibitionVisibility, Photo, User, WalletTransactionKind,
};

async fn funded_user(amount_cents: i64) -> laravel::Result<User> {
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
async fn live_room_activity_is_visible_to_everyone_and_summarized_for_the_host(
    app: Application,
) -> laravel::Result<()> {
    let host = User::factory().create().await?;
    let first = funded_user(100_000).await?;
    let second = funded_user(100_000).await?;
    let photo = Photo::factory().create().await?;
    ownership::grant_upload(&photo, &host).await?;

    let exhibition = create!(Exhibition {
        user_id: host.id,
        title: "Bid Room",
        slug: "bid-room",
        visibility: ExhibitionVisibility::Public,
        status: ExhibitionStatus::Live,
        ends_at: Some(laravel::now().plus(2.hours())),
        published_at: Some(laravel::now()),
    })
    .await?;

    create!(ExhibitionItem {
        exhibition_id: exhibition.id,
        photo_id: photo.id,
        added_by_id: host.id,
        note: None::<String>,
        position: 0,
    })
    .await?;

    create!(ExhibitionMember {
        exhibition_id: exhibition.id,
        user_id: Some(host.id),
        role: ExhibitionRole::Host,
        status: ExhibitionMemberStatus::Active,
        invited_by_id: None::<i64>,
        invited_identifier: None::<String>,
        invite_token: None::<String>,
        accepted_at: Some(laravel::now()),
    })
    .await?;

    app.post("/auctions")
        .form([
            ("photo_id", photo.id.to_string()),
            ("exhibition_id", exhibition.id.to_string()),
            ("starting_bid", "100".to_string()),
            ("min_increment", "10".to_string()),
            ("duration_hours", "1".to_string()),
        ])
        .acting_as(&host)
        .await
        .assert_redirect();

    let auction = Auction::first_where(Auction::photo_id.eq(photo.id))
        .await?
        .expect("the auction is created");

    app.post(format!("/auctions/{}/bids", auction.id))
        .form([("amount", "100")])
        .acting_as(&first)
        .await
        .assert_redirect();

    app.post(format!("/auctions/{}/bids", auction.id))
        .form([("amount", "120")])
        .acting_as(&second)
        .await
        .assert_redirect();

    let visitor = app.get(format!("/exhibitions/{}", exhibition.slug)).await;
    visitor.assert_ok().assert_inertia().component("Exhibitions/Show");
    app.assert_database_count("exhibition_views", 1).await;

    app.get(format!("/exhibitions/{}", exhibition.slug))
        .with_cookies_from(&visitor)
        .await
        .assert_ok();
    app.assert_database_count("exhibition_views", 1).await;

    app.get(format!("/exhibitions/{}", exhibition.slug))
        .acting_as(&host)
        .await
        .assert_inertia()
        .component("Exhibitions/Show")
        .equals("stats.views", 1)
        .equals("stats.visitors", 1)
        .equals("stats.bids", 2)
        .equals("stats.bidders", 2)
        .equals("stats.works_with_bids", 1)
        .equals("stats.active_auctions", 1)
        .equals("stats.current_bid_total_cents", 12_000)
        .equals("stats.top_bid.amount_cents", 12_000)
        .equals("stats.top_bid.bid_count", 2);

    app.get(format!("/exhibitions/{}", exhibition.slug))
        .acting_as(&first)
        .await
        .assert_inertia()
        .component("Exhibitions/Show")
        .equals("phase", "live")
        .equals("items.0.auction.current_bid_cents", 12_000)
        .equals("items.0.auction.bid_count", 2)
        .equals("items.0.auction.bidder_count", 2)
        .equals("items.0.auction.viewer_outbid", true);

    app.get("/my-bids")
        .acting_as(&first)
        .await
        .assert_inertia()
        .component("Bids/Index")
        .equals("rows.0.state", "outbid")
        .equals("rows.0.minimum_bid_cents", 13_000)
        .equals("counts.outbid", 1)
        .equals("bid_alerts", 1);

    app.get("/my-bids")
        .acting_as(&second)
        .await
        .assert_inertia()
        .component("Bids/Index")
        .equals("rows.0.state", "winning")
        .equals("counts.winning", 1)
        .equals("bid_alerts", 0);

    app.get("/")
        .await
        .assert_inertia()
        .component("Gallery/Index")
        .equals("live_rooms.0.slug", "bid-room")
        .equals("live_auctions.0.current_bid_cents", 12_000)
        .equals("live_auctions.0.bid_count", 2);

    app.travel(2.hours());
    app.job(SettleAuctions).await.assert_succeeded();

    app.get(format!("/exhibitions/{}", exhibition.slug))
        .acting_as(&host)
        .await
        .assert_inertia()
        .component("Exhibitions/Show")
        .equals("stats.bids", 2)
        .equals("stats.bidders", 2)
        .equals("stats.works_with_bids", 1)
        .equals("stats.active_auctions", 0)
        .equals("stats.top_bid.amount_cents", 12_000)
        .equals("items.0.auction.status", "settled");

    app.get("/my-bids")
        .acting_as(&first)
        .await
        .assert_inertia()
        .component("Bids/Index")
        .equals("rows.0.state", "lost")
        .equals("counts.outbid", 0)
        .equals("bid_alerts", 0);

    Ok(())
}

#[laravel::test]
async fn exhibition_cards_say_whether_a_room_is_live_upcoming_or_ended(app: Application) -> laravel::Result<()> {
    let host = User::factory().create().await?;

    create!(Exhibition {
        user_id: host.id,
        title: "Already Over",
        slug: "already-over",
        visibility: ExhibitionVisibility::Public,
        status: ExhibitionStatus::Live,
        starts_at: Some(laravel::now().minus(3.hours())),
        ends_at: Some(laravel::now().minus(1.hours())),
        published_at: Some(laravel::now()),
    })
    .await?;

    create!(Exhibition {
        user_id: host.id,
        title: "Starts Tonight",
        slug: "starts-tonight",
        visibility: ExhibitionVisibility::Public,
        status: ExhibitionStatus::Live,
        starts_at: Some(laravel::now().plus(2.hours())),
        ends_at: Some(laravel::now().plus(4.hours())),
        published_at: Some(laravel::now()),
    })
    .await?;

    create!(Exhibition {
        user_id: host.id,
        title: "Open Right Now",
        slug: "open-right-now",
        visibility: ExhibitionVisibility::Public,
        status: ExhibitionStatus::Live,
        starts_at: Some(laravel::now().minus(1.hours())),
        ends_at: Some(laravel::now().plus(1.hours())),
        published_at: Some(laravel::now()),
    })
    .await?;

    app.get("/exhibitions")
        .await
        .assert_inertia()
        .component("Exhibitions/Index")
        .equals("exhibitions.0.phase", "live")
        .equals("exhibitions.1.phase", "upcoming")
        .equals("exhibitions.2.phase", "ended")
        .equals("live_exhibitions_count", 1);

    Ok(())
}
