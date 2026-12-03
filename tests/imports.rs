use std::io::Cursor;

use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use laravel::http::client;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

use app::jobs::ImportPhotos;
use app::models::{ImportRun, ImportStatus, Photo, PhotoSource, Tag, User};

fn sample_png() -> Vec<u8> {
    sample_png_at(1600, 1200)
}

fn sample_png_at(width: u32, height: u32) -> Vec<u8> {
    let image = RgbImage::from_fn(width, height, |x, y| Rgb([(x % 256) as u8, (y % 256) as u8, 120]));
    let mut output = Cursor::new(Vec::new());

    DynamicImage::ImageRgb8(image)
        .write_to(&mut output, ImageFormat::Png)
        .expect("the fixture image should encode");

    output.into_inner()
}

fn sample_jpeg() -> Vec<u8> {
    let image = RgbImage::from_fn(1600, 1200, |x, y| Rgb([(x % 256) as u8, (y % 256) as u8, 120]));
    let mut output = Cursor::new(Vec::new());

    DynamicImage::ImageRgb8(image)
        .write_to(&mut output, ImageFormat::Jpeg)
        .expect("the JPEG fixture should encode");

    output.into_inner()
}

async fn queued_picsum_import() -> laravel::Result<ImportRun> {
    queued_import(PhotoSource::Picsum, None).await
}

fn app_with_flickr() -> Application {
    app::testing::configure()
        .with_env("GALLERY_FLICKR_KEY", "test-key")
        .create()
}

async fn queued_import(source: PhotoSource, query: Option<&str>) -> laravel::Result<ImportRun> {
    create!(ImportRun {
        source,
        search_query: query.map(str::to_owned),
        requested_count: 1,
        status: ImportStatus::Queued,
        error: None::<String>,
        started_at: None,
        finished_at: None,
    })
    .await
}

#[laravel::test]
async fn a_picsum_import_downloads_and_processes_an_image(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let image = sample_png();
    let http = client::fake()
        .with(
            "picsum.photos/v2/list*",
            json!([{
                "id": "42",
                "author": "Test Author",
                "width": 2000,
                "height": 1500,
                "url": "https://picsum.photos/id/42/info",
                "download_url": "https://picsum.photos/id/42/2000/1500"
            }]),
        )
        .with(
            "picsum.photos/id/42/*",
            client::response().header("content-type", "image/png").body(image),
        );

    let run = queued_picsum_import().await?;

    ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;

    let run = ImportRun::find_or_fail(run.id).await?;

    assert_eq!(run.status, ImportStatus::Completed);
    assert_eq!(run.imported_count, 1);
    assert_eq!(run.failed_count, 0);

    let photo = Photo::first_where(Photo::source_id.eq("42"))
        .await?
        .expect("the photo should be stored");

    assert_eq!(photo.source, PhotoSource::Picsum);
    assert_eq!(photo.width, 1600);
    assert_eq!(photo.height, 1200);
    assert_eq!(photo.original_extension, "png");
    assert_eq!(photo.author, "Test Author");
    assert!(photo.placeholder.starts_with("data:image/jpeg;base64,"));

    for name in [
        "original.png",
        "thumb.jpg",
        "medium.jpg",
        "large.jpg",
        "thumb-360.webp",
        "thumb-480.webp",
        "thumb-720.webp",
        "medium-720.webp",
        "medium-1400.webp",
        "large-1600.webp",
        "large-2400.webp",
    ] {
        disk.assert_exists(&format!("{}/{name}", photo.storage_path)).await;
    }

    http.assert_sent_count(2);
    app.assert_database_count("photos", 1).await;

    Ok(())
}

