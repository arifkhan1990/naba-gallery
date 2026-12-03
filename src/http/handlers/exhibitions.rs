use std::collections::HashMap;

use laravel::auth::{Auth, Authenticated};
use laravel::db::{self, col};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::auctions::AuctionSummary;
use crate::models::{
    Auction, AuctionStatus, Collection, Exhibition, ExhibitionItem, ExhibitionMember, ExhibitionMemberStatus,
    ExhibitionPhase, ExhibitionRole, ExhibitionStatus, ExhibitionView, ExhibitionVisibility, Photo, PhotoOwnership,
    User,
};
use crate::support::visitor_id;

#[derive(Serialize)]
struct ExhibitionCard {
    id: i64,
    title: String,
    slug: String,
    description: Option<String>,
    status: ExhibitionStatus,
    phase: ExhibitionPhase,
    visibility: ExhibitionVisibility,
    cover: Option<String>,
    host_name: String,
    items_count: u64,
    members_count: u64,
    starts_at: Option<laravel::time::Timestamp>,
    ends_at: Option<laravel::time::Timestamp>,
    live_auctions_count: u64,
    current_bid_total_cents: i64,
}

#[derive(Serialize)]
struct TopBid {
    auction_id: i64,
    photo_id: i64,
    title: String,
    amount_cents: i64,
    bid_count: u64,
    currency: String,
}

#[derive(Serialize)]
struct ExhibitionStats {
    views: u64,
    visitors: u64,
    works_with_bids: u64,
    active_auctions: u64,
    bids: u64,
    bidders: u64,
    current_bid_total_cents: i64,
    top_bid: Option<TopBid>,
}

#[derive(Serialize)]
struct CollectionOption {
    id: i64,
    name: String,
    photo_ids: Vec<i64>,
}

#[derive(Serialize)]
struct ExhibitionItemView {
    id: i64,
    photo_id: i64,
    note: Option<String>,
    position: i32,
    added_by_id: i64,
    added_by_name: String,
    photo: Photo,
    auction_id: Option<i64>,
    auction: Option<AuctionSummary>,
    can_remove: bool,
}

#[derive(Serialize)]
struct ExhibitionMemberView {
    id: i64,
    user_id: Option<i64>,
    name: String,
    role: ExhibitionRole,
    status: ExhibitionMemberStatus,
    invited_identifier: Option<String>,
    accepted_at: Option<laravel::time::Timestamp>,
    is_host: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewExhibition {
    #[validate(required, min_length(3), max_length(140))]
    pub title: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    #[validate(required, one_of("public", "private"))]
    pub visibility: String,
    #[validate(max_length(40))]
    pub starts_at: Option<String>,
    #[validate(max_length(40))]
    pub ends_at: Option<String>,
}

pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    head::merge(
        Head::new()
            .title("Exhibitions")
            .description("Rooms curated by photographers and collectors on Naba Gallery."),
    );

    let user = auth.user().await?;
    let mut query = Exhibition::query();

    query = match &user {
        Some(user) => query.filter(
            (Exhibition::status.eq(ExhibitionStatus::Live) & Exhibition::visibility.eq(ExhibitionVisibility::Public))
                | Exhibition::user_id.eq(user.id)
                | Exhibition::members.exists_where(ExhibitionMember::user_id.eq(user.id)),
        ),
        None => query.filter(
            Exhibition::status.eq(ExhibitionStatus::Live) & Exhibition::visibility.eq(ExhibitionVisibility::Public),
        ),
    };

    let raw_exhibitions = query
        .with((Exhibition::user, Exhibition::cover))
        .with_count(Exhibition::items)
        .with_count(Exhibition::members)
        .order_by(Exhibition::created_at.desc())
        .get()
        .await?;

    let exhibition_ids = raw_exhibitions
        .iter()
        .map(|exhibition| exhibition.id)
        .collect::<Vec<_>>();
    let open_auctions = if exhibition_ids.is_empty() {
        Vec::new()
    } else {
        Auction::query()
            .filter(Auction::exhibition_id.is_in(&exhibition_ids))
            .filter(Auction::status.is_in([AuctionStatus::Scheduled, AuctionStatus::Live]))
            .get()
            .await?
    };
    let mut auction_totals = HashMap::<i64, (u64, i64)>::new();

    for auction in &open_auctions {
        if let Some(exhibition_id) = auction.exhibition_id {
            let totals = auction_totals.entry(exhibition_id).or_default();
            totals.0 += 1;
            totals.1 += auction.current_bid_cents.unwrap_or(0);
        }
    }

