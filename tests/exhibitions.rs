use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::ownership;
use app::models::{Exhibition, ExhibitionMember, ExhibitionMemberStatus, ExhibitionRole, Photo, User};

#[laravel::test]
async fn a_host_can_open_an_exhibition_room(app: Application) -> laravel::Result<()> {
    let host = User::factory().create().await?;
    let photo = Photo::factory().create().await?;
    ownership::grant_upload(&photo, &host).await?;

    app.post("/exhibitions")
        .form([
            ("title", "Coastal Light"),
            ("description", "A shared room of quiet shores."),
            ("visibility", "public"),
        ])
        .acting_as(&host)
        .await
        .assert_redirect();

    let exhibition = Exhibition::first_where(Exhibition::title.eq("Coastal Light"))
        .await?
        .expect("the exhibition is created");

    assert_eq!(exhibition.user_id, host.id);

    app.post(format!("/exhibitions/{}/items", exhibition.slug))
        .form([("photo_id", photo.id.to_string())])
        .acting_as(&host)
        .await
        .assert_redirect();

    app.assert_database_count("exhibition_items", 1).await;

    app.get(format!("/exhibitions/{}", exhibition.slug))
        .await
        .assert_not_found();

    app.post(format!("/exhibitions/{}/publish", exhibition.slug))
        .acting_as(&host)
        .await
        .assert_redirect();

    app.get(format!("/exhibitions/{}", exhibition.slug))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Exhibitions/Show");

    app.get("/exhibitions")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Exhibitions/Index");

    Ok(())
}

#[laravel::test]
async fn an_invited_exhibitor_can_join_and_contribute(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let host = User::factory().create().await?;
    let invitee = User::factory()
        .state(|user, _| user.email(Some("invitee@example.com".to_owned())))
        .create()
        .await?;
    let photo = Photo::factory().create().await?;
    ownership::grant_upload(&photo, &invitee).await?;

    let exhibition = create!(Exhibition {
        user_id: host.id,
        title: "Shared Walls",
        slug: "shared-walls",
    })
    .await?;

    app.post(format!("/exhibitions/{}/members", exhibition.slug))
        .form([("identifier", "invitee@example.com")])
        .acting_as(&host)
        .await
        .assert_redirect();

    let member = ExhibitionMember::first_where(ExhibitionMember::exhibition_id.eq(exhibition.id))
        .await?
        .expect("the invite exists");
    let token = member.invite_token.clone().expect("the invite has a token");

    assert_eq!(member.status, ExhibitionMemberStatus::Invited);

    app.get(format!("/exhibitions/invitations/{token}"))
        .await
        .assert_redirect_to("/login");

    app.get(format!("/exhibitions/invitations/{token}"))
        .acting_as(&invitee)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Exhibitions/Invitation");

    app.post(format!("/exhibitions/invitations/{token}"))
        .acting_as(&invitee)
        .await
        .assert_redirect();

    let member = ExhibitionMember::first_where(ExhibitionMember::id.eq(member.id))
        .await?
        .expect("the invite still exists");

    assert_eq!(member.status, ExhibitionMemberStatus::Active);
    assert_eq!(member.user_id, Some(invitee.id));

    app.post(format!("/exhibitions/{}/items", exhibition.slug))
        .form([("photo_id", photo.id.to_string())])
        .acting_as(&invitee)
        .await
        .assert_redirect();

    app.assert_database_count("exhibition_items", 1).await;

    app.delete(format!("/exhibitions/{}/members/{}", exhibition.slug, member.id))
        .acting_as(&host)
        .await
        .assert_redirect();

    app.assert_database_count("exhibition_members", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_member_cannot_exhibit_a_photograph_they_do_not_own(app: Application) -> laravel::Result<()> {
    let host = User::factory().create().await?;
    let someone_else = User::factory().create().await?;
    let photo = Photo::factory().create().await?;
    ownership::grant_upload(&photo, &someone_else).await?;

    let exhibition = create!(Exhibition {
        user_id: host.id,
        title: "Host Room",
        slug: "host-room",
    })
    .await?;

    create!(ExhibitionMember {
        exhibition_id: exhibition.id,
        user_id: Some(host.id),
        role: ExhibitionRole::Host,
        status: ExhibitionMemberStatus::Active,
        accepted_at: Some(laravel::now()),
    })
    .await?;

    app.post(format!("/exhibitions/{}/items", exhibition.slug))
        .form([("photo_id", photo.id.to_string())])
        .acting_as(&host)
        .await
        .assert_invalid(&["photo_id"]);

    app.assert_database_count("exhibition_items", 0).await;

    Ok(())
}

#[laravel::test]
async fn only_the_host_can_invite_exhibitors(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let host = User::factory().create().await?;
    let other = User::factory().create().await?;

    let exhibition = create!(Exhibition {
        user_id: host.id,
        title: "Private Room",
        slug: "private-room",
    })
    .await?;

    app.post(format!("/exhibitions/{}/members", exhibition.slug))
        .form([("identifier", "new@example.com")])
        .acting_as(&other)
        .await
        .assert_not_found();

    app.assert_database_count("exhibition_members", 0).await;

    Ok(())
}

#[laravel::test]
async fn an_exhibition_cannot_show_without_an_owned_photograph(app: Application) -> laravel::Result<()> {
    let host = User::factory().create().await?;
    let _photo = Photo::factory().create().await?;

    let exhibition = create!(Exhibition {
        user_id: host.id,
        title: "Empty Room",
        slug: "empty-room",
    })
    .await?;

    app.get(format!("/exhibitions/{}", exhibition.slug))
        .await
        .assert_not_found();

    app.assert_database_count("exhibition_items", 0).await;
    app.assert_database_count("photo_ownerships", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_host_can_remove_work_from_the_room(app: Application) -> laravel::Result<()> {
    let host = User::factory().create().await?;
    let photo = Photo::factory().create().await?;
    ownership::grant_upload(&photo, &host).await?;

    let exhibition = create!(Exhibition {
        user_id: host.id,
        title: "Removable Room",
        slug: "removable-room",
    })
    .await?;

    create!(ExhibitionMember {
        exhibition_id: exhibition.id,
        user_id: Some(host.id),
        role: ExhibitionRole::Host,
        status: ExhibitionMemberStatus::Active,
        accepted_at: Some(laravel::now()),
    })
    .await?;

    app.post(format!("/exhibitions/{}/items", exhibition.slug))
        .acting_as(&host)
        .form([("photo_id", photo.id.to_string())])
        .await
        .assert_redirect();

    let item = app::models::ExhibitionItem::first_where(app::models::ExhibitionItem::exhibition_id.eq(exhibition.id))
        .await?
        .expect("the work is hung");

    app.delete(format!("/exhibitions/{}/items/{}", exhibition.slug, item.id))
        .acting_as(&host)
        .await
        .assert_redirect();

    app.assert_database_count("exhibition_items", 0).await;

    Ok(())
}
