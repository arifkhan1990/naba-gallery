use laravel::prelude::*;
use laravel::url;

use crate::models::Photo;

pub async fn robots() -> laravel::Result<Response> {
    let sitemap = url::to("/sitemap.xml");
    let body = format!("User-agent: *\nAllow: /\nDisallow: /admin\n\nSitemap: {sitemap}\n");

    Ok(Response::new(body).with_header("content-type", "text/plain; charset=utf-8"))
}

pub async fn sitemap() -> laravel::Result<Response> {
    let mut body = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    body.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");

    for url in [url::to("/"), url::to("/about")] {
        body.push_str(&format!("<url><loc>{url}</loc></url>\n"));
    }

    let photos = Photo::query().order_by(Photo::created_at.desc()).get().await?;

    for photo in photos {
        let url = url::to(&format!("/photos/{}", photo.slug));
        body.push_str(&format!("<url><loc>{url}</loc></url>\n"));
    }

    body.push_str("</urlset>\n");

    Ok(Response::new(body).with_header("content-type", "application/xml; charset=utf-8"))
}