    let now = laravel::now().timestamp();
    let mut exhibitions = raw_exhibitions
        .into_iter()
        .map(|exhibition| {
            let (live_auctions_count, current_bid_total_cents) =
                auction_totals.get(&exhibition.id).copied().unwrap_or((0, 0));
            let phase = exhibition.phase_at(now);

            ExhibitionCard {
                id: exhibition.id,
                title: exhibition.title,
                slug: exhibition.slug,
                description: exhibition.description,
                status: exhibition.status,
                phase,
                visibility: exhibition.visibility,
                cover: exhibition.cover.as_ref().map(|photo| photo.storage_path.clone()),
                host_name: exhibition.user.name.clone(),
                items_count: exhibition.items.count(),
                members_count: exhibition.members.count(),
                starts_at: exhibition.starts_at,
                ends_at: exhibition.ends_at,
                live_auctions_count,
                current_bid_total_cents,
            }
        })
        .collect::<Vec<_>>();

    exhibitions.sort_by_key(|exhibition| phase_rank(exhibition.phase));

    Ok(inertia::render(
        "Exhibitions/Index",
        props! {
            exhibitions,
            viewer => user.as_ref().map(|user| user.id),
        },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewExhibition>) -> laravel::Result<Redirect> {
    let starts_at = parse_datetime(input.starts_at.as_deref())?;
    let ends_at = parse_datetime(input.ends_at.as_deref())?;

    if let (Some(starts_at), Some(ends_at)) = (starts_at, ends_at)
        && ends_at <= starts_at
    {
        return Err(laravel::validation::InvalidInput::new()
            .with("ends_at", "The closing time must be after the opening time.")
            .into());
    }

    let slug = unique_slug(&input.title).await?;
    let visibility = if input.visibility == "private" {
        ExhibitionVisibility::Private
    } else {
        ExhibitionVisibility::Public
    };

    let exhibition = create!(Exhibition {
        user_id: user.id,
        title: &input.title,
        slug,
        description: input.description.clone(),
        cover_photo_id: None::<i64>,
        visibility,
        status: ExhibitionStatus::Draft,
        starts_at,
        ends_at,
        published_at: None::<laravel::time::Timestamp>,
    })
    .await?;

    create!(ExhibitionMember {
        exhibition_id: exhibition.id,
        user_id: Some(user.id),
        role: ExhibitionRole::Host,
        status: ExhibitionMemberStatus::Active,
        invited_by_id: None::<i64>,
        invited_identifier: None::<String>,
        invite_token: None::<String>,
        accepted_at: Some(laravel::now()),
    })
    .await?;

    inertia::flash("toast", "Exhibition created. Add photographs, then publish it.")?;

    Ok(Redirect::to(format!("/exhibitions/{}", exhibition.slug)))
}

pub async fn show(exhibition: Exhibition, auth: Auth<User>, session: Session) -> laravel::Result<Page> {
    let user = auth.user().await?;
    let membership = match &user {
        Some(user) => {
            ExhibitionMember::query()
                .filter(ExhibitionMember::exhibition_id.eq(exhibition.id))
                .filter(ExhibitionMember::user_id.eq(user.id))
                .filter(ExhibitionMember::status.eq(ExhibitionMemberStatus::Active))
                .first()
                .await?
        }
        None => None,
    };

    let is_host = user.as_ref().is_some_and(|user| user.id == exhibition.user_id);
    let can_manage = is_host || membership.is_some() || user.as_ref().is_some_and(|user| user.is_admin);
    let can_view = can_manage
        || (exhibition.status == ExhibitionStatus::Live && exhibition.visibility == ExhibitionVisibility::Public);

    laravel::abort_unless(can_view, 404)?;

    if !can_manage && should_track_view(&session, exhibition.id) {
        create!(ExhibitionView {
            exhibition_id: exhibition.id,
            user_id: user.as_ref().map(|user| user.id),
            visitor_id: visitor_id(&session),
            viewed_at: laravel::now(),
        })
        .await?;
    }

    let raw_items = ExhibitionItem::query()
        .filter(ExhibitionItem::exhibition_id.eq(exhibition.id))
        .with((ExhibitionItem::photo, ExhibitionItem::added_by))
        .order_by(ExhibitionItem::position)
        .order_by(ExhibitionItem::id)
        .get()
        .await?;

    let raw_members = ExhibitionMember::query()
        .filter(ExhibitionMember::exhibition_id.eq(exhibition.id))
        .with(ExhibitionMember::user)
        .order_by(ExhibitionMember::role)
        .order_by(ExhibitionMember::created_at)
        .get()
        .await?;

    let photo_ids = raw_items.iter().map(|item| item.photo_id).collect::<Vec<_>>();
    let raw_auctions = if photo_ids.is_empty() {
        Vec::new()
    } else {
        Auction::query()
            .filter(Auction::photo_id.is_in(&photo_ids))
            .filter(Auction::status.is_in([
                AuctionStatus::Scheduled,
                AuctionStatus::Live,
                AuctionStatus::Ended,
                AuctionStatus::Settled,
            ]))
            .order_by(Auction::created_at.desc())
            .get()
            .await?
    };
    let mut chosen_auctions = HashMap::<i64, Auction>::new();

    for auction in &raw_auctions {
        if auction.is_open() {
            chosen_auctions.insert(auction.photo_id, auction.clone());
        }
    }

    for auction in raw_auctions {
        chosen_auctions.entry(auction.photo_id).or_insert(auction);
    }

    let auctions = chosen_auctions.into_values().collect::<Vec<_>>();

    let viewer_id = user.as_ref().map(|user| user.id);
    let auction_ids = auctions.iter().map(|auction| auction.id).collect::<Vec<_>>();
    let auction_summaries = crate::actions::auctions::summaries(&auction_ids, viewer_id).await?;
    let auction_by_photo = auctions
        .iter()
        .filter_map(|auction| {
            auction_summaries
                .get(&auction.id)
                .map(|summary| (auction.photo_id, summary.clone()))
        })
        .collect::<HashMap<_, _>>();

    let owner_photo_ids = match &user {
        Some(user) => {
            PhotoOwnership::query()
                .filter(PhotoOwnership::owner_id.eq(user.id))
                .pluck(PhotoOwnership::photo_id)
                .await?
        }
        None => Vec::new(),
    };
    let items = raw_items
        .into_iter()
        .map(|item| {
            let photo = (*item.photo).clone();
            let added_by_name = item.added_by.name.clone();
            let auction = auction_by_photo.get(&item.photo_id).cloned();
            let auction_id = auction.as_ref().map(|auction| auction.id);
            let can_remove = is_host || Some(item.added_by_id) == viewer_id || owner_photo_ids.contains(&item.photo_id);

            ExhibitionItemView {
                id: item.id,
                photo_id: item.photo_id,
                note: item.note,
                position: item.position,
                added_by_id: item.added_by_id,
                added_by_name,
                photo,
                auction_id,
                auction,
                can_remove,
            }
        })
        .collect::<Vec<_>>();

    let now = laravel::now().timestamp();
    let stats = if can_manage {
        let views = ExhibitionView::query()
            .filter(ExhibitionView::exhibition_id.eq(exhibition.id))
            .count()
            .await?;
        let visitors = if views == 0 {
            0
        } else {
            let visitors: Option<i64> = db::table("exhibition_views")
                .filter(col("exhibition_id").eq(exhibition.id))
                .select([col("visitor_id").count_distinct().alias("visitors")])
                .value("visitors")
                .await?;

            visitors.unwrap_or(0).max(0) as u64
        };
        let bidders = if auction_ids.is_empty() {
            0
        } else {
            let bidders: Option<i64> = db::table("bids")
                .filter(col("auction_id").is_in(&auction_ids))
                .select([col("user_id").count_distinct().alias("bidders")])
                .value("bidders")
                .await?;

            bidders.unwrap_or(0).max(0) as u64
        };
        let bids = auction_summaries.values().map(|summary| summary.bid_count).sum::<u64>();
        let works_with_bids = auction_summaries
            .values()
            .filter(|summary| summary.bid_count > 0)
            .count() as u64;
        let active_auctions = auction_summaries
            .values()
            .filter(|summary| matches!(summary.status, AuctionStatus::Live))
            .count() as u64;
        let current_bid_total_cents = auction_summaries
            .values()
            .map(|summary| summary.current_bid_cents.unwrap_or(0))
            .sum::<i64>();
        let top_bid = auction_summaries
            .values()
            .filter_map(|summary| summary.current_bid_cents.map(|amount| (summary, amount)))
            .max_by_key(|(_, amount)| *amount)
            .and_then(|(summary, amount)| {
                items
                    .iter()
                    .find(|item| item.photo_id == summary.photo_id)
                    .map(|item| TopBid {
                        auction_id: summary.id,
                        photo_id: summary.photo_id,
                        title: item.photo.title.clone(),
                        amount_cents: amount,
                        bid_count: summary.bid_count,
                        currency: summary.currency.clone(),
                    })
            });

        Some(ExhibitionStats {
            views,
            visitors,
            works_with_bids,
            active_auctions,
            bids,
            bidders,
            current_bid_total_cents,
            top_bid,
        })
    } else {
        None
    };

    let members = raw_members
        .into_iter()
        .map(|member| {
            let name = member
                .user
                .as_ref()
                .map(|user| user.name.clone())
                .or_else(|| member.invited_identifier.clone())
                .unwrap_or_else(|| "Invited exhibitor".to_owned());
            let is_host = matches!(member.role, ExhibitionRole::Host);

            ExhibitionMemberView {
                id: member.id,
                user_id: member.user_id,
                name,
                role: member.role,
                status: member.status,
                invited_identifier: member.invited_identifier,
                accepted_at: member.accepted_at,
                is_host,
            }
        })
        .collect::<Vec<_>>();

    let owned = match &user {
        Some(user) => PhotoOwnership::query()
            .filter(PhotoOwnership::owner_id.eq(user.id))
            .with(PhotoOwnership::photo)
            .get()
            .await?
            .into_iter()
            .map(|ownership| (*ownership.photo).clone())
            .collect::<Vec<_>>(),
        None => Vec::new(),
    };
    let owned_ids = owner_photo_ids;
    let my_photos = owned
        .into_iter()
        .filter(|photo| !photo_ids.contains(&photo.id))
        .take(60)
        .collect::<Vec<_>>();
    let my_collections = match &user {
        Some(user) => Collection::query()
            .filter(Collection::user_id.eq(user.id))
            .with(Collection::photos)
            .order_by(Collection::name)
            .get()
            .await?
            .into_iter()
            .map(|collection| CollectionOption {
                id: collection.id,
                name: collection.name,
                photo_ids: collection.photos.iter().map(|photo| photo.id).collect(),
            })
            .collect::<Vec<_>>(),
        None => Vec::new(),
    };

    let phase = exhibition.phase_at(now);

    head::merge(
        Head::new().title(&exhibition.title).description(
            exhibition
                .description
                .as_deref()
                .unwrap_or("An exhibition on Naba Gallery."),
        ),
    );

    Ok(inertia::render(
        "Exhibitions/Show",
        props! {
            exhibition,
            phase,
            stats,
            items,
            members,
            my_photos,
            my_collections,
            owned_ids,
            is_host,
            can_manage,
            viewer => viewer_id,
        },
    ))
}

pub async fn update(
    exhibition: Exhibition,
    user: Authenticated<User>,
    Valid(input): Valid<NewExhibition>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(exhibition.user_id == user.id || user.is_admin, 404)?;

    let starts_at = parse_datetime(input.starts_at.as_deref())?;
    let ends_at = parse_datetime(input.ends_at.as_deref())?;

    if let (Some(starts_at), Some(ends_at)) = (starts_at, ends_at)
        && ends_at <= starts_at
    {
        return Err(laravel::validation::InvalidInput::new()
            .with("ends_at", "The closing time must be after the opening time.")
            .into());
    }

    let visibility = if input.visibility == "private" {
        ExhibitionVisibility::Private
    } else {
        ExhibitionVisibility::Public
    };

    let mut exhibition = exhibition;
    laravel::model::update!(exhibition {
        title: &input.title,
        description: input.description.clone(),
        visibility,
        starts_at,
        ends_at,
    })
    .await?;

    inertia::flash("toast", "Exhibition updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy(exhibition: Exhibition, user: Authenticated<User>) -> laravel::Result<Redirect> {
    laravel::abort_unless(exhibition.user_id == user.id || user.is_admin, 404)?;

    exhibition.delete().await?;

    inertia::flash("toast", "Exhibition deleted.")?;

    Ok(Redirect::to("/exhibitions"))
}

fn phase_rank(phase: ExhibitionPhase) -> u8 {
    match phase {
        ExhibitionPhase::Live => 0,
        ExhibitionPhase::Upcoming => 1,
        ExhibitionPhase::Draft => 2,
        ExhibitionPhase::Ended => 3,
    }
}

fn should_track_view(session: &Session, exhibition_id: i64) -> bool {
    let key = format!("exhibition_viewed:{exhibition_id}");
    let now = laravel::now().timestamp().as_second();

    if let Some(last_seen) = session.get::<i64>(&key)
        && now - last_seen < 1_800
    {
        return false;
    }

    session.put(&key, now);

    true
}

fn parse_datetime(value: Option<&str>) -> laravel::Result<Option<laravel::time::Timestamp>> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    let normalized = if value.ends_with('Z') || value.contains('+') {
        value.to_owned()
    } else if value.len() == 16 {
        format!("{value}:00Z")
    } else {
        format!("{value}Z")
    };

    normalized.parse::<laravel::time::Timestamp>().map(Some).map_err(|_| {
        laravel::validation::InvalidInput::new()
            .with("starts_at", "Enter a valid date and time.")
            .into()
    })
}

async fn unique_slug(title: &str) -> laravel::Result<String> {
    let base = {
        let slug = title.slug();

        if slug.is_empty() {
            "exhibition".to_owned()
        } else {
            slug.chars().take(60).collect()
        }
    };
    let mut candidate = base.clone();
    let mut attempt = 1;

    while Exhibition::query()
        .filter(Exhibition::slug.eq(&candidate))
        .exists()
        .await?
    {
        candidate = format!("{base}-{}", laravel::str::random(6));

        if attempt > 5 {
            return Err(laravel::Error::msg("could not create a unique exhibition slug"));
        }

        attempt += 1;
    }

    Ok(candidate)
}
