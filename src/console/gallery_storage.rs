use laravel::console::{Console, command};
use laravel::storage;

use crate::config::GalleryStorage;
use crate::models::Photo;
use crate::services::storage as gallery_storage;

/// Copy existing local gallery files to the configured gallery disk.
#[command("gallery:storage:sync")]
pub async fn sync(console: &mut Console) -> laravel::Result<()> {
    let target_name = laravel::config().section::<GalleryStorage>().disk.clone();

    if target_name == "public" {
        console.info("Gallery images already live on the public disk.");

        return Ok(());
    }

    let source = storage::disk("public")?;
    let target = gallery_storage::disk()?;
    let mut copied = 0;

    for photo in Photo::query().get().await? {
        for file in ["thumb.jpg", "medium.jpg", "large.jpg"] {
            copied += copy_if_present(&source, &target, &photo.storage_path, file).await?;
        }

        let original = format!("original.{}", photo.original_extension);
        copied += copy_if_present(&source, &target, &photo.storage_path, &original).await?;
    }

    console.success(format!("Copied {copied} files to the `{target_name}` gallery disk."));

    Ok(())
}

async fn copy_if_present(
    source: &laravel::storage::Disk,
    target: &laravel::storage::Disk,
    base: &str,
    file: &str,
) -> laravel::Result<u64> {
    let path = format!("{base}/{file}");

    if source.exists(&path).await? {
        source.copy_to_disk(target, &path).await?;

        return Ok(1);
    }

    Ok(0)
}
