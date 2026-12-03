use laravel::http::client;
use laravel::prelude::*;
use laravel::stream::{self, StreamExt};
use serde::Deserialize;

use crate::config::GallerySources;
use crate::models::{Photo, PhotoSource};

const USER_AGENT: &str = "NabaGallery/1.0 (image gallery demo)";
const MIN_LONGEST_SIDE: u32 = 1200;
const MAX_ORIGINAL_BYTES: u64 = 25 * 1024 * 1024;
const MAX_ORIGINAL_PIXELS: u64 = 60_000_000;

#[derive(Clone, Debug)]
pub struct RemotePhoto {
    pub source: PhotoSource,
    pub source_id: String,
    pub title: String,
    pub description: Option<String>,
    pub download_url: String,
    pub source_url: Option<String>,
    pub author: String,
    pub author_url: Option<String>,
    pub license: String,
    pub license_url: Option<String>,
    pub tags: Vec<String>,
}

pub async fn fetch(
    source: PhotoSource,
    query: Option<&str>,
    page: u32,
    per_page: u32,
) -> laravel::Result<Vec<RemotePhoto>> {
    let query = query
        .map(str::trim)
        .filter(|query| !query.is_empty())
        .or_else(|| source.default_query());

    match source {
        PhotoSource::Picsum => fetch_picsum(page, per_page).await,
        PhotoSource::Openverse => fetch_openverse(query, page, per_page).await,
        PhotoSource::Wikimedia => fetch_wikimedia(query, page, per_page).await,
        PhotoSource::Cleveland => fetch_cleveland(query, page, per_page).await,
        PhotoSource::Met => fetch_met(query, page, per_page).await,
        PhotoSource::Nasa => fetch_nasa(query, page, per_page).await,
        PhotoSource::Flickr => fetch_flickr(query, page, per_page).await,
        PhotoSource::Mastodon => fetch_mastodon(query, page, per_page).await,
        PhotoSource::Upload => Err(laravel::Error::msg("member uploads are not imported")),
    }
}

#[derive(Deserialize)]
struct PicsumPhoto {
    id: String,
    author: String,
    width: u32,
    height: u32,
    url: String,
    download_url: String,
}

async fn fetch_picsum(page: u32, per_page: u32) -> laravel::Result<Vec<RemotePhoto>> {
    let photos: Vec<PicsumPhoto> = client::get("https://picsum.photos/v2/list")
        .query([("page", page.to_string()), ("limit", per_page.to_string())])
        .header("user-agent", USER_AGENT)
        .ensure_successful()
        .await?
        .json()?;

    Ok(photos
        .into_iter()
        .filter(|photo| photo.width.max(photo.height) >= MIN_LONGEST_SIDE)
        .map(|photo| {
            let download_url = picsum_download_url(&photo);
            let author = photo.author.trim().to_owned();

            RemotePhoto {
                source: PhotoSource::Picsum,
                source_id: photo.id,
                title: if author.is_empty() {
                    "Untitled photograph".to_owned()
                } else {
                    format!("Photograph by {author}")
                },
                description: None,
                download_url,
                source_url: Some(photo.url),
                author: if author.is_empty() {
                    "Unknown".to_owned()
                } else {
                    author
                },
                author_url: None,
                license: "Unsplash License".to_owned(),
                license_url: Some("https://unsplash.com/license".to_owned()),
                tags: vec!["photography".to_owned(), "unsplash".to_owned(), "picsum".to_owned()],
            }
        })
        .collect())
}

fn picsum_download_url(photo: &PicsumPhoto) -> String {
    let pixels = u64::from(photo.width) * u64::from(photo.height);

    if !photo.download_url.is_empty() && pixels <= 40_000_000 {
        return photo.download_url.clone();
    }

    let (width, height) = fit_within(photo.width, photo.height, 2400);

    format!("https://picsum.photos/id/{}/{width}/{height}", photo.id)
}

fn fit_within(width: u32, height: u32, maximum: u32) -> (u32, u32) {
    let longest = width.max(height);

    if longest <= maximum || longest == 0 {
        return (width.max(1), height.max(1));
    }

    let scale = maximum as f64 / longest as f64;
    (
        ((width as f64 * scale).round() as u32).max(1),
        ((height as f64 * scale).round() as u32).max(1),
    )
}

#[derive(Deserialize)]
struct OpenverseResponse {
    #[serde(default)]
    results: Vec<OpenversePhoto>,
}

#[derive(Deserialize)]
struct OpenversePhoto {
    id: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    foreign_landing_url: Option<String>,
    #[serde(default)]
    creator: Option<String>,
    #[serde(default)]
    creator_url: Option<String>,
    #[serde(default)]
    license: String,
    #[serde(default)]
    license_version: Option<String>,
    #[serde(default)]
    license_url: Option<String>,
    #[serde(default)]
    tags: Vec<OpenverseTag>,
    #[serde(default)]
    width: Option<u32>,
    #[serde(default)]
    height: Option<u32>,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    filetype: Option<String>,
}

#[derive(Deserialize)]
struct OpenverseTag {
    name: String,
}

