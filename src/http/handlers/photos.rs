use laravel::head::{self, Head, OgImage};
use laravel::inertia::{self, Page, props};
use laravel::storage::FileResponse;

use crate::actions;
use crate::models::Photo;
use crate::services::storage as gallery_storage;
pub async fn show(photo: Photo) -> laravel::Result<Page> {
    actions::photos::increment_views(&photo).await?;

    let photo = Photo::query().with(Photo::tags).find_or_fail(photo.id).await?;

    let description = photo
        .description
        .clone()
        .unwrap_or_else(|| format!("An openly licensed photograph from {}.", photo.source.label()));

    head::merge(
        Head::new()
            .title(&photo.title)
            .description(&description)
            .og_image(OgImage::new(gallery_storage::media_url(&photo.storage_path, "large.jpg")).alt(&photo.title)),
    );

    let related = related_photos(&photo).await?;

    Ok(inertia::render("Gallery/Show", props! { photo, related, description }))
}

pub async fn download(photo: Photo) -> laravel::Result<FileResponse> {
    actions::photos::increment_downloads(&photo).await?;

    let disk = gallery_storage::disk()?;
    let path = format!("{}/original.{}", photo.storage_path, photo.original_extension);

    Ok(disk
        .download(&path)?
        .name(format!("{}.{}", photo.slug, photo.original_extension)))
}

async fn related_photos(photo: &Photo) -> laravel::Result<Vec<Photo>> {
    let mut related = Photo::query()
        .filter(Photo::id.ne(photo.id))
        .filter(Photo::color.eq(photo.color))
        .order_by(Photo::favorites_count.desc())
        .order_by(Photo::created_at.desc())
        .limit(8)
        .get()
        .await?;

    if related.len() < 4 {
        let exclude = std::iter::once(photo.id)
            .chain(related.iter().map(|photo| photo.id))
            .collect::<Vec<_>>();

        let more = Photo::query()
            .filter(Photo::id.is_not_in(exclude))
            .latest(Photo::created_at)
            .limit((8 - related.len()) as u64)
            .get()
            .await?;

        related.extend(more);
    }

    Ok(related)
}
