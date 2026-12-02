use laravel::config::filesystems::{Filesystems, LocalDisk, S3Disk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    filesystems.add_disk("gallery-originals", LocalDisk::new("storage/app/originals"));

    if let Some(bucket) = env
        .get::<String>("GALLERY_ORIGINALS_S3_BUCKET")
        .filter(|bucket| !bucket.trim().is_empty())
    {
        let region = env
            .get::<String>("GALLERY_ORIGINALS_S3_REGION")
            .or_else(|| env.get::<String>("AWS_DEFAULT_REGION"))
            .unwrap_or_else(|| "us-east-1".to_owned());
        let mut disk = S3Disk::new(bucket, region);

        if let (Some(key), Some(secret)) = (
            env.get::<String>("GALLERY_ORIGINALS_S3_KEY"),
            env.get::<String>("GALLERY_ORIGINALS_S3_SECRET"),
        ) {
            disk = disk.credentials(key, secret);
        }

        if let Some(endpoint) = env
            .get::<String>("GALLERY_ORIGINALS_S3_ENDPOINT")
            .filter(|endpoint| !endpoint.trim().is_empty())
        {
            disk = disk.endpoint(endpoint);
        }

        if env.get::<bool>("GALLERY_ORIGINALS_S3_PATH_STYLE").unwrap_or(false) {
            disk = disk.path_style();
        }

        filesystems.add_disk("gallery-originals-s3", disk);
    }

    filesystems
}
