use laravel::cache;
use laravel::model::create;
use laravel::queue::{Queueable, job};
use laravel::time::ToSpan;

use crate::config::{GalleryAutomation, GallerySources};
use crate::jobs::ImportPhotos;
use crate::models::{ImportRun, ImportStatus, Photo, PhotoSource};

#[derive(Queueable)]
pub struct SyncGallery;

#[job(timeout = 45.minutes())]
impl SyncGallery {
    async fn handle(self) -> laravel::Result<()> {
        cache::lock("gallery:sync", 1.hour())?.get(sync).await?;

        Ok(())
    }
}

/// Import one batch; the caller holds the `gallery:sync` lock so runs never stack up.
async fn sync() -> laravel::Result<()> {
    let config = laravel::config();
    let settings = config.section::<GalleryAutomation>();

    if !settings.auto_import_enabled() {
        return Ok(());
    }

    let stored = Photo::query().count().await?;
    let remaining = settings.max_photos - stored as i64;

    if remaining <= 0 {
        return Ok(());
    }

    let total = settings.auto_import_count.clamp(1, 200).min(remaining as i32);
    let source_settings = config.section::<GallerySources>();
    let sources = settings
        .sources()
        .into_iter()
        .filter(|source| source_settings.is_configured(*source))
        .collect::<Vec<_>>();
    let counts = distribute(total, sources.len());

    for (source, count) in sources.into_iter().zip(counts) {
        if count == 0 {
            continue;
        }

        let query = next_query(source, settings).await?;

        if let Err(error) = import(source, query, count).await {
            tracing::warn!(source = source.slug(), %error, "gallery source import failed");
        }
    }

    Ok(())
}

/// Pick the least-requested subject so the pool rotates instead of exhausting one search.
async fn next_query(source: PhotoSource, settings: &GalleryAutomation) -> laravel::Result<Option<String>> {
    if !source.is_searchable() {
        return Ok(None);
    }

    if let Some(query) = settings.query_override() {
        return Ok(Some(query));
    }

    let queries = settings.queries_for(source);

    if queries.is_empty() {
        return Ok(source.default_query().map(str::to_owned));
    }

    let previous = ImportRun::query().filter(ImportRun::source.eq(source)).get().await?;

    let used = |query: &str| -> i64 {
        previous
            .iter()
            .filter(|run| run.search_query.as_deref() == Some(query))
            .map(|run| i64::from(run.requested_count))
            .sum()
    };

    Ok(queries.into_iter().min_by_key(|query| used(query)))
}

fn distribute(total: i32, sources: usize) -> Vec<i32> {
    if sources == 0 {
        return Vec::new();
    }

    let base = total / sources as i32;
    let extra = (total % sources as i32) as usize;

    (0..sources).map(|index| base + i32::from(index < extra)).collect()
}

async fn import(source: PhotoSource, query: Option<String>, count: i32) -> laravel::Result<()> {
    let run = create!(ImportRun {
        source,
        search_query: query,
        requested_count: count.clamp(1, 200),
        status: ImportStatus::Queued,
        error: None::<String>,
        started_at: None,
        finished_at: None,
    })
    .await?;

    ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;

    Ok(())
}
