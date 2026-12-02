use laravel::prelude::*;

use crate::services::storage as gallery_storage;

pub async fn show(Params(path): Params<String>) -> laravel::Result<Response> {
    laravel::abort_unless(path.starts_with("photos/"), 404)?;

    let disk = gallery_storage::disk()?;

    let response = if let Some(base) = gallery_storage::cdn_base() {
        Redirect::to(format!("{base}/{path}")).into_response()
    } else {
        disk.response(&path)?.into_response()
    };

    Ok(response.with_header("cache-control", "public, max-age=31536000, immutable"))
}
