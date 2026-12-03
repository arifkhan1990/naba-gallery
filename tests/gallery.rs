use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

use app::models::{Collection, Photo, PhotoSource, Tag, User};

#[laravel::test]
async fn the_gallery_shows_photographs(app: Application) -> laravel::Result<()> {
    let photo = Photo::factory().create().await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Gallery/Index")
        .has("photos.data")
        .equals("photos.data.0.id", photo.id);

    Ok(())
}

#[laravel::test]
async fn photographs_can_be_filtered_by_source(app: Application) -> laravel::Result<()> {
    Photo::factory().create().await?;
    Photo::factory()
        .state(|photo, _| photo.source(PhotoSource::Nasa))
        .create()
        .await?;

    app.get("/?source=nasa")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("photos.data", 1);

    Ok(())
}

#[laravel::test]
async fn search_matches_tags(app: Application) -> laravel::Result<()> {
    let tagged = Photo::factory().create().await?;
    Photo::factory().create().await?;

    let tag = create!(Tag {
        name: "forest",
        slug: "forest",
    })
    .await?;

    tagged.tags().attach(&tag).await?;

    app.get("/?search=forest")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("photos.data", 1)
        .equals("photos.data.0.id", tagged.id);

    Ok(())
}

#[laravel::test]
async fn a_photo_page_counts_a_view(app: Application) -> laravel::Result<()> {
    let photo = Photo::factory().create().await?;

    app.get(format!("/photos/{}", photo.slug))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Gallery/Show")
        .equals("photo.id", photo.id);

    let updated = Photo::find_or_fail(photo.id).await?;

    assert_eq!(updated.views_count, 1);

    Ok(())
}

#[laravel::test]
async fn visitors_can_save_and_remove_a_favorite(app: Application) -> laravel::Result<()> {
    let photo = Photo::factory().create().await?;

    let saved = app.post(format!("/photos/{}/favorites", photo.slug)).await;
    saved.assert_redirect();

    app.assert_database_count("favorites", 1).await;
    assert_eq!(Photo::find_or_fail(photo.id).await?.favorites_count, 1);

    app.delete(format!("/photos/{}/favorites", photo.slug))
        .with_cookies_from(&saved)
        .await
        .assert_redirect();

    app.assert_database_count("favorites", 0).await;
    assert_eq!(Photo::find_or_fail(photo.id).await?.favorites_count, 0);

    Ok(())
}

#[laravel::test]
async fn a_visitor_can_build_a_collection(app: Application) -> laravel::Result<()> {
    let photo = Photo::factory().create().await?;

    let created = app.post("/collections").form([("name", "Weekend")]).await;
    created.assert_redirect();

    let collection = Collection::first_where(Collection::name.eq("Weekend"))
        .await?
        .expect("the collection should exist");

    app.post(format!("/collections/{}/photos", collection.slug))
        .with_cookies_from(&created)
        .form([("photo_id", photo.id.to_string())])
        .await
        .assert_redirect();

    app.assert_database_count("collection_photo", 1).await;

    app.get(format!("/collections/{}", collection.slug))
        .with_cookies_from(&created)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Collections/Show")
        .has_count("photos", 1);

    Ok(())
}

#[laravel::test]
async fn downloading_a_photo_returns_the_original(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let photo = Photo::factory().create().await?;

    disk.put(
        &format!("{}/original.jpg", photo.storage_path),
        b"original-image-bytes".as_slice(),
    )
    .await?;
    disk.put(
        &format!("{}/thumb.jpg", photo.storage_path),
        b"thumb-image-bytes".as_slice(),
    )
    .await?;

    app.get(format!("/media/{}/thumb.jpg", photo.storage_path))
        .await
        .assert_ok();

    app.get(format!("/photos/{}/download", photo.slug))
        .await
        .assert_ok()
        .assert_download(&format!("{}.jpg", photo.slug));

    assert_eq!(Photo::find_or_fail(photo.id).await?.downloads_count, 1);

    Ok(())
}

#[laravel::test]
async fn an_admin_can_edit_and_feature_a_photo(app: Application) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Gallery Admin",
        email: "admin@example.com",
        password: "password",
        is_admin: true,
    })
    .await?;
    let photo = Photo::factory().create().await?;

    app.put(format!("/admin/photos/{}", photo.id))
        .acting_as(&admin)
        .form([
            ("title", "A quieter title"),
            ("description", "A new description"),
            ("featured", "true"),
            ("tag_names", "sunset, sea"),
        ])
        .await
        .assert_redirect();

    let updated = Photo::find_or_fail(photo.id).await?;

    assert_eq!(updated.title, "A quieter title");
    assert!(updated.featured);
    assert_eq!(updated.tags().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn the_sitemap_lists_public_pages(app: Application) -> laravel::Result<()> {
    let photo = Photo::factory().create().await?;

    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "xml")
        .assert_see("<urlset")
        .assert_see(&photo.slug);

    app.get("/robots.txt").await.assert_ok().assert_see("Disallow: /admin");

    Ok(())
}

fn app_with_cdn() -> Application {
    app::testing::configure()
        .with_env("GALLERY_CDN_URL", "https://cdn.example.com/")
        .create()
}

#[laravel::test]
async fn public_image_variants_are_cached_without_a_session(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let photo = Photo::factory().create().await?;

    disk.put(
        &format!("{}/thumb-360.webp", photo.storage_path),
        b"webp-image-bytes".as_slice(),
    )
    .await?;
    disk.put(
        &format!("{}/original.jpg", photo.storage_path),
        b"original-image-bytes".as_slice(),
    )
    .await?;

    app.get(format!("/images/{}/thumb-360.webp", photo.storage_path))
        .await
        .assert_ok()
        .assert_header("cache-control", "public, max-age=31536000, immutable")
        .assert_header_missing("set-cookie");

    app.get(format!("/images/{}/medium-720.webp", photo.storage_path))
        .await
        .assert_status(404)
        .assert_header("cache-control", "no-store");

    app.get(format!("/images/{}/original.jpg", photo.storage_path))
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test(app = app_with_cdn)]
async fn media_urls_redirect_to_the_configured_cdn(app: Application) {
    app.get("/media/photos/aa/bb/thumb.jpg")
        .await
        .assert_redirect_to("https://cdn.example.com/photos/aa/bb/thumb.jpg");
}

#[laravel::test]
async fn guests_are_sent_to_the_admin_login(app: Application) {
    app.get("/admin").await.assert_redirect_to("/admin/login");
}

#[laravel::test]
async fn an_admin_can_sign_in(app: Application) -> laravel::Result<()> {
    let admin = create!(User {
        name: "Gallery Admin",
        email: "admin@example.com",
        password: "password",
        is_admin: true,
    })
    .await?;

    app.post("/admin/login")
        .form([("email", "admin@example.com"), ("password", "password")])
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&admin);

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Dashboard");

    Ok(())
}
