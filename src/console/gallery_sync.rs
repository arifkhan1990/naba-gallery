use laravel::console::{Console, command};

use crate::jobs::SyncGallery;

/// Run the configured automatic gallery import once.
#[command("gallery:sync")]
pub async fn sync(console: &mut Console) -> laravel::Result<()> {
    SyncGallery.dispatch_sync().await?;
    console.success("Gallery sync completed.");
    Ok(())
}
