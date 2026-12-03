use laravel::http::{Next, Request, Response, middleware};

#[middleware]
pub async fn cache_public_assets(request: Request, next: Next) -> Response {
    let path = request.uri().path();
    let cacheable = path.starts_with("/build/");
    let brand = path.starts_with("/brand/");
    let response = next.run(request).await;

    if response.status().is_success() {
        if cacheable {
            return response.with_header("cache-control", "public, max-age=31536000, immutable");
        }

        if brand {
            return response.with_header("cache-control", "public, max-age=604800");
        }
    }

    response
}
