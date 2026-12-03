use image::DynamicImage;
use laravel::console::{Console, command};
use laravel::storage::Disk;

use crate::models::Photo;
use crate::services::images::{self, ProcessedFile};
use crate::services::storage as gallery_storage;

const BATCH_SIZE: usize = 12;

/// Generate responsive WebP variants for photos that were imported before WebP support.
#[command("gallery:images:optimize")]
pub async fn optimize(
    /// Regenerate the WebP variants even when they already exist.
    #[arg(long)]
    force: bool,
    /// Only generate the 480px thumbnail variant.
    #[arg(long)]
    thumbs_only: bool,
    /// Process at most this many photos (0 processes every photo).
    #[arg(long, default_value_t = 0)]
    limit: usize,
    console: &mut Console,
) -> laravel::Result<()> {
    let disk = gallery_storage::disk()?;
    let photos = Photo::query()
        .order_by(Photo::featured.desc())
        .order_by(Photo::created_at.desc())
        .order_by(Photo::id.desc())
        .get()
        .await?;
    let total = if limit == 0 {
        photos.len()
    } else {
        photos.len().min(limit)
    };

    if thumbs_only {
        return optimize_thumbs(&disk, photos.into_iter().take(total).collect(), force, console).await;
    }

    let mut optimized = 0;
    let mut skipped = 0;
    let mut missing = 0;

    for batch in photos.into_iter().take(total).collect::<Vec<_>>().chunks(BATCH_SIZE) {
        let mut jobs = Vec::with_capacity(batch.len());

        for photo in batch {
            let base = &photo.storage_path;

            if !force && has_webp(&disk, base).await? {
                skipped += 1;
                continue;
            }

            let Some((thumb, medium, large)) = load_sources(&disk, base).await? else {
                missing += 1;
                console.warn(format!("Skipping {base}: one or more JPEG variants are missing."));
                continue;
            };

            let base = base.clone();
            jobs.push((
                base.clone(),
                tokio::task::spawn_blocking(move || encode(&base, thumb, medium, large)),
            ));
        }

        for (base, job) in jobs {
            let files = job
                .await
                .map_err(|error| laravel::Error::msg(format!("the image worker failed: {error}")))??;

            for file in files {
                disk.put(&format!("{base}/{}", file.name), file.bytes.as_slice())
                    .await?;
            }

            optimized += 1;

            if optimized % 25 == 0 {
                console.info(format!("Optimized {optimized} of {total} photographs."));
            }
        }
    }

    console.success(format!(
        "Generated WebP variants for {optimized} photograph(s); skipped {skipped} already optimized and {missing} with missing sources."
    ));

    Ok(())
}

fn encode(base: &str, thumb: Vec<u8>, medium: Vec<u8>, large: Vec<u8>) -> laravel::Result<Vec<ProcessedFile>> {
    let thumb = decode(base, "thumb.jpg", &thumb)?;
    let medium = decode(base, "medium.jpg", &medium)?;
    let large = decode(base, "large.jpg", &large)?;

    images::webp_files(&thumb, &medium, &large)
}

fn decode(base: &str, name: &str, bytes: &[u8]) -> laravel::Result<DynamicImage> {
    image::load_from_memory(bytes)
        .map_err(|error| laravel::Error::msg(format!("{base}/{name} could not be decoded: {error}")))
}

async fn has_webp(disk: &Disk, base: &str) -> laravel::Result<bool> {
    for file in [
        "thumb-360.webp",
        "thumb-480.webp",
        "thumb-720.webp",
        "medium-720.webp",
        "medium-1400.webp",
        "large-1600.webp",
        "large-2400.webp",
    ] {
        if !disk.exists(&format!("{base}/{file}")).await? {
            return Ok(false);
        }
    }

    Ok(true)
}

async fn optimize_thumbs(disk: &Disk, photos: Vec<Photo>, force: bool, console: &mut Console) -> laravel::Result<()> {
    let mut optimized = 0;
    let mut skipped = 0;

    for batch in photos.chunks(BATCH_SIZE) {
        let mut jobs = Vec::with_capacity(batch.len());

        for photo in batch {
            let base = &photo.storage_path;

            if !force && disk.exists(&format!("{base}/thumb-480.webp")).await? {
                skipped += 1;
                continue;
            }

            let path = format!("{base}/thumb.jpg");
            let bytes = disk.get(&path).await?.to_vec();
            let base = base.clone();

            jobs.push((
                base.clone(),
                tokio::task::spawn_blocking(move || -> laravel::Result<Vec<ProcessedFile>> {
                    let thumb = decode(&base, "thumb.jpg", &bytes)?;

                    Ok(vec![images::thumb_mid_file(&thumb)?])
                }),
            ));
        }

        for (base, job) in jobs {
            let files = job
                .await
                .map_err(|error| laravel::Error::msg(format!("the image worker failed: {error}")))??;

            for file in files {
                disk.put(&format!("{base}/{}", file.name), file.bytes.as_slice())
                    .await?;
            }

            optimized += 1;

            if optimized % 100 == 0 {
                console.info(format!("Generated {optimized} mid-size thumbnails."));
            }
        }
    }

    console.success(format!(
        "Generated the 480px thumbnail for {optimized} photograph(s); skipped {skipped} that already had one."
    ));

    Ok(())
}

async fn load_sources(disk: &Disk, base: &str) -> laravel::Result<Option<(Vec<u8>, Vec<u8>, Vec<u8>)>> {
    let thumb = format!("{base}/thumb.jpg");
    let medium = format!("{base}/medium.jpg");
    let large = format!("{base}/large.jpg");

    if !disk.exists(&thumb).await? || !disk.exists(&medium).await? || !disk.exists(&large).await? {
        return Ok(None);
    }

    let (thumb, medium, large) = tokio::join!(disk.get(&thumb), disk.get(&medium), disk.get(&large));

    Ok(Some((thumb?.to_vec(), medium?.to_vec(), large?.to_vec())))
}