async fn fetch_openverse(query: Option<&str>, page: u32, per_page: u32) -> laravel::Result<Vec<RemotePhoto>> {
    let mut parameters = vec![
        ("page".to_owned(), page.to_string()),
        ("page_size".to_owned(), per_page.to_string()),
        ("license_type".to_owned(), "all-cc".to_owned()),
        ("mature".to_owned(), "false".to_owned()),
        ("size".to_owned(), "large".to_owned()),
    ];

    if let Some(query) = query.filter(|query| !query.trim().is_empty()) {
        parameters.push(("q".to_owned(), query.to_owned()));
    }

    let response: OpenverseResponse = client::get("https://api.openverse.org/v1/images/")
        .query(parameters)
        .header("user-agent", USER_AGENT)
        .accept_json()
        .timeout(45.seconds())
        .retry(2, 2.seconds())
        .ensure_successful()
        .await?
        .json()?;

    let mut photos = Vec::new();

    for photo in response.results {
        let Some(download_url) = photo.url else {
            continue;
        };

        if looks_like_thumbnail(&download_url)
            || has_unusable_dimensions(photo.width, photo.height)
            || is_unusable_format(photo.category.as_deref(), photo.filetype.as_deref())
        {
            continue;
        }

        let author = photo.creator.unwrap_or_else(|| "Unknown".to_owned());
        let title = photo
            .title
            .filter(|title| !title.trim().is_empty())
            .unwrap_or_else(|| format!("Photograph by {author}"));

        let mut tags: Vec<String> = photo
            .tags
            .into_iter()
            .map(|tag| tag.name.trim().to_lowercase())
            .filter(|tag| !tag.is_empty())
            .collect();
        tags.sort();
        tags.dedup();
        tags.truncate(8);

        let license = if photo.license.eq_ignore_ascii_case("cc0") {
            "CC0".to_owned()
        } else {
            match photo.license_version {
                Some(version) if !version.is_empty() => {
                    format!("CC {} {}", photo.license.to_uppercase(), version)
                }
                _ => format!("CC {}", photo.license.to_uppercase()),
            }
        };

        photos.push(RemotePhoto {
            source: PhotoSource::Openverse,
            source_id: photo.id,
            title,
            description: None,
            download_url,
            source_url: photo.foreign_landing_url,
            author,
            author_url: photo.creator_url,
            license,
            license_url: photo.license_url,
            tags,
        });
    }

    Ok(photos)
}

fn looks_like_thumbnail(url: &str) -> bool {
    let url = url.to_ascii_lowercase();

    [
        "img-thumbs",
        "/thumb/",
        "_thumb",
        "-thumb",
        "_small",
        "-small",
        "_medium",
        "-medium",
    ]
    .iter()
    .any(|marker| url.contains(marker))
}

fn has_unusable_dimensions(width: Option<u32>, height: Option<u32>) -> bool {
    matches!(
        (width, height),
        (Some(width), Some(height))
            if width.max(height) < MIN_LONGEST_SIDE
                || u64::from(width) * u64::from(height) > MAX_ORIGINAL_PIXELS
    )
}

fn is_unusable_format(category: Option<&str>, filetype: Option<&str>) -> bool {
    if let Some(category) = category
        && !matches!(category, "photograph" | "digitized_artwork")
    {
        return true;
    }

    match filetype.map(str::to_ascii_lowercase).as_deref() {
        Some("jpg" | "jpeg" | "png" | "webp") | None => false,
        Some(_) => true,
    }
}

#[derive(Deserialize)]
struct WikimediaResponse {
    #[serde(default)]
    query: Option<WikimediaQuery>,
}

#[derive(Deserialize)]
struct WikimediaQuery {
    #[serde(default)]
    pages: Vec<WikimediaPage>,
}

#[derive(Deserialize)]
struct WikimediaPage {
    pageid: u64,
    title: String,
    #[serde(default)]
    imageinfo: Vec<WikimediaImageInfo>,
}

