use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::PhotoSource;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ImportStatus {
    Queued,
    Running,
    Completed,
    Failed,
}

#[model]
pub struct ImportRun {
    pub id: i64,
    pub source: PhotoSource,
    #[column("query")]
    #[serde(rename = "query")]
    pub search_query: Option<String>,
    pub requested_count: i32,
    #[default]
    pub imported_count: i32,
    #[default]
    pub skipped_count: i32,
    #[default]
    pub failed_count: i32,
    pub status: ImportStatus,
    pub error: Option<String>,
    pub started_at: Option<Timestamp>,
    pub finished_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(ImportRun)]
pub struct ImportRunFactory;

impl ImportRunFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ImportRun> {
        create!(ImportRun {
            source: PhotoSource::Picsum,
            search_query: None::<String>,
            requested_count: fake.number(12..60_i32),
            status: ImportStatus::Queued,
            error: None::<String>,
            started_at: None::<Timestamp>,
            finished_at: None::<Timestamp>,
        })
    }
}
