use laravel::storage::Disk;

use crate::config::GalleryStorage;

pub fn disk() -> laravel::Result<Disk> {
    let name = laravel::config().section::<GalleryStorage>().disk.clone();

    laravel::storage::disk(&name)
}

pub fn originals_disk() -> laravel::Result<Disk> {
    let name = laravel::config().section::<GalleryStorage>().originals_disk.clone();

    laravel::storage::disk(&name)
}

pub fn cdn_base() -> Option<String> {
    laravel::config()
        .section::<GalleryStorage>()
        .cdn_url
        .clone()
        .filter(|url| !url.trim().is_empty())
        .map(|url| url.trim_end_matches('/').to_owned())
}

pub fn media_url(storage_path: &str, file: &str) -> String {
    format!("/media/{storage_path}/{file}")
}

pub fn public_image_url(storage_path: &str, file: &str) -> String {
    format!("/images/{storage_path}/{file}")
}
