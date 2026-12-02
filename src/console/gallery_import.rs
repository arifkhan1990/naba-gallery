use laravel::console::{Console, command};
use laravel::model::create;

use crate::jobs::ImportPhotos;
use crate::models::{ImportRun, ImportStatus, PhotoSource};

/// Import photographs from a supported online source.
#[command("gallery:import")]
pub async fn import(
    /// The source to import from: `picsum`, `openverse`, `wikimedia`, `cleveland`, `met`, or `nasa`.
    #[arg(long, default_value = "picsum")]
    source: String,
    /// An optional search query; each source has a default subject.
    #[arg(long)]
    query: Option<String>,
    /// How many photographs to import (1-200).
    #[arg(long, default_value_t = 24)]
    count: i32,
    console: &mut Console,
) -> laravel::Result<()> {
    let source = PhotoSource::from_slug(&source).ok_or_else(|| {
        laravel::Error::msg(format!(
            "the source must be one of: {}",
            PhotoSource::ALL.map(PhotoSource::slug).join(", ")
        ))
    })?;

    if !(1..=200).contains(&count) {
        return Err(laravel::Error::msg("the count must be between 1 and 200"));
    }

    console.info(format!("Importing {count} photographs from {}.", source.label()));

    let run = create!(ImportRun {
        source,
        search_query: query.clone(),
        requested_count: count,
        status: ImportStatus::Queued,
        error: None::<String>,
        started_at: None,
        finished_at: None,
    })
    .await?;

    ImportPhotos { import_run_id: run.id }.dispatch_sync().await?;

    let run = ImportRun::find_or_fail(run.id).await?;

    match run.status {
        ImportStatus::Failed => {
            console.error(format!(
                "Import failed: {}",
                run.error.unwrap_or_else(|| "no photographs were imported".to_owned())
            ));
        }
        _ => {
            console.success(format!(
                "Imported {} · skipped {} · failed {}.",
                run.imported_count, run.skipped_count, run.failed_count
            ));
        }
    }

    Ok(())
}