#[derive(Deserialize)]
struct WikimediaImageInfo {
    url: String,
    #[serde(default)]
    thumburl: Option<String>,
    #[serde(default)]
    width: u32,
    #[serde(default)]
    height: u32,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    mime: String,
    #[serde(default)]
    descriptionurl: Option<String>,
    #[serde(default)]
    extmetadata: Option<WikimediaMetadata>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct WikimediaMetadata {
    #[serde(default)]
    artist: Option<WikimediaValue>,
    #[serde(default)]
    license_short_name: Option<WikimediaValue>,
    #[serde(default)]
    license_url: Option<WikimediaValue>,
    #[serde(default)]
    image_description: Option<WikimediaValue>,
    #[serde(default)]
    categories: Option<WikimediaValue>,
    #[serde(default)]
    object_name: Option<WikimediaValue>,
}

#[derive(Deserialize)]
struct WikimediaValue {
    #[serde(default)]
    value: String,
}

async fn fetch_wikimedia(query: Option<&str>, page: u32, per_page: u32) -> laravel::Result<Vec<RemotePhoto>> {
    let mut search = "filetype:bitmap incategory:\"Featured pictures on Wikimedia Commons\"".to_owned();

    if let Some(query) = query.filter(|query| !query.trim().is_empty()) {
        search.push(' ');
        search.push_str(query);
    }

    let offset = u64::from(page.saturating_sub(1)) * u64::from(per_page);
    let response: WikimediaResponse = client::get("https://commons.wikimedia.org/w/api.php")
        .query([
            ("action", "query".to_owned()),
            ("generator", "search".to_owned()),
            ("gsrsearch", search),
            ("gsrnamespace", "6".to_owned()),
            ("gsrlimit", per_page.to_string()),
            ("gsroffset", offset.to_string()),
            ("prop", "imageinfo".to_owned()),
            ("iiprop", "url|size|mime|extmetadata".to_owned()),
            ("iiurlwidth", "2400".to_owned()),
            ("format", "json".to_owned()),
            ("formatversion", "2".to_owned()),
        ])
        .header("user-agent", USER_AGENT)
        .accept_json()
        .timeout(45.seconds())
        .retry(2, 2.seconds())
        .ensure_successful()
        .await?
        .json()?;

    let mut photos = Vec::new();

    for page in response.query.map(|query| query.pages).unwrap_or_default() {
        let Some(info) = page.imageinfo.into_iter().next() else {
            continue;
        };

        if info.width.max(info.height) < MIN_LONGEST_SIDE {
            continue;
        }

        let Some(download_url) = wikimedia_download_url(&info) else {
            continue;
        };
        let metadata = info.extmetadata.unwrap_or(WikimediaMetadata {
            artist: None,
            license_short_name: None,
            license_url: None,
            image_description: None,
            categories: None,
            object_name: None,
        });
        let title = metadata
            .object_name
            .map(|value| clean_text(&value.value))
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| wikimedia_title(&page.title));
        let author = metadata
            .artist
            .map(|value| clean_text(&value.value))
            .filter(|author| !author.is_empty())
            .unwrap_or_else(|| "Wikimedia Commons contributor".to_owned());
        let description = metadata
            .image_description
            .map(|value| truncate(&clean_text(&value.value), 600))
            .filter(|description| !description.is_empty());
        let license = metadata
            .license_short_name
            .map(|value| clean_text(&value.value))
            .filter(|license| !license.is_empty())
            .unwrap_or_else(|| "Creative Commons".to_owned());
        let license_url = metadata
            .license_url
            .map(|value| value.value)
            .filter(|url| !url.is_empty());
        let tags = metadata
            .categories
            .map(|value| wikimedia_tags(&value.value))
            .unwrap_or_default();

        photos.push(RemotePhoto {
            source: PhotoSource::Wikimedia,
            source_id: page.pageid.to_string(),
            title,
            description,
            download_url,
            source_url: info.descriptionurl,
            author,
            author_url: None,
            license,
            license_url,
            tags,
        });
    }

    Ok(photos)
}

fn wikimedia_download_url(info: &WikimediaImageInfo) -> Option<String> {
    let supported = matches!(info.mime.as_str(), "image/jpeg" | "image/png" | "image/webp");
    let manageable =
        info.size <= MAX_ORIGINAL_BYTES && u64::from(info.width) * u64::from(info.height) <= MAX_ORIGINAL_PIXELS;

    if supported && manageable {
        return Some(info.url.clone());
    }

    info.thumburl.clone().filter(|url| !url.is_empty())
}

fn wikimedia_title(title: &str) -> String {
    let title = title.strip_prefix("File:").unwrap_or(title);
    let title = title.rsplit_once('.').map(|(name, _)| name).unwrap_or(title);

    title.replace('_', " ").trim().to_owned()
}

fn wikimedia_tags(categories: &str) -> Vec<String> {
    let mut tags = Vec::new();

    for category in categories.split('|') {
        let lower = category.trim().to_ascii_lowercase();

        if lower.is_empty() || is_metadata_category(&lower) {
            continue;
        }

        push_tag(&mut tags, &lower);

        if tags.len() == 8 {
            break;
        }
    }

    tags
}

fn is_metadata_category(category: &str) -> bool {
    [
        "taken with",
        "files with",
        "self-published",
        "featured pictures",
        "quality images",
        "wikipedia",
        "media needing",
        "pages with",
        "web archive",
        "original",
        "large images",
        "cc-",
        "public domain",
        "uploaded",
        "photographs by",
        "images by",
        "files by",
    ]
    .iter()
    .any(|prefix| category.starts_with(prefix))
}

#[derive(Deserialize)]
struct ClevelandResponse {
    #[serde(default)]
    data: Vec<ClevelandArtwork>,
}

#[derive(Deserialize)]
struct ClevelandArtwork {
    id: u64,
    #[serde(default)]
    accession_number: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    creation_date: Option<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(rename = "type", default)]
    kind: Option<String>,
    #[serde(default)]
    technique: Option<String>,
    #[serde(default)]
    culture: Option<Vec<String>>,
    #[serde(default)]
    creators: Option<Vec<ClevelandCreator>>,
    #[serde(default)]
    images: Option<ClevelandImages>,
}

