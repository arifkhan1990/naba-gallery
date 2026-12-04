use laravel::auth::Auth;
use laravel::prelude::*;

use crate::models::{Photo, PhotoOwnership, User};
use crate::services::storage as gallery_storage;

pub async fn show(Params(path): Params<String>, auth: Auth<User>) -> laravel::Result<Response> {
    laravel::abort_unless(path.starts_with("photos/"), 404)?;
    laravel::abort_unless(!path.contains(".."), 404)?;

    let is_original = path.contains("/original.");
    let mut private_original = false;

    if is_original {
        let storage_path = path
            .rsplit_once('/')
            .map(|(storage_path, _)| storage_path)
            .unwrap_or_default();
        let photo = Photo::query()
            .filter(Photo::storage_path.eq(storage_path))
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("This original is not available."))?;
        let ownership = PhotoOwnership::query()
            .filter(PhotoOwnership::photo_id.eq(photo.id))
            .first()
            .await?;

        if let Some(ownership) = ownership {
            let user = auth.user().await?;

            laravel::abort_unless(
                user.as_ref()
                    .is_some_and(|user| user.is_admin || user.id == ownership.owner_id),
                403,
            )?;
            private_original = true;
        }
    }

    let gallery = gallery_storage::disk()?;
    let disk = if private_original {
        let originals = gallery_storage::originals_disk()?;

        if originals.exists(&path).await? {
            originals
        } else {
            gallery
        }
    } else {
        gallery
    };

    let response = if !private_original && let Some(base) = gallery_storage::cdn_base() {
        Redirect::to(format!("{base}/{path}")).into_response()
    } else if disk.exists(&path).await? {
        disk.response(&path)?.into_response()
    } else {
        return Ok(not_found());
    };

    let cache = if private_original {
        "private, no-store"
    } else {
        "public, max-age=31536000, immutable"
    };

    Ok(response.with_header("cache-control", cache))
}

pub async fn image(Params(path): Params<String>) -> laravel::Result<Response> {
    laravel::abort_unless(
        path.starts_with("photos/") || path.starts_with("merch/previews/") || path.starts_with("merch/mockups/"),
        404,
    )?;
    laravel::abort_unless(!path.contains(".."), 404)?;
    laravel::abort_unless(!path.contains("/original."), 404)?;

    let gallery = gallery_storage::disk()?;
    let cdn = gallery_storage::cdn_base();

    if cdn.is_none() && !gallery.exists(&path).await? {
        return Ok(not_found());
    }

    let response = if let Some(base) = cdn {
        Redirect::to(format!("{base}/{path}")).into_response()
    } else {
        gallery.response(&path)?.into_response()
    };

    Ok(response.with_header("cache-control", "public, max-age=31536000, immutable"))
}

fn not_found() -> Response {
    "Not Found"
        .with_status(StatusCode::NOT_FOUND)
        .with_header("cache-control", "no-store")
}
