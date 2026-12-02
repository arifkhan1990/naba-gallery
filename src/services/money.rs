use serde::Serialize;

use crate::config::Money;

#[derive(Clone, Debug, Serialize)]
pub struct Settings {
    pub currency: String,
    pub usd_rate: f64,
    pub platform_fee_percent: i32,
    pub min_withdrawal_cents: i64,
    pub demo_topups: bool,
}

pub fn settings() -> Settings {
    let config = laravel::config();
    let money = config.section::<Money>();

    Settings {
        currency: money.base_currency().to_owned(),
        usd_rate: money.usd_rate,
        platform_fee_percent: money.platform_fee_percent,
        min_withdrawal_cents: money.min_withdrawal_cents,
        demo_topups: money.demo_topups_enabled(),
    }
}

pub fn format_money(cents: i64, currency: &str) -> String {
    let symbol = match currency.to_ascii_uppercase().as_str() {
        "BDT" => "৳",
        "USD" => "$",
        _ => "",
    };
    let negative = cents < 0;
    let absolute = cents.unsigned_abs();
    let whole = absolute / 100;
    let fraction = absolute % 100;
    let whole = grouped(whole);

    format!("{}{symbol}{whole}.{fraction:02}", if negative { "-" } else { "" })
}

pub fn format_money_both(cents: i64, currency: &str, usd_rate: f64) -> String {
    let primary = format_money(cents, currency);

    if currency.eq_ignore_ascii_case("BDT") && usd_rate > 0.0 {
        let usd_cents = (cents as f64 / usd_rate).round() as i64;
        let approx = format_money(usd_cents, "USD");

        return format!("{primary} (~{approx})");
    }

    primary
}

pub fn usd_cents(cents: i64, usd_rate: f64) -> i64 {
    if usd_rate <= 0.0 {
        return 0;
    }

    (cents as f64 / usd_rate).round() as i64
}

fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);

    for (index, character) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }

        grouped.push(character);
    }

    grouped
}
