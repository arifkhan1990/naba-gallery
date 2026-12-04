use laravel::config::Section;
use serde::Serialize;

#[derive(Debug, Clone, Section, Serialize)]
pub struct Money {
    /// The ledger currency. Every stored amount is an integer in this currency's minor unit.
    #[env("MONEY_CURRENCY", default = "BDT")]
    pub currency: String,
    /// Display-only rate: how many BDT one US dollar buys.
    #[env("MONEY_USD_RATE", default = 120.0)]
    pub usd_rate: f64,
    /// The platform's commission on every settled sale, as a percentage.
    #[env("MONEY_PLATFORM_FEE_PERCENT", default = 10)]
    pub platform_fee_percent: i32,
    /// The smallest withdrawal a seller may request.
    #[env("MONEY_MIN_WITHDRAWAL_CENTS", default = 50000)]
    pub min_withdrawal_cents: i64,
    /// Adds a local-only "demo top-up" button so auctions can be tried without a gateway.
    #[env("MONEY_DEMO_TOPUPS", default = "false")]
    pub demo_topups: String,
    /// Requires an approved identity profile before a withdrawal can be requested.
    #[env("MONEY_REQUIRE_KYC", default = "false")]
    pub require_kyc: String,
    /// Withdrawals at or above this amount are flagged for enhanced review.
    #[env("MONEY_AML_REVIEW_CENTS", default = 10000000)]
    pub aml_review_cents: i64,
}

impl Money {
    pub fn base_currency(&self) -> &str {
        let currency = self.currency.trim();

        if currency.is_empty() { "BDT" } else { currency }
    }

    pub fn fee_cents(&self, amount_cents: i64, fee_percent: i32) -> i64 {
        let percent = if fee_percent < 0 {
            self.platform_fee_percent.clamp(0, 100)
        } else {
            fee_percent.clamp(0, 100)
        };

        amount_cents.saturating_mul(i64::from(percent)) / 100
    }

    pub fn kyc_required(&self) -> bool {
        matches!(
            self.require_kyc.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    }

    pub fn demo_topups_enabled(&self) -> bool {
        matches!(
            self.demo_topups.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    }
}