#[laravel::test]
async fn duplicate_imports_are_skipped(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let image = sample_png();
    let _http = client::fake()
        .with(
            "picsum.photos/v2/list*",
            json!([{
                "id": "77",
                "author": "Test Author",
                "width": 2000,
                "height": 1500,
                "url": "https://picsum.photos/id/77/info",
                "download_url": "https://picsum.photos/id/77/2000/1500"
            }]),
        )
        .with(
            "picsum.photos/id/77/*",
            client::response().header("content-type", "image/png").body(image),
        );

    for _ in 0..2 {
        let run = queued_picsum_import().await?;

        ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;
    }

    app.assert_database_count("photos", 1).await;

    let run = ImportRun::query()
        .order_by(ImportRun::id.desc())
        .first()
        .await?
        .expect("the second import should exist");

    assert_eq!(run.skipped_count, 1);

    Ok(())
}

#[laravel::test]
async fn visually_identical_imports_with_different_bytes_are_skipped(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let png = sample_png();
    let jpeg = sample_jpeg();
    let _http = client::fake()
        .with(
            "picsum.photos/v2/list*",
            json!([
                {
                    "id": "201",
                    "author": "First Author",
                    "width": 2000,
                    "height": 1500,
                    "url": "https://picsum.photos/id/201/info",
                    "download_url": "https://picsum.photos/id/201/2000/1500"
                },
                {
                    "id": "202",
                    "author": "Second Author",
                    "width": 2000,
                    "height": 1500,
                    "url": "https://picsum.photos/id/202/info",
                    "download_url": "https://picsum.photos/id/202/2000/1500"
                }
            ]),
        )
        .with(
            "picsum.photos/id/201/*",
            client::response().header("content-type", "image/png").body(png),
        )
        .with(
            "picsum.photos/id/202/*",
            client::response().header("content-type", "image/jpeg").body(jpeg),
        );

    for _ in 0..2 {
        let run = queued_picsum_import().await?;

        ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;
    }

    app.assert_database_count("photos", 1).await;

    let run = ImportRun::query()
        .order_by(ImportRun::id.desc())
        .first()
        .await?
        .expect("the second import should exist");

    assert_eq!(run.skipped_count, 1);

    Ok(())
}

#[laravel::test]
async fn an_import_resumes_after_the_results_earlier_runs_consumed(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let image = sample_png();
    let _http = client::fake()
        .with(
            "picsum.photos/v2/list*",
            json!([
                {
                    "id": "1",
                    "author": "First Author",
                    "width": 2000,
                    "height": 1500,
                    "url": "https://picsum.photos/id/1/info",
                    "download_url": "https://picsum.photos/id/1/2000/1500"
                },
                {
                    "id": "2",
                    "author": "Second Author",
                    "width": 2000,
                    "height": 1500,
                    "url": "https://picsum.photos/id/2/info",
                    "download_url": "https://picsum.photos/id/2/2000/1500"
                }
            ]),
        )
        .with(
            "picsum.photos/id/2/*",
            client::response().header("content-type", "image/png").body(image),
        );

    create!(ImportRun {
        source: PhotoSource::Picsum,
        search_query: None::<String>,
        requested_count: 1,
        skipped_count: 1,
        status: ImportStatus::Completed,
        error: None::<String>,
        started_at: None,
        finished_at: None,
    })
    .await?;

    let run = queued_picsum_import().await?;

    ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;

    let run = ImportRun::find_or_fail(run.id).await?;

    assert_eq!(run.status, ImportStatus::Completed);
    assert_eq!(run.imported_count, 1);
    assert_eq!(run.skipped_count, 0);
    assert_eq!(Photo::query().count().await?, 1);
    Photo::first_where(Photo::source_id.eq("2"))
        .await?
        .expect("the import should continue past the consumed result");

    Ok(())
}

