mod auctions_settle;
mod gallery_dedupe;
mod gallery_images;
mod gallery_import;
mod gallery_originals;
mod gallery_storage;
mod gallery_sync;
mod inspire;
mod merch_seed;

use laravel::config::Config;
use laravel::schedule::{self, Schedule};

use crate::config::GalleryAutomation;
use crate::jobs::{SettleAuctions, SyncGallery};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule, config: &Config) {
    schedule.command("inspire").hourly();
    schedule.job(SettleAuctions).every_minute().on_one_runner();

    let gallery = config.section::<GalleryAutomation>();

    if gallery.auto_import_enabled() {
        schedule.job(SyncGallery).every_thirty_minutes().on_one_runner();
    }
}
