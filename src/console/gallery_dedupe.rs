use std::collections::HashSet;

use laravel::console::{Console, command};
use laravel::db::{self, col, values};
use laravel::storage::Disk;

use crate::actions::photos as photo_actions;
use crate::models::Photo;
use crate::services::{images, storage as gallery_storage};

/// Backfill visual fingerprints and remove duplicate photographs, keeping the best copy.
#[command("gallery:images:dedupe")]
pub async fn dedupe(
    /// Report duplicates without deleting anything.
    #[arg(long)]
    dry_run: bool,
    /// Recompute every fingerprint instead of only filling missing ones.
    #[arg(long)]
    refresh: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let disk = gallery_storage::disk()?;
    let photos = Photo::query().order_by(Photo::id.asc()).get().await?;
    let total = photos.len();
    let mut fingerprinted = 0;
    let mut missing = 0;

    for photo in &photos {
        if !refresh
            && photo.perceptual_hash.is_some()
            && photo.difference_hash.is_some()
            && photo.image_signature.is_some()
        {
            continue;
        }

        let Some(bytes) = read_source(&disk, &photo.storage_path).await? else {
            missing += 1;
            console.warn(format!("Skipping {}: no source image was found.", photo.storage_path));
            continue;
        };

        let fingerprint = tokio::task::spawn_blocking(move || images::fingerprint_from_bytes(&bytes))
            .await
            .map_err(|error| laravel::Error::msg(format!("the image worker failed: {error}")))??;

        db::table("photos")
            .filter(col("id").eq(photo.id))
            .update(values! {
                perceptual_hash: fingerprint.perceptual_hash,
                difference_hash: fingerprint.difference_hash,
                image_signature: fingerprint.signature,
            })
            .await?;

        fingerprinted += 1;

        if fingerprinted % 100 == 0 {
            console.info(format!("Fingerprinted {fingerprinted} of {total} photographs."));
        }
    }

    let photos = Photo::query().order_by(Photo::id.asc()).get().await?;
    let referenced = referenced_photo_ids().await?;
    let mut ordered = photos.iter().collect::<Vec<_>>();

    ordered.sort_by(|left, right| {
        keeper_rank(right, &referenced)
            .cmp(&keeper_rank(left, &referenced))
            .then(left.id.cmp(&right.id))
    });

    let mut keepers: Vec<&Photo> = Vec::new();
    let mut duplicates: Vec<(&Photo, &Photo)> = Vec::new();

    for photo in ordered {
        let Some(visual) = photo_actions::visual_fingerprint(photo) else {
            keepers.push(photo);
            continue;
        };

        let keeper = keepers.iter().find(|candidate| {
            photo_actions::visual_fingerprint(candidate).is_some_and(|other| visual.is_duplicate_of(&other))
        });

        if let Some(keeper) = keeper {
            duplicates.push((keeper, photo));
        } else {
            keepers.push(photo);
        }
    }

    if duplicates.is_empty() {
        console.success(format!(
            "Scanned {total} photograph(s) and found no duplicates (fingerprinted {fingerprinted}, missing sources {missing})."
        ));

        return Ok(());
    }

    let removable = duplicates
        .iter()
        .filter(|(_, duplicate)| !referenced.contains(&duplicate.id))
        .count();

    if dry_run {
        for (keeper, duplicate) in &duplicates {
            if referenced.contains(&duplicate.id) {
                console.warn(format!(
                    "Would keep #{} \"{}\" because it has activity; it duplicates #{}.",
                    duplicate.id, duplicate.title, keeper.id
                ));
            } else {
                console.info(format!(
                    "Would remove #{} \"{}\" ({}) as a duplicate of #{} \"{}\".",
                    duplicate.id,
                    duplicate.title,
                    duplicate.source.label(),
                    keeper.id,
                    keeper.title
                ));
            }
        }

        console.success(format!(
            "Found {removable} removable duplicate(s) among {total} photograph(s); nothing was deleted."
        ));

        return Ok(());
    }

    let mut removed = 0;
    let mut protected = 0;
    let mut failed = 0;

    for (keeper, duplicate) in &duplicates {
        if referenced.contains(&duplicate.id) {
            protected += 1;
            console.warn(format!(
                "Keeping #{} \"{}\" because it has activity; it duplicates #{}.",
                duplicate.id, duplicate.title, keeper.id
            ));
            continue;
        }

        match photo_actions::delete_photo((*duplicate).clone()).await {
            Ok(()) => {
                removed += 1;
                console.info(format!(
                    "Removed #{} \"{}\" as a duplicate of #{} \"{}\".",
                    duplicate.id, duplicate.title, keeper.id, keeper.title
                ));
            }
            Err(error) => {
                failed += 1;
                console.error(format!("Could not remove #{}: {error}", duplicate.id));
            }
        }
    }

    console.success(format!(
        "Removed {removed} duplicate(s) among {total} photograph(s); {protected} with activity were kept and {failed} failed."
    ));

    Ok(())
}

async fn read_source(disk: &Disk, base: &str) -> laravel::Result<Option<Vec<u8>>> {
    for name in ["medium.jpg", "large.jpg", "thumb.jpg"] {
        let path = format!("{base}/{name}");

        if disk.exists(&path).await? {
            return Ok(Some(disk.get(&path).await?.to_vec()));
        }
    }

    Ok(None)
}

async fn referenced_photo_ids() -> laravel::Result<HashSet<i64>> {
    let mut ids = HashSet::new();

    for table in [
        "photo_ownerships",
        "auctions",
        "exhibition_items",
        "favorites",
        "collection_photo",
    ] {
        let photo_ids: Vec<i64> = db::table(table).pluck("photo_id").await?;
        ids.extend(photo_ids);
    }

    let cover_ids: Vec<i64> = db::table("exhibitions")
        .filter(col("cover_photo_id").is_not_null())
        .pluck("cover_photo_id")
        .await?;
    ids.extend(cover_ids);

    Ok(ids)
}

fn keeper_rank(photo: &Photo, referenced: &HashSet<i64>) -> (u8, u8, u8, u64) {
    (
        u8::from(photo.source.is_member_upload()),
        u8::from(referenced.contains(&photo.id)),
        u8::from(photo.featured),
        u64::from(photo.width.max(1) as u32) * u64::from(photo.height.max(1) as u32),
    )
}
