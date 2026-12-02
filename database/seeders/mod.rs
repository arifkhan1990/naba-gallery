use laravel::db::seeder;
use laravel::model::{create, update};

use crate::config::services::GalleryAdmin;
use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let config = laravel::config();
    let admin = config.section::<GalleryAdmin>();

    let mut user = User::first_or_create(
        User::email.eq(&admin.email),
        create!(User {
            name: "Gallery Admin",
            email: Some(admin.email.clone()),
            phone: None::<String>,
            password: &admin.password,
            is_admin: true,
            ..
        }),
    )
    .await?;

    if !user.is_admin {
        update!(user { is_admin: true }).await?;
    }

    Ok(())
}
