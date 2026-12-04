use laravel::model::{BelongsTo, BelongsToMany, Faker, HasOne, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{ImportRun, PhotoOwnership, Tag, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PhotoSource {
    Picsum,
    Openverse,
    Wikimedia,
    Cleveland,
    Met,
    Nasa,
    Flickr,
    Mastodon,
    Upload,
}

impl PhotoSource {
    pub const ALL: [PhotoSource; 8] = [
        PhotoSource::Picsum,
        PhotoSource::Openverse,
        PhotoSource::Wikimedia,
        PhotoSource::Cleveland,
        PhotoSource::Met,
        PhotoSource::Nasa,
        PhotoSource::Flickr,
        PhotoSource::Mastodon,
    ];

    /// Sources used by the scheduled import unless configured otherwise.
    pub const DEFAULT_SYNC: [PhotoSource; 8] = [
        PhotoSource::Picsum,
        PhotoSource::Openverse,
        PhotoSource::Wikimedia,
        PhotoSource::Cleveland,
        PhotoSource::Met,
        PhotoSource::Nasa,
        PhotoSource::Flickr,
        PhotoSource::Mastodon,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            PhotoSource::Picsum => "picsum",
            PhotoSource::Openverse => "openverse",
            PhotoSource::Wikimedia => "wikimedia",
            PhotoSource::Cleveland => "cleveland",
            PhotoSource::Met => "met",
            PhotoSource::Nasa => "nasa",
            PhotoSource::Flickr => "flickr",
            PhotoSource::Mastodon => "mastodon",
            PhotoSource::Upload => "upload",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PhotoSource::Picsum => "Picsum",
            PhotoSource::Openverse => "Openverse",
            PhotoSource::Wikimedia => "Wikimedia Commons",
            PhotoSource::Cleveland => "Cleveland Museum of Art",
            PhotoSource::Met => "The Met",
            PhotoSource::Nasa => "NASA",
            PhotoSource::Flickr => "Flickr",
            PhotoSource::Mastodon => "Mastodon",
            PhotoSource::Upload => "Member upload",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        let slug = slug.trim().to_ascii_lowercase();

        match slug.as_str() {
            "picsum" => Some(PhotoSource::Picsum),
            "openverse" => Some(PhotoSource::Openverse),
            "wikimedia" => Some(PhotoSource::Wikimedia),
            "cleveland" => Some(PhotoSource::Cleveland),
            "met" => Some(PhotoSource::Met),
            "nasa" => Some(PhotoSource::Nasa),
            "flickr" => Some(PhotoSource::Flickr),
            "mastodon" => Some(PhotoSource::Mastodon),
            "upload" => Some(PhotoSource::Upload),
            _ => None,
        }
    }

    pub fn homepage(self) -> &'static str {
        match self {
            PhotoSource::Picsum => "https://picsum.photos",
            PhotoSource::Openverse => "https://openverse.org",
            PhotoSource::Wikimedia => "https://commons.wikimedia.org",
            PhotoSource::Cleveland => "https://www.clevelandart.org/open-access",
            PhotoSource::Met => "https://www.metmuseum.org/art/collection",
            PhotoSource::Nasa => "https://images.nasa.gov",
            PhotoSource::Flickr => "https://www.flickr.com",
            PhotoSource::Mastodon => "https://joinmastodon.org",
            PhotoSource::Upload => "/studio/photos",
        }
    }

    pub fn license(self) -> &'static str {
        match self {
            PhotoSource::Picsum => "Unsplash License",
            PhotoSource::Openverse => "Creative Commons",
            PhotoSource::Wikimedia => "CC / Public domain",
            PhotoSource::Cleveland => "CC0",
            PhotoSource::Met => "CC0",
            PhotoSource::Nasa => "NASA media guidelines",
            PhotoSource::Flickr => "Creative Commons",
            PhotoSource::Mastodon => "CC / Public domain",
            PhotoSource::Upload => "All rights reserved",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            PhotoSource::Picsum => "A curated set of photographs originally published on Unsplash.",
            PhotoSource::Openverse => {
                "An open search index of Creative Commons photography from libraries and museums."
            }
            PhotoSource::Wikimedia => "Featured and quality photographs from the Wikimedia Commons community.",
            PhotoSource::Cleveland => "Open-access highlights from the Cleveland Museum of Art's CC0 collection.",
            PhotoSource::Met => "Public-domain artworks from The Metropolitan Museum of Art's open access collection.",
            PhotoSource::Nasa => "Space and Earth imagery from NASA's public image library.",
            PhotoSource::Flickr => "CC-licensed photography shared by the Flickr community.",
            PhotoSource::Mastodon => "Openly licensed photographs from Mastodon's federated network.",
            PhotoSource::Upload => "A photograph uploaded and owned by a Naba Gallery member.",
        }
    }

    pub fn default_query(self) -> Option<&'static str> {
        match self {
            PhotoSource::Met => Some("landscape"),
            PhotoSource::Nasa => Some("space"),
            _ => None,
        }
    }

    pub fn is_searchable(self) -> bool {
        !matches!(self, PhotoSource::Picsum | PhotoSource::Upload)
    }

    pub fn is_member_upload(self) -> bool {
        matches!(self, PhotoSource::Upload)
    }

    /// Whether the source's license allows commercial printing without a
    /// separate permission from the photographer or institution.
    pub fn permits_commercial_merchandise(self) -> bool {
        matches!(
            self,
            PhotoSource::Picsum | PhotoSource::Cleveland | PhotoSource::Met | PhotoSource::Nasa
        )
    }

    pub fn default_merch_royalty_percent(self) -> i32 {
        if self.is_member_upload() { 15 } else { 0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Orientation {
    Landscape,
    Portrait,
    Square,
}

impl Orientation {
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "landscape" => Some(Orientation::Landscape),
            "portrait" => Some(Orientation::Portrait),
            "square" => Some(Orientation::Square),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ColorFamily {
    Neutral,
    Red,
    Orange,
    Yellow,
    Green,
    Teal,
    Blue,
    Purple,
    Pink,
}

impl ColorFamily {
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "neutral" => Some(ColorFamily::Neutral),
            "red" => Some(ColorFamily::Red),
            "orange" => Some(ColorFamily::Orange),
            "yellow" => Some(ColorFamily::Yellow),
            "green" => Some(ColorFamily::Green),
            "teal" => Some(ColorFamily::Teal),
            "blue" => Some(ColorFamily::Blue),
            "purple" => Some(ColorFamily::Purple),
            "pink" => Some(ColorFamily::Pink),
            _ => None,
        }
    }
}

#[model(route_key = "slug")]
pub struct Photo {
    pub id: i64,
    pub slug: String,
    pub title: String,
    pub description: Option<String>,
    pub source: PhotoSource,
    pub source_id: String,
    pub source_url: Option<String>,
    pub author: String,
    pub author_url: Option<String>,
    pub license: String,
    pub license_url: Option<String>,
    pub storage_path: String,
    pub original_extension: String,
    pub width: i32,
    pub height: i32,
    pub orientation: Orientation,
    pub color: ColorFamily,
    pub dominant_color: String,
    pub placeholder: String,
    pub checksum: String,
    #[serde(skip)]
    pub perceptual_hash: Option<i64>,
    #[serde(skip)]
    pub difference_hash: Option<i64>,
    #[serde(skip)]
    pub image_signature: Option<Vec<u8>>,
    #[default]
    pub featured: bool,
    #[default]
    pub views_count: i64,
    #[default]
    pub downloads_count: i64,
    #[default]
    pub favorites_count: i64,
    pub import_run_id: Option<i64>,
    pub uploaded_by_id: Option<i64>,
    /// Whether the photograph may be printed on physical merchandise.
    #[default]
    pub merch_enabled: bool,
    /// The artist's share of a merchandise sale, as a percentage.
    #[default]
    pub merch_royalty_percent: i32,
    pub merch_note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
    #[belongs_to]
    pub import_run: BelongsTo<Option<ImportRun>>,
    #[belongs_to]
    pub uploaded_by: BelongsTo<Option<User>>,
    #[has_one]
    pub ownership: HasOne<Option<PhotoOwnership>>,
}

#[factory(Photo)]
pub struct PhotoFactory;

impl PhotoFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Photo> {
        let source_id = fake.uuid().to_string();
        let compact = source_id.replace('-', "");
        let width = fake.number(900..2400_i32);
        let height = fake.number(700..2000_i32);

        create!(Photo {
            slug: format!("photo-{}-{}", fake.slug(), &compact[..8]),
            title: fake.sentence(),
            description: fake.paragraph(),
            source: PhotoSource::Picsum,
            source_id,
            source_url: Some("https://picsum.photos".to_string()),
            author: fake.name(),
            author_url: None::<String>,
            license: "Unsplash License",
            license_url: Some("https://unsplash.com/license".to_string()),
            storage_path: format!("photos/test/{compact}"),
            original_extension: "jpg",
            width,
            height,
            orientation: orientation_for(width, height),
            color: ColorFamily::Neutral,
            dominant_color: "#5b5560",
            placeholder: "data:image/jpeg;base64,",
            checksum: format!("{compact}{compact}"),
            perceptual_hash: None::<i64>,
            difference_hash: None::<i64>,
            image_signature: None::<Vec<u8>>,
            import_run_id: None::<i64>,
            uploaded_by_id: None::<i64>,
            merch_note: None::<String>,
        })
    }
}

pub fn orientation_for(width: i32, height: i32) -> Orientation {
    let ratio = width as f32 / height.max(1) as f32;

    if ratio > 1.08 {
        Orientation::Landscape
    } else if ratio < 0.92 {
        Orientation::Portrait
    } else {
        Orientation::Square
    }
}
