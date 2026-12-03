use std::io::Cursor;

use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

use app::models::{Photo, PhotoEvent, PhotoOwnership, PhotoSource, User};

fn fixture_image(format: ImageFormat, name: &str) -> Attachment {
    let image = RgbImage::from_fn(2000, 1500, |x, y| Rgb([(x % 256) as u8, (y % 256) as u8, 120]));
    let mut output = Cursor::new(Vec::new());

    DynamicImage::ImageRgb8(image)
        .write_to(&mut output, format)
        .expect("the fixture image should encode");

    Attachment::from_data(output.into_inner(), name)
}

#[laravel::test]
async fn a_member_can_upload_and_own_a_photograph(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/studio/photos")
        .attach("photo", Attachment::fake_image("harbour.png", 2000, 1500))
        .form([
            ("title", "Harbour at dawn"),
            ("description", "A quiet morning on the coast."),
            ("tags", "coast, morning"),
        ])
        .acting_as(&user)
        .await
        .assert_redirect_to("/studio/photos");

    let photo = Photo::first_where(Photo::uploaded_by_id.eq(user.id))
        .await?
        .expect("the photograph is stored");

    assert_eq!(photo.source, PhotoSource::Upload);
    assert_eq!(photo.author, user.name);
    assert_eq!(photo.license, "All rights reserved");

    let ownership = PhotoOwnership::first_where(PhotoOwnership::photo_id.eq(photo.id))
        .await?
        .expect("the uploader owns the photograph");
    assert_eq!(ownership.owner_id, user.id);

    let event = PhotoEvent::first_where(PhotoEvent::photo_id.eq(photo.id))
        .await?
        .expect("the upload is written to the provenance log");
    assert_eq!(event.kind, app::models::PhotoEventKind::Uploaded);

    Ok(())
}

#[laravel::test]
async fn a_visually_duplicate_upload_is_rejected(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/studio/photos")
        .attach("photo", fixture_image(ImageFormat::Png, "first.png"))
        .form([("title", "First copy")])
        .acting_as(&user)
        .await
        .assert_redirect_to("/studio/photos");

    app.post("/studio/photos")
        .attach("photo", fixture_image(ImageFormat::Jpeg, "second.jpg"))
        .form([("title", "Second copy")])
        .acting_as(&user)
        .await
        .assert_invalid(&["photo"]);

    assert_eq!(Photo::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_member_can_upload_a_photograph_below_the_import_floor(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/studio/photos")
        .attach("photo", Attachment::fake_image("generated.png", 1408, 768))
        .form([("title", "Misty rainforest stream")])
        .acting_as(&user)
        .await
        .assert_redirect_to("/studio/photos");

    let photo = Photo::first_where(Photo::uploaded_by_id.eq(user.id))
        .await?
        .expect("the photograph is stored");

    assert_eq!((photo.width, photo.height), (1408, 768));

    Ok(())
}

#[laravel::test]
async fn a_member_upload_below_the_upload_floor_is_rejected(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/studio/photos")
        .attach("photo", Attachment::fake_image("too-small.png", 1024, 768))
        .form([("title", "Too small")])
        .acting_as(&user)
        .await
        .assert_invalid(&["photo"]);

    assert_eq!(Photo::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn only_the_owner_can_download_a_member_photograph(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.post("/studio/photos")
        .attach("photo", Attachment::fake_image("private.png", 2000, 1500))
        .form([("title", "Private print")])
        .acting_as(&owner)
        .await
        .assert_redirect();

    let photo = Photo::first_where(Photo::uploaded_by_id.eq(owner.id))
        .await?
        .expect("the photograph is stored");

    app.get(format!("/photos/{}/download", photo.slug))
        .await
        .assert_forbidden();

    let original = format!("/media/{}/original.{}", photo.storage_path, photo.original_extension);
    app.get(&original).await.assert_forbidden();

    app.get(&original).acting_as(&owner).await.assert_ok();

    app.get(format!("/photos/{}/download", photo.slug))
        .acting_as(&other)
        .await
        .assert_forbidden();

    app.get(format!("/photos/{}/download", photo.slug))
        .acting_as(&owner)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_upload_photographs(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;

    app.post("/studio/photos")
        .attach("photo", Attachment::fake_image("shot.png", 2000, 1500))
        .form([("title", "Nope")])
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn a_member_cannot_delete_another_members_photograph(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.post("/studio/photos")
        .attach("photo", Attachment::fake_image("delete-me.png", 2000, 1500))
        .form([("title", "Delete me")])
        .acting_as(&owner)
        .await
        .assert_redirect();

    let photo = Photo::first_where(Photo::uploaded_by_id.eq(owner.id))
        .await?
        .expect("the photograph is stored");

    app.delete(format!("/studio/photos/{}", photo.slug))
        .acting_as(&other)
        .await
        .assert_not_found();

    app.assert_model_exists(&photo).await;

    Ok(())
}
