use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Merch {
    /// Turns the print-on-demand storefront on or off without removing its data.
    #[env("MERCH_ENABLED", default = "true")]
    pub enabled: String,
    /// The default artist royalty when a photographer enables merchandising.
    #[env("MERCH_DEFAULT_ROYALTY_PERCENT", default = 15)]
    pub default_royalty_percent: i32,
    /// The largest quantity a single order may contain.
    #[env("MERCH_MAX_QUANTITY", default = 10)]
    pub max_quantity: i32,
    /// Resolution used when composing print-ready artwork.
    #[env("MERCH_PRINT_DPI", default = 300)]
    pub print_dpi: i32,
    /// The disk that holds private print-ready files.
    #[env("MERCH_PRINT_DISK", default = "gallery-originals")]
    pub print_disk: String,
    /// Gelato's API key. When empty, global orders stay queued for manual release.
    #[env("MERCH_GELATO_API_KEY")]
    pub gelato_api_key: Option<String>,
    #[env("MERCH_GELATO_BASE_URL", default = "https://order.gelatoapis.com/v4")]
    pub gelato_base_url: String,
    /// Printful's API key. When empty, global orders stay queued for manual release.
    #[env("MERCH_PRINTFUL_API_KEY")]
    pub printful_api_key: Option<String>,
    /// Shared secret used by print-partner webhooks.
    #[env("MERCH_WEBHOOK_SECRET")]
    pub webhook_secret: Option<String>,
    #[env("MERCH_PRINTFUL_BASE_URL", default = "https://api.printful.com")]
    pub printful_base_url: String,
}

impl Merch {
    pub fn enabled(&self) -> bool {
        matches!(
            self.enabled.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    }

    pub fn royalty_percent(&self) -> i32 {
        self.default_royalty_percent.clamp(0, 60)
    }

    pub fn max_quantity(&self) -> i32 {
        self.max_quantity.clamp(1, 50)
    }

    pub fn print_dpi(&self) -> i32 {
        self.print_dpi.clamp(72, 600)
    }

    pub fn gelato_base(&self) -> String {
        self.gelato_base_url.trim_end_matches('/').to_owned()
    }

    pub fn printful_base(&self) -> String {
        self.printful_base_url.trim_end_matches('/').to_owned()
    }

    pub fn gelato_configured(&self) -> bool {
        self.gelato_api_key.as_deref().is_some_and(|key| !key.trim().is_empty())
    }

    pub fn webhook_secret(&self) -> Option<&str> {
        self.webhook_secret
            .as_deref()
            .map(str::trim)
            .filter(|secret| !secret.is_empty())
    }

    pub fn printful_configured(&self) -> bool {
        self.printful_api_key
            .as_deref()
            .is_some_and(|key| !key.trim().is_empty())
    }
}
