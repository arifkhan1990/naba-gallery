use laravel::testing::prelude::*;

#[laravel::test]
async fn legal_pages_are_public_and_render(app: Application) -> laravel::Result<()> {
    app.get("/legal")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Legal/Index");

    for (path, component) in [
        ("/terms", "Legal/Document"),
        ("/privacy", "Legal/Document"),
        ("/acceptable-use", "Legal/Document"),
        ("/copyright", "Legal/Document"),
        ("/auction-rules", "Legal/Document"),
        ("/wallet-policy", "Legal/Document"),
        ("/exhibition-rules", "Legal/Document"),
        ("/cookies", "Legal/Document"),
    ] {
        app.get(path).await.assert_ok().assert_inertia().component(component);
    }

    Ok(())
}

#[laravel::test]
async fn legal_pages_are_listed_in_the_sitemap(app: Application) -> laravel::Result<()> {
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_see("/terms")
        .assert_see("/privacy")
        .assert_see("/acceptable-use")
        .assert_see("/copyright")
        .assert_see("/auction-rules")
        .assert_see("/wallet-policy")
        .assert_see("/exhibition-rules")
        .assert_see("/cookies");

    Ok(())
}
