use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct GalleryAdmin {
    #[env("ADMIN_EMAIL", default = "admin@naba.gallery")]
    pub email: String,
    #[env("ADMIN_PASSWORD", default = "password")]
    pub password: String,
}
