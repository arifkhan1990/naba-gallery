use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::config::GallerySources;
use crate::jobs::ImportPhotos;
use crate::models::{ImportRun, ImportStatus, Photo, PhotoSource};

#[derive(Serialize)]
struct SourceOption {
    value: PhotoSource,
    label: &'static str,
    url: &'static str,
    searchable: bool,
    configured: bool,
}

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("Imports"));

    let imports = ImportRun::query()
        .order_by(ImportRun::created_at.desc())
        .paginate(15)
        .await?;
    let config = laravel::config();
    let source_settings = config.section::<GallerySources>();
    let sources = PhotoSource::ALL.map(|source| SourceOption {
        value: source,
        label: source.label(),
        url: source.homepage(),
        searchable: source.is_searchable(),
        configured: source_settings.is_configured(source),
    });

    Ok(inertia::render("Admin/Imports/Index", props! { imports, sources }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewImport {
    #[validate(required)]
    pub source: String,
    #[validate(max_length(100))]
    pub query: Option<String>,
    #[validate(required, min_value(1), max_value(200))]
    pub requested_count: i32,
}

pub async fn store(Valid(input): Valid<NewImport>) -> laravel::Result<Redirect> {
    let Some(source) = PhotoSource::from_slug(&input.source) else {
        invalid!(source => "Choose one of the available sources.");
    };

    if source.is_member_upload() {
        invalid!(source => "Member uploads cannot be imported.");
    }

    let run = create!(ImportRun {
        source,
        search_query: input.query.clone(),
        requested_count: input.requested_count,
        status: ImportStatus::Queued,
        error: None::<String>,
        started_at: None,
        finished_at: None,
    })
    .await?;

    ImportPhotos { import_run_id: run.id }.dispatch().await?;

    inertia::flash("toast", "Import queued.")?;

    Ok(Redirect::to(format!("/admin/imports/{}", run.id)))
}

pub async fn show(import_run: ImportRun) -> laravel::Result<Page> {
    head::merge(Head::new().title("Import detail"));

    let photos = Photo::query()
        .filter(Photo::import_run_id.eq(import_run.id))
        .latest(Photo::created_at)
        .limit(12)
        .get()
        .await?;

    Ok(inertia::render("Admin/Imports/Show", props! { import_run, photos }))
}
