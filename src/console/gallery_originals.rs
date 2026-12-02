use laravel::console::{Console, command};

use crate::config::GalleryStorage;
use crate::models::{Photo, PhotoOwnership};
use crate::services::storage as gallery_storage;

/// Copy owned member originals from the gallery disk to the private originals disk.
#[command("gallery:originals:sync")]
pub async fn sync(console: &mut Console) -> laravel::Result<()> {
    let config = laravel::config();
    let gallery = config.section::<GalleryStorage>();

    if gallery.disk == gallery.originals_disk {
        console.info("The gallery and originals disks are the same; nothing to move.");

        return Ok(());
    }

    let source = gallery_storage::disk()?;
    let target = gallery_storage::originals_disk()?;
    let mut moved = 0;

    for photo in Photo::query().get().await? {
        let owned = PhotoOwnership::query()
            .filter(PhotoOwnership::photo_id.eq(photo.id))
            .exists()
            .await?;

        if !owned {
            continue;
        }

        let path = format!("{}/original.{}", photo.storage_path, photo.original_extension);

        if !source.exists(&path).await? {
            continue;
        }

        if !target.exists(&path).await? {
            source.copy_to_disk(&target, &path).await?;
        }

        source.delete(&path).await?;
        moved += 1;
    }

    console.success(format!(
        "Moved {moved} owned original(s) to the private `{}` disk.",
        gallery.originals_disk
    ));

    Ok(())
}
