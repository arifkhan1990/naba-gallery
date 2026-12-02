use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::actions;
use crate::models::{ImportRun, ImportStatus};
use crate::services::gallery;

const PER_PAGE: u32 = 20;

#[derive(Queueable)]
pub struct ImportPhotos {
    pub import_run_id: i64,
}

#[job(timeout = 20.minutes())]
impl ImportPhotos {
    async fn handle(self) -> laravel::Result<()> {
        let mut run = ImportRun::find_or_fail(self.import_run_id).await?;

        if matches!(run.status, ImportStatus::Completed | ImportStatus::Failed) {
            return Ok(());
        }

        update!(run {
            status: ImportStatus::Running,
            started_at: Some(laravel::now()),
            error: None::<String>,
        })
        .await?;

        let requested = run.requested_count.max(1);
        let consumed = consumed_before(&run).await?;
        let mut page = (consumed / i64::from(PER_PAGE)) as u32 + 1;
        let mut skip = (consumed % i64::from(PER_PAGE)) as usize;
        let pages = (requested + PER_PAGE as i32 - 1) / PER_PAGE as i32;
        let mut remaining_pages = pages + 1;

        let mut imported = 0;
        let mut skipped = 0;
        let mut failed = 0;
        let mut first_error: Option<String> = None;

        'pages: while remaining_pages > 0 && imported + skipped + failed < requested {
            let photos = match gallery::fetch(run.source, run.search_query.as_deref(), page, PER_PAGE).await {
                Ok(photos) => photos,
                Err(error) => {
                    first_error = Some(error.to_string());
                    break;
                }
            };

            if photos.is_empty() {
                break;
            }

            remaining_pages -= 1;
            let offset = std::mem::take(&mut skip);

            let mut throttled = false;

            for photo in photos.into_iter().skip(offset) {
                if imported + skipped + failed >= requested {
                    break;
                }

                match actions::photos::import_remote(photo, Some(run.id), run.search_query.as_deref()).await {
                    Ok(actions::photos::ImportOutcome::Imported) => imported += 1,
                    Ok(actions::photos::ImportOutcome::Skipped) => skipped += 1,
                    Err(error) => {
                        let message = error.to_string();

                        failed += 1;
                        throttled = message.contains("429 Too Many Requests");

                        if first_error.is_none() {
                            first_error = Some(message);
                        }

                        tracing::warn!(run = run.id, %error, "photo import failed");
                    }
                }

                update!(run {
                    imported_count: imported,
                    skipped_count: skipped,
                    failed_count: failed,
                })
                .await?;
            }

            // The host is throttling this client; stop instead of failing every remaining
            // result in the batch.
            if throttled {
                break 'pages;
            }

            page += 1;
        }

        let status = if imported == 0 && (failed > 0 || first_error.is_some()) {
            ImportStatus::Failed
        } else {
            ImportStatus::Completed
        };

        update!(run {
            status,
            finished_at: Some(laravel::now()),
            error: first_error,
        })
        .await
    }
}

/// How many results earlier runs for the same source and subject already consumed.
///
/// The cursor counts every handled result, not the requested count, so a run that asks for
/// fewer photographs than one page still moves the next run forward instead of re-reading
/// the same page and importing nothing.
async fn consumed_before(run: &ImportRun) -> laravel::Result<i64> {
    let previous = ImportRun::query()
        .filter(ImportRun::source.eq(run.source))
        .filter(ImportRun::search_query.eq(run.search_query.clone()))
        .filter(ImportRun::id.ne(run.id))
        .get()
        .await?;

    Ok(previous
        .iter()
        .map(|run| i64::from(run.imported_count) + i64::from(run.skipped_count) + i64::from(run.failed_count))
        .sum())
}