#[laravel::test]
async fn an_admin_can_start_an_import_from_the_panel(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let image = sample_png();
    let _http = client::fake()
        .with(
            "picsum.photos/v2/list*",
            json!([{
                "id": "91",
                "author": "Panel Author",
                "width": 2000,
                "height": 1500,
                "url": "https://picsum.photos/id/91/info",
                "download_url": "https://picsum.photos/id/91/2000/1500"
            }]),
        )
        .with(
            "picsum.photos/id/91/*",
            client::response().header("content-type", "image/png").body(image),
        );
    let admin = create!(User {
        name: "Gallery Admin",
        email: "admin@example.com",
        password: "password",
        is_admin: true,
    })
    .await?;

    app.post("/admin/imports")
        .acting_as(&admin)
        .form([("source", "picsum"), ("requested_count", "1")])
        .await
        .assert_redirect();

    app.assert_database_count("photos", 1).await;

    let run = ImportRun::query()
        .order_by(ImportRun::id.desc())
        .first()
        .await?
        .expect("the import run should exist");

    assert_eq!(run.status, ImportStatus::Completed);
    assert_eq!(run.imported_count, 1);

    Ok(())
}

#[laravel::test]
async fn an_openverse_import_keeps_credit_and_tags(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let image = sample_png();
    let _http = client::fake()
        .with(
            "api.openverse.org/*",
            json!({
                "results": [{
                    "id": "0d1f2a3b-1111-2222-3333-444455556666",
                    "title": "Mountain lake",
                    "url": "https://images.example.com/lake.png",
                    "foreign_landing_url": "https://example.com/lake",
                    "creator": "A Photographer",
                    "creator_url": "https://example.com/author",
                    "license": "by-sa",
                    "license_version": "4.0",
                    "license_url": "https://creativecommons.org/licenses/by-sa/4.0/",
                    "tags": [{ "name": "mountains" }, { "name": "lake" }]
                }]
            }),
        )
        .with(
            "images.example.com/*",
            client::response().header("content-type", "image/png").body(image),
        );

    let run = create!(ImportRun {
        source: PhotoSource::Openverse,
        search_query: Some("mountains".to_string()),
        requested_count: 1,
        status: ImportStatus::Queued,
        error: None::<String>,
        started_at: None,
        finished_at: None,
    })
    .await?;

    ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;

    let photo = Photo::first_where(Photo::source_id.eq("0d1f2a3b-1111-2222-3333-444455556666"))
        .await?
        .expect("the photo should be stored");

    assert_eq!(photo.source, PhotoSource::Openverse);
    assert_eq!(photo.author, "A Photographer");
    assert_eq!(photo.license, "CC BY-SA 4.0");
    assert_eq!(photo.tags().count().await?, 2);
    app.assert_database_count("photos", 1).await;

    Ok(())
}

#[laravel::test]
async fn an_import_tags_the_photo_with_its_search_subject(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let image = sample_png();
    let _http = client::fake()
        .with(
            "api.openverse.org/*",
            json!({
                "results": [{
                    "id": "subject-photo",
                    "title": "Morning coffee",
                    "url": "https://images.example.com/coffee.png",
                    "creator": "A Photographer",
                    "license": "cc0",
                    "license_url": "https://creativecommons.org/publicdomain/zero/1.0/"
                }]
            }),
        )
        .with(
            "images.example.com/*",
            client::response().header("content-type", "image/png").body(image),
        );

    let run = queued_import(PhotoSource::Openverse, Some("coffee")).await?;

    ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;

    let photo = Photo::first_where(Photo::source_id.eq("subject-photo"))
        .await?
        .expect("the photo should be stored");

    assert_eq!(photo.tags().count().await?, 1);
    Tag::first_where(Tag::slug.eq("coffee"))
        .await?
        .expect("the search subject should be attached as a tag");

    Ok(())
}

