use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Payments {
    /// When true, gateways without credentials fall back to the local sandbox checkout page.
    #[env("PAYMENTS_SANDBOX", default = "false")]
    pub sandbox: String,
    #[env("PAYMENTS_PROVIDERS", default = "bkash,sslcommerz,stripe")]
    pub providers: String,

    #[env("BKASH_MODE", default = "sandbox")]
    pub bkash_mode: String,
    #[env("BKASH_BASE_URL")]
    pub bkash_base_url: Option<String>,
    #[env("BKASH_APP_KEY")]
    pub bkash_app_key: Option<String>,
    #[env("BKASH_APP_SECRET")]
    pub bkash_app_secret: Option<String>,
    #[env("BKASH_USERNAME")]
    pub bkash_username: Option<String>,
    #[env("BKASH_PASSWORD")]
    pub bkash_password: Option<String>,

    #[env("SSLCOMMERZ_MODE", default = "sandbox")]
    pub sslcommerz_mode: String,
    #[env("SSLCOMMERZ_BASE_URL")]
    pub sslcommerz_base_url: Option<String>,
    #[env("SSLCOMMERZ_STORE_ID")]
    pub sslcommerz_store_id: Option<String>,
    #[env("SSLCOMMERZ_STORE_PASSWORD")]
    pub sslcommerz_store_password: Option<String>,

    #[env("STRIPE_MODE", default = "test")]
    pub stripe_mode: String,
    #[env("STRIPE_SECRET_KEY")]
    pub stripe_secret_key: Option<String>,
    #[env("STRIPE_WEBHOOK_SECRET")]
    pub stripe_webhook_secret: Option<String>,
    #[env("STRIPE_CURRENCY", default = "USD")]
    pub stripe_currency: String,
    #[env("STRIPE_BASE_URL", default = "https://api.stripe.com")]
    pub stripe_base_url: String,
}

impl Payments {
    pub fn sandbox_enabled(&self) -> bool {
        matches!(
            self.sandbox.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    }

    pub fn provider_slugs(&self) -> Vec<String> {
        self.providers
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| value.to_ascii_lowercase())
            .collect()
    }

    pub fn bkash_configured(&self) -> bool {
        self.bkash_app_key.as_deref().is_some_and(not_empty)
            && self.bkash_app_secret.as_deref().is_some_and(not_empty)
            && self.bkash_username.as_deref().is_some_and(not_empty)
            && self.bkash_password.as_deref().is_some_and(not_empty)
    }

    pub fn sslcommerz_configured(&self) -> bool {
        self.sslcommerz_store_id.as_deref().is_some_and(not_empty)
            && self.sslcommerz_store_password.as_deref().is_some_and(not_empty)
    }

    pub fn stripe_configured(&self) -> bool {
        self.stripe_secret_key.as_deref().is_some_and(not_empty)
    }

    pub fn bkash_base(&self) -> String {
        self.bkash_base_url
            .clone()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| {
                if self.bkash_mode.eq_ignore_ascii_case("live") {
                    "https://tokenized.pay.bka.sh/v1.2.0-beta".to_owned()
                } else {
                    "https://tokenized.sandbox.bka.sh/v1.2.0-beta".to_owned()
                }
            })
            .trim_end_matches('/')
            .to_owned()
    }

    pub fn sslcommerz_base(&self) -> String {
        self.sslcommerz_base_url
            .clone()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| {
                if self.sslcommerz_mode.eq_ignore_ascii_case("live") {
                    "https://securepay.sslcommerz.com".to_owned()
                } else {
                    "https://sandbox.sslcommerz.com".to_owned()
                }
            })
            .trim_end_matches('/')
            .to_owned()
    }

    pub fn stripe_base(&self) -> String {
        self.stripe_base_url.trim_end_matches('/').to_owned()
    }

    pub fn stripe_currency(&self) -> String {
        let currency = self.stripe_currency.trim();

        if currency.is_empty() {
            "USD".to_owned()
        } else {
            currency.to_ascii_uppercase()
        }
    }

    pub fn provider_mode(&self, provider: crate::models::PaymentProvider) -> &'static str {
        match provider {
            crate::models::PaymentProvider::Bkash => {
                if self.bkash_mode.eq_ignore_ascii_case("live") {
                    "live"
                } else {
                    "sandbox"
                }
            }
            crate::models::PaymentProvider::Sslcommerz => {
                if self.sslcommerz_mode.eq_ignore_ascii_case("live") {
                    "live"
                } else {
                    "sandbox"
                }
            }
            crate::models::PaymentProvider::Stripe => {
                if self.stripe_mode.eq_ignore_ascii_case("live") {
                    "live"
                } else {
                    "test"
                }
            }
        }
    }
}

fn not_empty(value: &str) -> bool {
    !value.trim().is_empty()
}
