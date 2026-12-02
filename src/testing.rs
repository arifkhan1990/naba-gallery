use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("GALLERY_ORIGINALS_DISK", "public"),
            ("PAYMENTS_SANDBOX", "true"),
            ("PAYMENTS_PROVIDERS", "bkash,sslcommerz,stripe"),
            ("BKASH_MODE", "sandbox"),
            ("BKASH_APP_KEY", ""),
            ("BKASH_APP_SECRET", ""),
            ("BKASH_USERNAME", ""),
            ("BKASH_PASSWORD", ""),
            ("SSLCOMMERZ_MODE", "sandbox"),
            ("SSLCOMMERZ_STORE_ID", ""),
            ("SSLCOMMERZ_STORE_PASSWORD", ""),
            ("STRIPE_MODE", "test"),
            ("STRIPE_SECRET_KEY", ""),
            ("STRIPE_CURRENCY", "USD"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("STRIPE_WEBHOOK_SECRET", "whsec_test"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}