#[laravel::test]
async fn a_wikimedia_import_keeps_featured_credit_and_license(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let image = sample_png();
    let _http = client::fake()
        .with(
            "commons.wikimedia.org/*",
            json!({
                "query": {
                    "pages": [{
                        "pageid": 12345,
                        "title": "File:Mountain lake.jpg",
                        "imageinfo": [{
                            "url": "https://upload.wikimedia.org/wikipedia/commons/mountain.jpg",
                            "thumburl": "https://upload.wikimedia.org/wikipedia/commons/thumb/mountain.jpg/2400px-mountain.jpg",
                            "width": 4000,
                            "height": 3000,
                            "size": 5000000,
                            "mime": "image/jpeg",
                            "descriptionurl": "https://commons.wikimedia.org/wiki/File:Mountain_lake.jpg",
                            "extmetadata": {
                                "Artist": { "value": "<a href=\"#\">Test Photographer</a>" },
                                "LicenseShortName": { "value": "CC BY-SA 4.0" },
                                "LicenseUrl": { "value": "https://creativecommons.org/licenses/by-sa/4.0/" },
                                "ImageDescription": { "value": "A <b>test</b> lake." },
                                "Categories": { "value": "Featured pictures of lakes|Lakes|Test images" }
                            }
                        }]
                    }]
                }
            }),
        )
        .with(
            "upload.wikimedia.org/*",
            client::response().header("content-type", "image/png").body(image),
        );

    let run = queued_import(PhotoSource::Wikimedia, None).await?;
    ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;

    let photo = Photo::first_where(Photo::source_id.eq("12345"))
        .await?
        .expect("the Wikimedia photo should be stored");

    assert_eq!(photo.source, PhotoSource::Wikimedia);
    assert_eq!(photo.author, "Test Photographer");
    assert_eq!(photo.license, "CC BY-SA 4.0");
    assert_eq!(
        photo.source_url.as_deref(),
        Some("https://commons.wikimedia.org/wiki/File:Mountain_lake.jpg")
    );
    assert_eq!(photo.description.as_deref(), Some("A test lake."));
    assert_eq!(photo.tags().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn a_cleveland_import_uses_the_high_resolution_print(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let image = sample_png();
    let _http = client::fake()
        .with(
            "openaccess-api.clevelandart.org/*",
            json!({
                "data": [{
                    "id": 4242,
                    "accession_number": "2020.1",
                    "title": "Test painting",
                    "creation_date": "c. 1900",
                    "url": "https://clevelandart.org/art/2020.1",
                    "share_license_status": "CC0",
                    "description": "A <b>test</b> painting.",
                    "type": "Painting",
                    "technique": "oil on canvas",
                    "culture": ["France"],
                    "creators": [{ "description": "Test Artist (French, 1900-2000)" }],
                    "images": {
                        "print": {
                            "url": "https://openaccess-cdn.clevelandart.org/2020.1/2020.1_print.jpg",
                            "width": "3000",
                            "height": "2400"
                        },
                        "web": {
                            "url": "https://openaccess-cdn.clevelandart.org/2020.1/2020.1_web.jpg",
                            "width": "750",
                            "height": "600"
                        }
                    }
                }]
            }),
        )
        .with(
            "openaccess-cdn.clevelandart.org/*",
            client::response().header("content-type", "image/png").body(image),
        );

    let run = queued_import(PhotoSource::Cleveland, None).await?;
    ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;

    let photo = Photo::first_where(Photo::source_id.eq("2020.1"))
        .await?
        .expect("the Cleveland artwork should be stored");

    assert_eq!(photo.source, PhotoSource::Cleveland);
    assert_eq!(photo.author, "Test Artist (French, 1900-2000)");
    assert_eq!(photo.license, "CC0");
    assert_eq!(photo.description.as_deref(), Some("A test painting."));
    assert!(photo.tags().count().await? >= 4);

    Ok(())
}

#[laravel::test]
async fn a_met_import_keeps_public_domain_credit(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let image = sample_png();
    let _http = client::fake()
        .with(
            "collectionapi.metmuseum.org/public/collection/v1.1/*",
            json!({ "total": 1, "objectIDs": [436535] }),
        )
        .with(
            "collectionapi.metmuseum.org/public/collection/v1/objects/*",
            json!({
                "objectID": 436535,
                "title": "Wheat Field with Cypresses",
                "artistDisplayName": "Vincent van Gogh",
                "artistWikidata_URL": "https://www.wikidata.org/wiki/Q5582",
                "isPublicDomain": true,
                "primaryImage": "https://images.metmuseum.org/CRDImages/ep/original/test.jpg",
                "objectURL": "https://www.metmuseum.org/art/collection/search/436535",
                "objectDate": "1889",
                "medium": "Oil on canvas",
                "creditLine": "Purchase",
                "department": "European Paintings",
                "classification": "Paintings",
                "culture": "",
                "period": "",
                "tags": [{ "term": "Paintings" }, { "term": "Van Gogh" }]
            }),
        )
        .with(
            "images.metmuseum.org/*",
            client::response().header("content-type", "image/png").body(image),
        );

    let run = queued_import(PhotoSource::Met, None).await?;
    ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;

    let photo = Photo::first_where(Photo::source_id.eq("436535"))
        .await?
        .expect("the Met artwork should be stored");

    assert_eq!(photo.source, PhotoSource::Met);
    assert_eq!(photo.author, "Vincent van Gogh");
    assert_eq!(photo.license, "CC0");
    assert_eq!(photo.description.as_deref(), Some("1889 · Oil on canvas"));
    assert_eq!(
        photo.source_url.as_deref(),
        Some("https://www.metmuseum.org/art/collection/search/436535")
    );

    Ok(())
}

#[laravel::test]
async fn a_nasa_import_prefers_the_original_image(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let image = sample_png();
    let _http = client::fake()
        .with(
            "images-api.nasa.gov/*",
            json!({
                "collection": {
                    "items": [{
                        "data": [{
                            "nasa_id": "PIA14417",
                            "title": "Dumbbell Nebula",
                            "description": "A <b>test</b> nebula.",
                            "secondary_creator": "NASA/JPL-Caltech",
                            "keywords": ["nebula", "space"]
                        }],
                        "links": [
                            {
                                "href": "https://images-assets.nasa.gov/image/PIA14417/PIA14417~medium.jpg",
                                "rel": "alternate",
                                "width": 1280,
                                "height": 640
                            },
                            {
                                "href": "https://images-assets.nasa.gov/image/PIA14417/PIA14417~orig.jpg",
                                "rel": "canonical",
                                "width": 2800,
                                "height": 1400
                            }
                        ]
                    }]
                }
            }),
        )
        .with(
            "images-assets.nasa.gov/*",
            client::response().header("content-type", "image/png").body(image),
        );

    let run = queued_import(PhotoSource::Nasa, None).await?;
    ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;

    let photo = Photo::first_where(Photo::source_id.eq("PIA14417"))
        .await?
        .expect("the NASA image should be stored");

    assert_eq!(photo.source, PhotoSource::Nasa);
    assert_eq!(photo.author, "NASA/JPL-Caltech");
    assert_eq!(photo.license, "NASA media guidelines");
    assert_eq!(photo.description.as_deref(), Some("A test nebula."));
    assert_eq!(photo.tags().count().await?, 3);
    assert_eq!(
        photo.source_url.as_deref(),
        Some("https://images.nasa.gov/details/PIA14417")
    );

    Ok(())
}

#[laravel::test]
async fn low_resolution_images_are_skipped(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let image = sample_png_at(640, 480);
    let _http = client::fake()
        .with(
            "picsum.photos/v2/list*",
            json!([{
                "id": "small",
                "author": "Test Author",
                "width": 2000,
                "height": 1500,
                "url": "https://picsum.photos/id/small/info",
                "download_url": "https://picsum.photos/id/small/2000/1500"
            }]),
        )
        .with(
            "picsum.photos/id/small/*",
            client::response().header("content-type", "image/png").body(image),
        );

    let run = queued_import(PhotoSource::Picsum, None).await?;
    ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;

    let run = ImportRun::find_or_fail(run.id).await?;

    assert_eq!(run.status, ImportStatus::Completed);
    assert_eq!(run.imported_count, 0);
    assert_eq!(run.skipped_count, 1);
    app.assert_database_count("photos", 0).await;

    Ok(())
}

#[laravel::test(app = app_with_flickr)]
async fn a_flickr_import_keeps_the_cc_license(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let image = sample_png();
    let _http = client::fake()
        .with(
            "api.flickr.com/services/rest*",
            json!({
                "photos": {
                    "photo": [{
                        "id": "123456",
                        "owner": "98765@N00",
                        "title": "Test Flickr photo",
                        "ownername": "Flickr Author",
                        "description": { "_content": "A <b>test</b> Flickr photo." },
                        "license": 4,
                        "url_o": "https://live.staticflickr.com/65535/123456_abcdef_o.jpg",
                        "url_k": "https://live.staticflickr.com/65535/123456_abcdef_k.jpg",
                        "url_h": "https://live.staticflickr.com/65535/123456_abcdef_h.jpg",
                        "url_b": "https://live.staticflickr.com/65535/123456_abcdef_b.jpg",
                        "o_width": "3000",
                        "o_height": "2000",
                        "tags": "mountains landscape"
                    }]
                },
                "stat": "ok"
            }),
        )
        .with(
            "live.staticflickr.com/*",
            client::response().header("content-type", "image/png").body(image),
        );

    let run = queued_import(PhotoSource::Flickr, Some("landscape")).await?;
    ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;

    let photo = Photo::first_where(Photo::source_id.eq("123456"))
        .await?
        .expect("the Flickr photo should be stored");

    assert_eq!(photo.source, PhotoSource::Flickr);
    assert_eq!(photo.author, "Flickr Author");
    assert_eq!(photo.license, "CC BY");
    assert_eq!(photo.description.as_deref(), Some("A test Flickr photo."));
    assert_eq!(
        photo.source_url.as_deref(),
        Some("https://www.flickr.com/photos/98765@N00/123456")
    );
    assert_eq!(photo.tags().count().await?, 3);

    Ok(())
}

#[laravel::test]
async fn a_mastodon_import_keeps_the_status_credit(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let image = sample_png();
    let _http = client::fake()
        .with(
            "mastodon.social/api/v1/timelines/tag/*",
            json!([{
                "id": "117720437201427455",
                "url": "https://mastodon.social/@tester/117720437201427455",
                "content": "<p>A <b>test</b> photograph.</p>",
                "account": {
                    "display_name": "Test Photographer",
                    "acct": "tester@mastodon.social",
                    "url": "https://mastodon.social/@tester"
                },
                "tags": [{ "name": "ccbysa" }, { "name": "photography" }],
                "media_attachments": [{
                    "type": "image",
                    "url": "https://files.mastodon.social/media_attachments/files/test/original.jpg",
                    "description": "A test image",
                    "meta": { "original": { "width": 2400, "height": 1600 } }
                }]
            }]),
        )
        .with(
            "files.mastodon.social/*",
            client::response().header("content-type", "image/png").body(image),
        );

    let run = queued_import(PhotoSource::Mastodon, Some("ccbysa")).await?;
    ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;

    let photo = Photo::first_where(Photo::source_id.eq("117720437201427455-0"))
        .await?
        .expect("the Mastodon photo should be stored");

    assert_eq!(photo.source, PhotoSource::Mastodon);
    assert_eq!(photo.author, "Test Photographer");
    assert_eq!(photo.license, "CC BY-SA");
    assert_eq!(photo.title, "A test image");
    assert_eq!(photo.description.as_deref(), Some("A test photograph."));
    assert_eq!(
        photo.source_url.as_deref(),
        Some("https://mastodon.social/@tester/117720437201427455")
    );
    assert_eq!(photo.tags().count().await?, 3);

    Ok(())
}
