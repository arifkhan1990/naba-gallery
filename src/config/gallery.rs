use laravel::config::Section;

use crate::models::PhotoSource;

#[derive(Debug, Clone, Section)]
pub struct GalleryStorage {
    /// The disk that holds gallery images (`public`, `s3`, or a custom disk).
    #[env("GALLERY_DISK", default = "public")]
    pub disk: String,
    /// An optional CDN base URL, such as `https://images.example.com`.
    #[env("GALLERY_CDN_URL")]
    pub cdn_url: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct GalleryAutomation {
    #[env("GALLERY_AUTO_IMPORT", default = "true")]
    pub auto_import: String,
    /// How many photographs each scheduled run consumes across all sources.
    #[env("GALLERY_AUTO_IMPORT_COUNT", default = 40)]
    pub auto_import_count: i32,
    /// The total photograph count the automatic import stops at.
    #[env("GALLERY_MAX_PHOTOS", default = 2500)]
    pub max_photos: i64,
    /// Comma-separated sources used by the scheduled import.
    #[env(
        "GALLERY_SYNC_SOURCES",
        default = "picsum,openverse,wikimedia,cleveland,met,nasa"
    )]
    pub sync_sources: String,
    /// Comma-separated search subjects the scheduled import rotates through.
    #[env(
        "GALLERY_SYNC_QUERIES",
        default = "landscape,mountain,forest,ocean,desert,city,architecture,portrait,street,wildlife,flowers,snow,waterfall,lake,sunset,valley,coast,autumn,night,river"
    )]
    pub sync_queries: String,
    /// Replaces the rotated search subjects with one fixed subject.
    #[env("GALLERY_SYNC_QUERY")]
    pub sync_query: Option<String>,
}

impl GalleryAutomation {
    pub fn auto_import_enabled(&self) -> bool {
        matches!(
            self.auto_import.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    }

    pub fn sources(&self) -> Vec<PhotoSource> {
        let mut sources = Vec::new();

        for slug in self.sync_sources.split(',') {
            let Some(source) = PhotoSource::from_slug(slug) else {
                continue;
            };

            if !sources.contains(&source) {
                sources.push(source);
            }
        }

        if sources.is_empty() {
            PhotoSource::DEFAULT_SYNC.to_vec()
        } else {
            sources
        }
    }

    /// The search subjects the import rotates through before repeating one.
    pub fn queries(&self) -> Vec<String> {
        let mut queries = Vec::new();

        for query in self.sync_queries.split(',') {
            let query = query.trim();

            if query.is_empty() {
                continue;
            }

            let query = query.to_owned();

            if !queries.contains(&query) {
                queries.push(query);
            }
        }

        queries
    }

    /// A single subject that replaces the rotation, when configured.
    pub fn query_override(&self) -> Option<String> {
        self.sync_query
            .as_deref()
            .map(str::trim)
            .filter(|query| !query.is_empty())
            .map(str::to_owned)
    }
}

#[derive(Debug, Clone, Section)]
pub struct GalleryQuality {
    /// The smallest acceptable longest side of an imported image, in pixels.
    #[env("GALLERY_MIN_LONGEST_SIDE", default = 1600)]
    pub min_longest_side: i32,
}
