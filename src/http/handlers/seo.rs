use laravel::prelude::*;
use laravel::url;

use crate::models::{Exhibition, ExhibitionStatus, ExhibitionVisibility, MerchProduct, Photo};
use crate::services::storage as gallery_storage;

pub async fn robots() -> laravel::Result<Response> {
    let sitemap = url::to("/sitemap.xml");
    let body = format!(
        "User-agent: *\nAllow: /\nDisallow: /admin\nDisallow: /studio\nDisallow: /payments\nDisallow: /vendor\nDisallow: /favorites\nDisallow: /merch/orders\nDisallow: /merch/checkout\n\nSitemap: {sitemap}\n"
    );

    Ok(Response::new(body)
        .with_header("content-type", "text/plain; charset=utf-8")
        .with_header("cache-control", "public, max-age=86400"))
}

pub async fn sitemap() -> laravel::Result<Response> {
    let mut body = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    body.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"");
    body.push_str(" xmlns:image=\"http://www.google.com/schemas/sitemap-image/1.1\">\n");

    for page in [
        "/",
        "/about",
        "/exhibitions",
        "/merch",
        "/legal",
        "/terms",
        "/privacy",
        "/acceptable-use",
        "/copyright",
        "/auction-rules",
        "/wallet-policy",
        "/merchandise-policy",
        "/exhibition-rules",
        "/cookies",
    ] {
        push_url(&mut body, &url::to(page), None, None);
    }

    let photos = Photo::query()
        .order_by(Photo::created_at.desc())
        .order_by(Photo::id.desc())
        .get()
        .await?;

    for photo in photos {
        let location = url::to(&format!("/photos/{}", photo.slug));
        let image = url::to(&gallery_storage::public_image_url(&photo.storage_path, "large.jpg"));
        let last_modified = photo.updated_at.format("%Y-%m-%d");

        push_url(
            &mut body,
            &location,
            Some(&last_modified),
            Some((image.as_str(), photo.title.as_str())),
        );
    }

    let products = MerchProduct::query()
        .filter(MerchProduct::active.eq(true))
        .order_by(MerchProduct::sort_order)
        .get()
        .await?;

    for product in products {
        let location = url::to(&format!("/merch/{}", product.slug));
        let last_modified = product.updated_at.format("%Y-%m-%d");

        push_url(&mut body, &location, Some(&last_modified), None);
    }

    let exhibitions = Exhibition::query()
        .filter(Exhibition::status.eq(ExhibitionStatus::Live))
        .filter(Exhibition::visibility.eq(ExhibitionVisibility::Public))
        .order_by(Exhibition::published_at.desc())
        .get()
        .await?;

    for exhibition in exhibitions {
        let location = url::to(&format!("/exhibitions/{}", exhibition.slug));
        let last_modified = exhibition.updated_at.format("%Y-%m-%d");

        push_url(&mut body, &location, Some(&last_modified), None);
    }

    body.push_str("</urlset>\n");

    Ok(Response::new(body)
        .with_header("content-type", "application/xml; charset=utf-8")
        .with_header("cache-control", "public, max-age=3600"))
}

fn push_url(body: &mut String, location: &str, last_modified: Option<&str>, image: Option<(&str, &str)>) {
    body.push_str("<url><loc>");
    body.push_str(&xml_escape(location));
    body.push_str("</loc>");

    if let Some(last_modified) = last_modified {
        body.push_str("<lastmod>");
        body.push_str(last_modified);
        body.push_str("</lastmod>");
    }

    if let Some((image, title)) = image {
        body.push_str("<image:image><image:loc>");
        body.push_str(&xml_escape(image));
        body.push_str("</image:loc><image:title>");
        body.push_str(&xml_escape(title));
        body.push_str("</image:title></image:image>");
    }

    body.push_str("</url>\n");
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
