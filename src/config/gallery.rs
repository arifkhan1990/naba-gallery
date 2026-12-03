use laravel::config::Section;

use crate::models::PhotoSource;
use crate::services::subjects;

#[derive(Debug, Clone, Section)]
pub struct GalleryStorage {
    /// The disk that holds gallery images (`public`, `s3`, or a custom disk).
    #[env("GALLERY_DISK", default = "public")]
    pub disk: String,
    /// An optional CDN base URL, such as `https://images.example.com`.
    #[env("GALLERY_CDN_URL")]
    pub cdn_url: Option<String>,
    /// The private disk that holds member-upload originals.
    #[env("GALLERY_ORIGINALS_DISK", default = "gallery-originals")]
    pub originals_disk: String,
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
        default = "picsum,openverse,wikimedia,cleveland,met,nasa,flickr,mastodon"
    )]
    pub sync_sources: String,
    /// Replaces the built-in per-source search subjects when not empty.
    #[env("GALLERY_SYNC_QUERIES", default = "")]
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

            if source.is_member_upload() {
                continue;
            }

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

    /// The search subjects the import rotates through for this source.
    ///
    /// An explicit `GALLERY_SYNC_QUERIES` list replaces every pool; otherwise each kind of
    /// source gets subjects its catalogue can actually answer.
    pub fn queries_for(&self, source: PhotoSource) -> Vec<String> {
        if !source.is_searchable() {
            return Vec::new();
        }

        let custom = subjects::parse(&self.sync_queries);

        if !custom.is_empty() {
            return custom;
        }

        let defaults = match source {
            PhotoSource::Openverse => subjects::PHOTO_SUBJECTS,
            PhotoSource::Flickr => subjects::FLICKR_SUBJECTS,
            PhotoSource::Wikimedia => subjects::COMMONS_SUBJECTS,
            PhotoSource::Met | PhotoSource::Cleveland => subjects::COLLECTION_SUBJECTS,
            PhotoSource::Nasa => subjects::SPACE_SUBJECTS,
            PhotoSource::Mastodon => subjects::SOCIAL_SUBJECTS,
            PhotoSource::Picsum | PhotoSource::Upload => return Vec::new(),
        };

        defaults.iter().map(|subject| (*subject).to_owned()).collect()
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
pub struct GallerySources {
    /// Flickr API key from https://www.flickr.com/services/apps/create/.
    #[env("GALLERY_FLICKR_KEY")]
    pub flickr_key: Option<String>,
    /// Mastodon instance used for public hashtag timelines.
    #[env("GALLERY_MASTODON_INSTANCE", default = "mastodon.social")]
    pub mastodon_instance: String,
}

impl GallerySources {
    pub fn flickr_enabled(&self) -> bool {
        self.flickr_key.as_deref().is_some_and(|key| !key.trim().is_empty())
    }

    pub fn is_configured(&self, source: PhotoSource) -> bool {
        match source {
            PhotoSource::Flickr => self.flickr_enabled(),
            _ => true,
        }
    }

    pub fn mastodon_base(&self) -> String {
        let instance = self.mastodon_instance.trim().trim_end_matches('/');

        if instance.is_empty() {
            return "https://mastodon.social".to_owned();
        }

        if instance.starts_with("http://") || instance.starts_with("https://") {
            instance.to_owned()
        } else {
            format!("https://{instance}")
        }
    }
}

#[derive(Debug, Clone, Section)]
pub struct GalleryQuality {
    /// The smallest acceptable longest side of an imported image, in pixels.
    #[env("GALLERY_MIN_LONGEST_SIDE", default = 1600)]
    pub min_longest_side: i32,
    /// The smallest acceptable longest side of a member upload, in pixels.
    #[env("GALLERY_MIN_UPLOAD_LONGEST_SIDE", default = 1200)]
    pub min_upload_longest_side: i32,
}
