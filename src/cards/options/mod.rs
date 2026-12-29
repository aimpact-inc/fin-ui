//! The option cards: a T-shaped chain and one contract's sensitivities. Each is the body of its widget: the app's
//! frame holds the title and the date.

pub mod chain;
pub mod gamma;
pub mod greeks;
pub mod labels;
pub mod spec;

use nsh_core::prelude::*;

use crate::base::Locale;
use crate::core::format::{NO_VALUE, format_fixed};

/// An expiry as the switch names it: `12-30 · 25d`.
pub fn expiry_label(date: &str, days: u32, locale: Locale) -> SharedString {
    let short = date.get(5..10).unwrap_or(date);
    format!("{short} · {}", (labels::option_labels(locale).days)(days)).into()
}

/// A figure to exactly `places` decimals, its `−` kept.
pub fn decimals(value: Option<f64>, places: u8, locale: Locale) -> String {
    format_fixed(value, places, false, locale.format())
}

/// A percent to exactly `places` decimals: `4.9%`.
pub fn fixed_percent(value: Option<f64>, places: u8, locale: Locale) -> String {
    value.map_or_else(
        || NO_VALUE.to_owned(),
        |v| format!("{}%", format_fixed(Some(v), places, false, locale.format())),
    )
}

/// An implied volatility to one decimal, so a column lines up: `30.7%`.
pub fn iv_text(value: Option<f64>, locale: Locale) -> String {
    fixed_percent(value, 1, locale)
}