#[derive(Deserialize)]
struct ClevelandCreator {
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
struct ClevelandImages {
    #[serde(default)]
    print: Option<ClevelandImage>,
    #[serde(default)]
    web: Option<ClevelandImage>,
}

#[derive(Deserialize)]
struct ClevelandImage {
    url: String,
    #[serde(default)]
    width: String,
    #[serde(default)]
    height: String,
}

async fn fetch_cleveland(query: Option<&str>, page: u32, per_page: u32) -> laravel::Result<Vec<RemotePhoto>> {
    let mut parameters = vec![
        ("cc0".to_owned(), "1".to_owned()),
        ("has_image".to_owned(), "1".to_owned()),
        ("skip".to_owned(), (u64::from(page.saturating_sub(1)) * u64::from(per_page)).to_string()),
        ("limit".to_owned(), per_page.to_string()),
        (
            "fields".to_owned(),
            "id,accession_number,title,creation_date,url,share_license_status,description,type,technique,culture,creators,images"
                .to_owned(),
        ),
    ];

    if let Some(query) = query.filter(|query| !query.trim().is_empty()) {
        parameters.push(("q".to_owned(), query.to_owned()));
    }

    let response: ClevelandResponse = client::get("https://openaccess-api.clevelandart.org/api/artworks/")
        .query(parameters)
        .header("user-agent", USER_AGENT)
        .accept_json()
        .timeout(45.seconds())
        .retry(2, 2.seconds())
        .ensure_successful()
        .await?
        .json()?;

    let mut photos = Vec::new();

    for artwork in response.data {
        let Some(image) = cleveland_image(&artwork.images) else {
            continue;
        };

        let title = artwork
            .title
            .filter(|title| !title.trim().is_empty())
            .unwrap_or_else(|| "Untitled artwork".to_owned());
        let author = artwork
            .creators
            .as_deref()
            .and_then(|creators| creators.first())
            .and_then(|creator| creator.description.as_deref().or(creator.name.as_deref()))
            .map(clean_text)
            .filter(|author| !author.is_empty())
            .unwrap_or_else(|| "Cleveland Museum of Art".to_owned());
        let description = artwork
            .description
            .map(|description| truncate(&clean_text(&description), 600))
            .filter(|description| !description.is_empty());
        let mut tags = Vec::new();

        if let Some(kind) = artwork.kind.as_deref() {
            push_tag(&mut tags, kind);
        }

        if let Some(technique) = artwork.technique.as_deref() {
            push_tag(&mut tags, technique);
        }

        for culture in artwork.culture.unwrap_or_default() {
            push_tag(&mut tags, &culture);
        }

        if let Some(date) = artwork.creation_date.as_deref() {
            push_tag(&mut tags, date);
        }

        push_tag(&mut tags, "cleveland museum of art");
        tags.truncate(8);

        photos.push(RemotePhoto {
            source: PhotoSource::Cleveland,
            source_id: artwork
                .accession_number
                .clone()
                .filter(|number| !number.trim().is_empty())
                .unwrap_or_else(|| artwork.id.to_string()),
            title,
            description,
            download_url: image.url.clone(),
            source_url: artwork.url,
            author,
            author_url: None,
            license: "CC0".to_owned(),
            license_url: Some("https://creativecommons.org/publicdomain/zero/1.0/".to_owned()),
            tags,
        });
    }

    Ok(photos)
}

fn cleveland_image(images: &Option<ClevelandImages>) -> Option<&ClevelandImage> {
    let images = images.as_ref()?;

    if let Some(image) = images.print.as_ref().filter(|image| image_is_large(image)) {
        return Some(image);
    }

    images.web.as_ref().filter(|image| image_is_large(image))
}

fn image_is_large(image: &ClevelandImage) -> bool {
    let width = image.width.parse::<u32>().unwrap_or(0);
    let height = image.height.parse::<u32>().unwrap_or(0);

    width.max(height) >= MIN_LONGEST_SIDE
}

#[derive(Deserialize)]
struct MetSearch {
    #[serde(rename = "objectIDs", default)]
    object_ids: Option<Vec<u64>>,
}

#[derive(Deserialize)]
struct MetObject {
    #[serde(rename = "objectID", default)]
    id: u64,
    #[serde(default)]
    title: String,
    #[serde(rename = "artistDisplayName", default)]
    author: String,
    #[serde(rename = "artistWikidata_URL")]
    author_url: Option<String>,
    #[serde(rename = "isPublicDomain", default)]
    public_domain: bool,
    #[serde(rename = "primaryImage", default)]
    image: String,
    #[serde(rename = "objectURL", default)]
    page_url: String,
    #[serde(rename = "objectDate", default)]
    date: String,
    #[serde(default)]
    medium: String,
    #[serde(rename = "creditLine", default)]
    credit: String,
    #[serde(default)]
    department: String,
    #[serde(default)]
    classification: String,
    #[serde(default)]
    culture: String,
    #[serde(default)]
    period: String,
    #[serde(default)]
    tags: Option<Vec<MetTag>>,
}

#[derive(Deserialize)]
struct MetTag {
    #[serde(default)]
    term: String,
}

async fn fetch_met(query: Option<&str>, page: u32, per_page: u32) -> laravel::Result<Vec<RemotePhoto>> {
    let search: MetSearch = client::get("https://collectionapi.metmuseum.org/public/collection/v1.1/search")
        .query([
            ("q", query.unwrap_or("photographs").to_owned()),
            ("hasImages", "true".to_owned()),
            ("limit", per_page.to_string()),
            (
                "offset",
                (u64::from(page.saturating_sub(1)) * u64::from(per_page)).to_string(),
            ),
        ])
        .header("user-agent", USER_AGENT)
        .accept_json()
        .timeout(45.seconds())
        .retry(2, 2.seconds())
        .ensure_successful()
        .await?
        .json()?;

    let object_ids = search.object_ids.unwrap_or_default();

    let responses: Vec<_> = stream::iter(object_ids)
        .map(|id| {
            client::get("https://collectionapi.metmuseum.org/public/collection/v1/objects/{id}")
                .url_parameters([("id", id.to_string())])
                .header("user-agent", USER_AGENT)
                .timeout(45.seconds())
                .retry(1, 2.seconds())
                .send()
        })
        .buffered(6)
        .collect()
        .await;

    let mut photos = Vec::new();

    for response in responses.into_iter().flatten() {
        if !response.successful() {
            continue;
        }

        let Ok(object) = response.json::<MetObject>() else {
            continue;
        };

        if object.id == 0 || object.image.is_empty() || !object.public_domain {
            continue;
        }

        let title = if object.title.trim().is_empty() {
            "Untitled artwork".to_owned()
        } else {
            object.title.clone()
        };
        let author = if object.author.trim().is_empty() {
            "The Metropolitan Museum of Art".to_owned()
        } else {
            object.author.clone()
        };
        let description = [object.date.as_str(), object.medium.as_str()]
            .into_iter()
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        let mut tags = Vec::new();

        if let Some(object_tags) = &object.tags {
            for tag in object_tags {
                push_tag(&mut tags, &tag.term);
            }
        }

        for value in [
            object.classification.as_str(),
            object.department.as_str(),
            object.culture.as_str(),
            object.period.as_str(),
            object.credit.as_str(),
        ] {
            push_tag(&mut tags, value);
        }

        push_tag(&mut tags, "the met");
        tags.truncate(8);

        photos.push(RemotePhoto {
            source: PhotoSource::Met,
            source_id: object.id.to_string(),
            title,
            description: if description.is_empty() {
                None
            } else {
                Some(truncate(&description, 600))
            },
            download_url: object.image,
            source_url: if object.page_url.is_empty() {
                Some(format!("https://www.metmuseum.org/art/collection/search/{}", object.id))
            } else {
                Some(object.page_url)
            },
            author,
            author_url: object.author_url,
            license: "CC0".to_owned(),
            license_url: Some("https://creativecommons.org/publicdomain/zero/1.0/".to_owned()),
            tags,
        });
    }

    Ok(photos)
}

#[derive(Deserialize)]
struct NasaResponse {
    #[serde(default)]
    collection: Option<NasaCollection>,
}

#[derive(Deserialize)]
struct NasaCollection {
    #[serde(default)]
    items: Option<Vec<NasaItem>>,
}

#[derive(Deserialize)]
struct NasaItem {
    #[serde(default)]
    data: Option<Vec<NasaData>>,
    #[serde(default)]
    links: Option<Vec<NasaLink>>,
}

#[derive(Deserialize)]
struct NasaData {
    #[serde(default)]
    nasa_id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    secondary_creator: String,
    #[serde(default)]
    photographer: String,
    #[serde(default)]
    center: String,
    #[serde(default)]
    keywords: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct NasaLink {
    href: String,
    #[serde(default)]
    rel: String,
    #[serde(default)]
    width: Option<u32>,
    #[serde(default)]
    height: Option<u32>,
}

async fn fetch_nasa(query: Option<&str>, page: u32, per_page: u32) -> laravel::Result<Vec<RemotePhoto>> {
    let response: NasaResponse = client::get("https://images-api.nasa.gov/search")
        .query([
            ("q", query.unwrap_or("space").to_owned()),
            ("media_type", "image".to_owned()),
            ("page", page.to_string()),
            ("page_size", per_page.to_string()),
        ])
        .header("user-agent", USER_AGENT)
        .accept_json()
        .timeout(45.seconds())
        .retry(2, 2.seconds())
        .ensure_successful()
        .await?
        .json()?;

    let mut photos = Vec::new();

    for item in response
        .collection
        .and_then(|collection| collection.items)
        .unwrap_or_default()
    {
        let Some(data) = item.data.and_then(|data| data.into_iter().next()) else {
            continue;
        };

        if data.nasa_id.is_empty() {
            continue;
        }

        let Some(link) = best_nasa_link(item.links.unwrap_or_default()) else {
            continue;
        };

        let author = [
            data.secondary_creator.as_str(),
            data.photographer.as_str(),
            data.center.as_str(),
        ]
        .into_iter()
        .map(str::trim)
        .find(|part| !part.is_empty())
        .unwrap_or("NASA")
        .to_owned();
        let mut tags = Vec::new();

        for keyword in data.keywords.unwrap_or_default() {
            push_tag(&mut tags, &keyword);
        }

        push_tag(&mut tags, "nasa");
        tags.truncate(8);

        photos.push(RemotePhoto {
            source: PhotoSource::Nasa,
            source_id: data.nasa_id.clone(),
            title: if data.title.trim().is_empty() {
                "NASA image".to_owned()
            } else {
                clean_text(&data.title)
            },
            description: Some(truncate(&clean_text(&data.description), 600)).filter(|text| !text.is_empty()),
            download_url: link.href.clone(),
            source_url: Some(format!("https://images.nasa.gov/details/{}", data.nasa_id)),
            author,
            author_url: None,
            license: "NASA media guidelines".to_owned(),
            license_url: Some("https://www.nasa.gov/nasa-brand-center/images-and-media/".to_owned()),
            tags,
        });
    }

    Ok(photos)
}

fn best_nasa_link(links: Vec<NasaLink>) -> Option<NasaLink> {
    links
        .into_iter()
        .filter(|link| {
            let width = link.width.unwrap_or(0);
            let height = link.height.unwrap_or(0);
            let href = link.href.to_ascii_lowercase();
            let supported = [".jpg", ".jpeg", ".png", ".webp", ".gif"]
                .iter()
                .any(|extension| href.ends_with(extension));

            width.max(height) >= MIN_LONGEST_SIDE && href.starts_with("http") && supported
        })
        .max_by_key(|link| {
            let width = u64::from(link.width.unwrap_or(0));
            let height = u64::from(link.height.unwrap_or(0));

            (u8::from(link.rel == "canonical"), width * height)
        })
}

#[derive(Deserialize)]
struct FlickrResponse {
    #[serde(default)]
    photos: Option<FlickrPhotos>,
    #[serde(default)]
    stat: String,
    #[serde(default)]
    message: Option<String>,
}

#[derive(Deserialize)]
struct FlickrPhotos {
    #[serde(default)]
    photo: Vec<FlickrPhoto>,
}

#[derive(Deserialize)]
struct FlickrPhoto {
    id: String,
    owner: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    ownername: String,
    #[serde(default)]
    description: Option<FlickrDescription>,
    #[serde(default)]
    license: Option<serde_json::Value>,
    #[serde(default)]
    url_o: Option<String>,
    #[serde(default)]
    url_k: Option<String>,
    #[serde(default)]
    url_h: Option<String>,
    #[serde(default)]
    url_b: Option<String>,
    #[serde(default)]
    o_width: Option<serde_json::Value>,
    #[serde(default)]
    o_height: Option<serde_json::Value>,
    #[serde(default)]
    tags: String,
}

#[derive(Deserialize)]
struct FlickrDescription {
    #[serde(default, rename = "_content")]
    content: String,
}

async fn fetch_flickr(query: Option<&str>, page: u32, per_page: u32) -> laravel::Result<Vec<RemotePhoto>> {
    let config = laravel::config();
    let sources = config.section::<GallerySources>();
    let api_key = sources
        .flickr_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .ok_or_else(|| laravel::Error::msg("GALLERY_FLICKR_KEY is not configured"))?;
    let query = query.filter(|query| !query.trim().is_empty());

    let mut parameters = vec![
        ("method", "flickr.photos.search".to_owned()),
        ("api_key", api_key.to_owned()),
        ("license", "1,2,3,4,5,6,7,8,9,10".to_owned()),
        ("content_type", "1".to_owned()),
        ("media", "photos".to_owned()),
        (
            "extras",
            "url_o,url_k,url_h,url_b,owner_name,description,license,tags,o_dims".to_owned(),
        ),
        ("per_page", per_page.to_string()),
        ("page", page.to_string()),
        ("safe_search", "1".to_owned()),
        ("format", "json".to_owned()),
        ("nojsoncallback", "1".to_owned()),
        (
            "sort",
            if query.is_some() {
                "relevance"
            } else {
                "date-posted-desc"
            }
            .to_owned(),
        ),
    ];

    if let Some(query) = query {
        parameters.push(("text", query.to_owned()));
    }

    let response: FlickrResponse = client::get("https://api.flickr.com/services/rest/")
        .query(parameters)
        .header("user-agent", USER_AGENT)
        .accept_json()
        .timeout(45.seconds())
        .retry(2, 2.seconds())
        .ensure_successful()
        .await?
        .json()?;

    if response.stat != "ok" {
        return Err(laravel::Error::msg(
            response
                .message
                .unwrap_or_else(|| "Flickr rejected the request".to_owned()),
        ));
    }

    let mut photos = Vec::new();

    for photo in response.photos.map(|photos| photos.photo).unwrap_or_default() {
        let Some(download_url) = flickr_download_url(&photo) else {
            continue;
        };

        let (license, license_url) = flickr_license(json_u64(&photo.license).unwrap_or(0) as u32);
        let author = if photo.ownername.trim().is_empty() {
            "Flickr photographer".to_owned()
        } else {
            truncate(&clean_text(&photo.ownername), 120)
        };
        let title = if photo.title.trim().is_empty() {
            format!("Flickr photograph by {author}")
        } else {
            truncate(&clean_text(&photo.title), 120)
        };
        let description = photo
            .description
            .map(|description| truncate(&clean_text(&description.content), 600))
            .filter(|description| !description.is_empty());
        let mut tags = photo
            .tags
            .split_whitespace()
            .map(|tag| tag.trim().to_lowercase())
            .filter(|tag| !tag.is_empty())
            .collect::<Vec<_>>();

        push_tag(&mut tags, "flickr");
        tags.truncate(8);
        let source_url = format!("https://www.flickr.com/photos/{}/{}", photo.owner, photo.id);
        let author_url = format!("https://www.flickr.com/people/{}/", photo.owner);

        photos.push(RemotePhoto {
            source: PhotoSource::Flickr,
            source_id: photo.id,
            title,
            description,
            download_url,
            source_url: Some(source_url),
            author,
            author_url: Some(author_url),
            license: license.to_owned(),
            license_url: license_url.map(str::to_owned),
            tags,
        });
    }

    Ok(photos)
}

fn flickr_download_url(photo: &FlickrPhoto) -> Option<String> {
    let original_pixels = match (json_u64(&photo.o_width), json_u64(&photo.o_height)) {
        (Some(width), Some(height)) => Some(width * height),
        _ => None,
    };
    let original_is_manageable = original_pixels.is_none_or(|pixels| pixels <= MAX_ORIGINAL_PIXELS);

    if original_is_manageable && let Some(url) = photo.url_o.as_deref().filter(|url| !url.trim().is_empty()) {
        return Some(url.to_owned());
    }

    [photo.url_k.as_deref(), photo.url_h.as_deref(), photo.url_b.as_deref()]
        .into_iter()
        .flatten()
        .find(|url| !url.trim().is_empty())
        .map(str::to_owned)
}

fn flickr_license(id: u32) -> (&'static str, Option<&'static str>) {
    match id {
        1 => (
            "CC BY-NC-SA",
            Some("https://creativecommons.org/licenses/by-nc-sa/4.0/"),
        ),
        2 => ("CC BY-NC", Some("https://creativecommons.org/licenses/by-nc/4.0/")),
        3 => (
            "CC BY-NC-ND",
            Some("https://creativecommons.org/licenses/by-nc-nd/4.0/"),
        ),
        4 => ("CC BY", Some("https://creativecommons.org/licenses/by/4.0/")),
        5 => ("CC BY-SA", Some("https://creativecommons.org/licenses/by-sa/4.0/")),
        6 => ("CC BY-ND", Some("https://creativecommons.org/licenses/by-nd/4.0/")),
        7 => (
            "No known copyright restrictions",
            Some("https://www.flickr.com/commons/usage/"),
        ),
        8 => (
            "United States Government Work",
            Some("https://www.usa.gov/government-works"),
        ),
        9 => ("CC0", Some("https://creativecommons.org/publicdomain/zero/1.0/")),
        10 => (
            "Public Domain Mark",
            Some("https://creativecommons.org/publicdomain/mark/1.0/"),
        ),
        _ => ("Flickr", Some("https://www.flickr.com/")),
    }
}

fn json_u64(value: &Option<serde_json::Value>) -> Option<u64> {
    value.as_ref().and_then(|value| {
        value
            .as_u64()
            .or_else(|| value.as_str().and_then(|value| value.parse().ok()))
    })
}

#[derive(Deserialize)]
struct MastodonStatus {
    #[serde(default)]
    id: String,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    content: String,
    #[serde(default)]
    account: MastodonAccount,
    #[serde(default)]
    media_attachments: Vec<MastodonMedia>,
    #[serde(default)]
    tags: Vec<MastodonTag>,
}

#[derive(Deserialize, Default)]
struct MastodonAccount {
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    acct: String,
    #[serde(default)]
    url: String,
}

#[derive(Deserialize)]
struct MastodonMedia {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    meta: Option<MastodonMediaMeta>,
}

#[derive(Deserialize)]
struct MastodonMediaMeta {
    #[serde(default)]
    original: Option<MastodonOriginal>,
}

#[derive(Deserialize)]
struct MastodonOriginal {
    #[serde(default)]
    width: u32,
    #[serde(default)]
    height: u32,
}

#[derive(Deserialize)]
struct MastodonTag {
    #[serde(default)]
    name: String,
}

async fn fetch_mastodon(query: Option<&str>, _page: u32, per_page: u32) -> laravel::Result<Vec<RemotePhoto>> {
    let config = laravel::config();
    let sources = config.section::<GallerySources>();
    let tag = query
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .unwrap_or("cc0")
        .to_ascii_lowercase()
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect::<String>();
    let tag = if tag.is_empty() { "cc0".to_owned() } else { tag };
    let base = sources.mastodon_base();
    let cursor = mastodon_cursor().await?;
    let mut parameters = vec![
        ("limit", per_page.min(40).to_string()),
        ("only_media", "true".to_owned()),
    ];

    if let Some(cursor) = cursor {
        parameters.push(("max_id", cursor.to_string()));
    }

    let statuses: Vec<MastodonStatus> = client::get(format!("{base}/api/v1/timelines/tag/{tag}"))
        .query(parameters)
        .header("user-agent", USER_AGENT)
        .accept_json()
        .timeout(45.seconds())
        .retry(2, 2.seconds())
        .ensure_successful()
        .await?
        .json()?;
    let (license, license_url) = mastodon_license(&tag);
    let mut photos = Vec::new();

    for status in statuses {
        let MastodonStatus {
            id,
            url,
            content,
            account,
            media_attachments,
            tags,
        } = status;
        let author = if !account.display_name.trim().is_empty() {
            truncate(&clean_text(&account.display_name), 120)
        } else if !account.acct.is_empty() {
            truncate(&account.acct, 120)
        } else {
            "Mastodon user".to_owned()
        };
        let content = clean_text(&content);
        let author_url = if account.url.is_empty() {
            None
        } else {
            Some(account.url)
        };

        for (index, media) in media_attachments.into_iter().enumerate() {
            if media.kind != "image" || media.url.trim().is_empty() {
                continue;
            }

            if let Some(original) = media.meta.as_ref().and_then(|meta| meta.original.as_ref()) {
                let longest = original.width.max(original.height);

                if longest > 0 && longest < MIN_LONGEST_SIDE {
                    continue;
                }
            }

            let title = media
                .description
                .as_deref()
                .map(|description| truncate(&clean_text(description), 120))
                .filter(|title| !title.is_empty())
                .unwrap_or_else(|| {
                    if content.is_empty() {
                        truncate(&format!("Mastodon photograph by {author}"), 120)
                    } else {
                        truncate(&content, 120)
                    }
                });
            let description = if content.is_empty() {
                media
                    .description
                    .as_deref()
                    .map(|description| truncate(&clean_text(description), 600))
                    .filter(|description| !description.is_empty())
            } else {
                Some(truncate(&content, 600))
            };
            let mut photo_tags = tags
                .iter()
                .map(|tag| tag.name.trim().to_lowercase())
                .filter(|tag| !tag.is_empty())
                .collect::<Vec<_>>();

            photo_tags.sort();
            photo_tags.dedup();
            push_tag(&mut photo_tags, "mastodon");
            photo_tags.truncate(8);

            photos.push(RemotePhoto {
                source: PhotoSource::Mastodon,
                source_id: format!("{id}-{index}"),
                title,
                description,
                download_url: media.url,
                source_url: url.clone(),
                author: author.clone(),
                author_url: author_url.clone(),
                license: license.to_owned(),
                license_url: license_url.map(str::to_owned),
                tags: photo_tags,
            });
        }
    }

    Ok(photos)
}

async fn mastodon_cursor() -> laravel::Result<Option<u64>> {
    let photo = Photo::query()
        .filter(Photo::source.eq(PhotoSource::Mastodon))
        .order_by(Photo::source_id.asc())
        .first()
        .await?;

    Ok(photo.and_then(|photo| {
        let status_id = photo.source_id.split('-').next()?;

        status_id.parse().ok()
    }))
}

fn mastodon_license(tag: &str) -> (&'static str, Option<&'static str>) {
    match tag.to_ascii_lowercase().as_str() {
        "cc0" => ("CC0", Some("https://creativecommons.org/publicdomain/zero/1.0/")),
        "publicdomain" => (
            "Public Domain",
            Some("https://creativecommons.org/publicdomain/mark/1.0/"),
        ),
        "ccbysa" => ("CC BY-SA", Some("https://creativecommons.org/licenses/by-sa/4.0/")),
        "ccby" => ("CC BY", Some("https://creativecommons.org/licenses/by/4.0/")),
        "ccbync" => ("CC BY-NC", Some("https://creativecommons.org/licenses/by-nc/4.0/")),
        "ccbyncsa" => (
            "CC BY-NC-SA",
            Some("https://creativecommons.org/licenses/by-nc-sa/4.0/"),
        ),
        "creativecommons" => ("Creative Commons", Some("https://creativecommons.org/")),
        _ => ("Mastodon post", None),
    }
}

fn clean_text(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut in_tag = false;

    for character in value.chars() {
        match character {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => output.push(character),
            _ => {}
        }
    }

    let output = output
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&");

    output.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn truncate(value: &str, maximum: usize) -> String {
    let mut truncated = value.chars().take(maximum).collect::<String>();

    if value.chars().count() > maximum {
        truncated.push('…');
    }

    truncated
}

fn push_tag(tags: &mut Vec<String>, value: &str) {
    let tag = clean_text(value).to_ascii_lowercase();

    if tag.is_empty() || tag.len() > 60 || tags.contains(&tag) {
        return;
    }

    tags.push(tag);
}
