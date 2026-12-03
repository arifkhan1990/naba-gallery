use laravel::storage;
use laravel::testing::prelude::*;

use app::models::Photo;

#[laravel::test]
async fn the_dedupe_command_keeps_one_visual_duplicate(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let signature = vec![128_u8; 32 * 32];
    let first = duplicate_photo(&signature).await?;
    let second = duplicate_photo(&signature).await?;

    disk.put(&format!("{}/thumb.jpg", first.storage_path), b"first".as_slice())
        .await?;
    disk.put(&format!("{}/thumb.jpg", second.storage_path), b"second".as_slice())
        .await?;

    app.command("gallery:images:dedupe")
        .await
        .assert_successful()
        .assert_error_output_contains("Removed 1 duplicate");

    assert_eq!(Photo::query().count().await?, 1);
    Photo::find_or_fail(first.id).await?;

    Ok(())
}

async fn duplicate_photo(signature: &[u8]) -> laravel::Result<Photo> {
    let signature = signature.to_vec();

    Photo::factory()
        .state(move |photo, _| {
            photo
                .width(1600)
                .height(1200)
                .perceptual_hash(Some(1_i64))
                .difference_hash(Some(1_i64))
                .image_signature(Some(signature.clone()))
        })
        .create()
        .await
}
