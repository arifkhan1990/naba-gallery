use laravel::db;
use laravel::model::create;

use crate::actions::{ownership, photos as photo_actions};
use crate::config::GalleryQuality;
use crate::models::{Photo, PhotoSource, User};
use crate::services::{images, storage as gallery_storage};

pub struct NewUpload<'a> {
    pub user: &'a User,
    pub bytes: &'a [u8],
    pub title: &'a str,
    pub description: Option<String>,
    pub tags: Vec<String>,
}

pub async fn store(payload: NewUpload<'_>) -> laravel::Result<Photo> {
    let NewUpload {
        user,
        bytes,
        title,
        description,
        tags,
    } = payload;

    if bytes.is_empty() {
        return Err(invalid("photo", "The uploaded file was empty."));
    }

    if bytes.len() > 30 * 1024 * 1024 {
        return Err(invalid("photo", "The photograph must be smaller than 30 MiB."));
    }

    let checksum = images::checksum(bytes);

    if Photo::query().filter(Photo::checksum.eq(&checksum)).exists().await? {
        return Err(invalid("photo", "This exact photograph is already in the archive."));
    }

    let processed = images::process(bytes)?;
    let config = laravel::config();
    let quality = config.section::<GalleryQuality>();
    let merch = config.section::<crate::config::Merch>();

    if quality.min_upload_longest_side > 0 && processed.width.max(processed.height) < quality.min_upload_longest_side {
        return Err(invalid(
            "photo",
            format!(
                "This photograph is {} × {} pixels. Upload one whose longest side is at least {} pixels.",
                processed.width, processed.height, quality.min_upload_longest_side
            ),
        ));
    }

    let base = format!("photos/{}/{}", &checksum[..2], checksum);
    let disk = gallery_storage::disk()?;
    let originals = gallery_storage::originals_disk()?;
    let source_id = laravel::str::uuid().to_string();

    let stored = db::transaction(async |_| {
        photo_actions::lock_photo_creation().await?;

        if Photo::query().filter(Photo::checksum.eq(&checksum)).exists().await? {
            return Ok(None);
        }

        if photo_actions::exists_visual_duplicate(processed.visual()).await? {
            return Ok(None);
        }

        let original = format!("{base}/original.{}", processed.original_extension);

        originals.put(&original, bytes).await?;

        for file in &processed.files {
            disk.put(&format!("{base}/{}", file.name), file.bytes.as_slice())
                .await?;
        }

        let slug = photo_actions::unique_slug(title, &source_id).await?;

        let stored = create!(Photo {
            slug,
            title,
            description,
            source: PhotoSource::Upload,
            source_id: &source_id,
            source_url: None::<String>,
            author: &user.name,
            author_url: None::<String>,
            license: "All rights reserved",
            license_url: None::<String>,
            storage_path: base,
            original_extension: processed.original_extension,
            width: processed.width,
            height: processed.height,
            orientation: processed.orientation,
            color: processed.color,
            dominant_color: processed.dominant_color,
            placeholder: processed.placeholder,
            checksum,
            perceptual_hash: Some(processed.perceptual_hash),
            difference_hash: Some(processed.difference_hash),
            image_signature: Some(processed.image_signature),
            featured: false,
            merch_enabled: false,
            merch_royalty_percent: merch.royalty_percent(),
            merch_note: None::<String>,
            import_run_id: None::<i64>,
            uploaded_by_id: Some(user.id),
        })
        .await?;

        Ok(Some(stored))
    })
    .await?;

    let Some(stored) = stored else {
        return Err(invalid("photo", "This photograph is already in the archive."));
    };

    let tag_ids = photo_actions::resolve_tags(&tags).await?;

    if !tag_ids.is_empty() {
        stored.tags().attach(&tag_ids).await?;
    }

    ownership::grant_upload(&stored, user).await?;

    Ok(stored)
}

fn invalid(field: &str, message: impl Into<String>) -> laravel::Error {
    laravel::validation::InvalidInput::new().with(field, message).into()
}
