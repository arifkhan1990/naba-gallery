use laravel::http::client;
use laravel::model::create;
use laravel::prelude::*;

use crate::config::GalleryQuality;
use crate::models::{Photo, Tag};
use crate::services::gallery::RemotePhoto;
use crate::services::{images, storage as gallery_storage};

pub enum ImportOutcome {
    Imported,
    Skipped,
}

pub async fn import_remote(
    photo: RemotePhoto,
    import_run_id: Option<i64>,
    subject: Option<&str>,
) -> laravel::Result<ImportOutcome> {
    let duplicate = Photo::query()
        .filter(Photo::source.eq(photo.source) & Photo::source_id.eq(&photo.source_id))
        .exists()
        .await?;

    if duplicate {
        return Ok(ImportOutcome::Skipped);
    }

    let response = client::get(&photo.download_url)
        .header("user-agent", "NabaGallery/1.0")
        .timeout(90.seconds())
        .retry(2, 2.seconds())
        .ensure_successful()
        .await?;

    let bytes = response.bytes().to_vec();

    if bytes.is_empty() {
        return Err(laravel::Error::msg("the remote image was empty"));
    }

    if bytes.len() > 30 * 1024 * 1024 {
        return Err(laravel::Error::msg("the remote image is larger than 30 MiB"));
    }

    let checksum = images::checksum(&bytes);

    if Photo::query().filter(Photo::checksum.eq(&checksum)).exists().await? {
        return Ok(ImportOutcome::Skipped);
    }

    let processed = images::process(&bytes)?;
    let config = laravel::config();
    let quality = config.section::<GalleryQuality>();

    if quality.min_longest_side > 0 && processed.width.max(processed.height) < quality.min_longest_side {
        return Ok(ImportOutcome::Skipped);
    }

    let base = format!("photos/{}/{}", &checksum[..2], checksum);
    let original = format!("{base}/original.{}", processed.original_extension);
    let disk = gallery_storage::disk()?;

    disk.put(&original, bytes.as_slice()).await?;
    disk.put(&format!("{base}/thumb.jpg"), processed.thumb.as_slice())
        .await?;
    disk.put(&format!("{base}/medium.jpg"), processed.medium.as_slice())
        .await?;
    disk.put(&format!("{base}/large.jpg"), processed.large.as_slice())
        .await?;

    let slug = unique_slug(&photo.title, &photo.source_id).await?;
    let featured = Photo::query().filter(Photo::featured.eq(true)).count().await? < 3;

    let stored = create!(Photo {
        slug,
        title: &photo.title,
        description: photo.description.clone(),
        source: photo.source,
        source_id: &photo.source_id,
        source_url: photo.source_url.clone(),
        author: &photo.author,
        author_url: photo.author_url.clone(),
        license: &photo.license,
        license_url: photo.license_url.clone(),
        storage_path: base,
        original_extension: processed.original_extension,
        width: processed.width,
        height: processed.height,
        orientation: processed.orientation,
        color: processed.color,
        dominant_color: processed.dominant_color,
        placeholder: processed.placeholder,
        checksum,
        featured,
        import_run_id,
    })
    .await?;

    let mut tag_names = photo.tags.clone();

    if let Some(subject) = subject.map(str::trim).filter(|subject| !subject.is_empty()) {
        tag_names.push(subject.to_owned());
    }

    let tag_ids = resolve_tags(&tag_names).await?;

    if !tag_ids.is_empty() {
        stored.tags().attach(&tag_ids).await?;
    }

    Ok(ImportOutcome::Imported)
}

pub async fn sync_tags(photo: &Photo, names: &[String]) -> laravel::Result<()> {
    let tag_ids = resolve_tags(names).await?;

    photo.tags().sync(&tag_ids).await?;

    Ok(())
}

pub async fn delete_photo(photo: Photo) -> laravel::Result<()> {
    let disk = gallery_storage::disk()?;

    disk.delete_directory(&photo.storage_path).await?;

    if let Ok(originals) = gallery_storage::originals_disk() {
        let _ = originals.delete_directory(&photo.storage_path).await;
    }

    photo.delete().await
}

pub async fn increment_views(photo: &Photo) -> laravel::Result<()> {
    laravel::db::table("photos")
        .filter(laravel::db::col("id").eq(photo.id))
        .increment("views_count", 1)
        .await?;

    Ok(())
}

pub async fn increment_downloads(photo: &Photo) -> laravel::Result<()> {
    laravel::db::table("photos")
        .filter(laravel::db::col("id").eq(photo.id))
        .increment("downloads_count", 1)
        .await?;

    Ok(())
}

pub(crate) async fn resolve_tags(names: &[String]) -> laravel::Result<Vec<i64>> {
    let mut ids = Vec::new();

    for name in names {
        let name = name.trim();

        if name.is_empty() {
            continue;
        }

        let slug = name.slug();

        if slug.is_empty() {
            continue;
        }

        let tag = Tag::first_or_create(Tag::slug.eq(&slug), create!(Tag { name, slug: &slug })).await?;

        if !ids.contains(&tag.id) {
            ids.push(tag.id);
        }
    }

    Ok(ids)
}

pub(crate) async fn unique_slug(title: &str, source_id: &str) -> laravel::Result<String> {
    let title = title.slug();
    let title = if title.is_empty() { "photo".to_owned() } else { title };
    let suffix = source_id.slug();
    let base = format!("{}-{}", trim_slug(&title, 70), trim_slug(&suffix, 16));
    let mut candidate = base.clone();
    let mut attempt = 2;

    while Photo::query().filter(Photo::slug.eq(&candidate)).exists().await? {
        candidate = format!("{base}-{attempt}");
        attempt += 1;
    }

    Ok(candidate)
}

fn trim_slug(value: &str, maximum: usize) -> String {
    value
        .chars()
        .take(maximum)
        .collect::<String>()
        .trim_matches('-')
        .to_owned()
}
