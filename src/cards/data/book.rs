//! Text of the depth chart: the book as `core::book` checks it, a level's fill summary and the liquidation bands.

use super::{amount_text, count_text, crypto_price_text};
use crate::base::Locale;
use crate::cards::labels::depth;
use crate::cards::spec::{BookLevel, LiquidationLevels, OrderBookSnapshot};
use crate::core::book::{BookError, Depth, Level, PriceBand, RowSummary};
use crate::core::format::format_signed_percent;

/// The book's cumulative depth, mid and spread.
///
/// # Errors
/// The [`BookError`] of a book with no levels, a level that is not finite and positive, levels out of order, or a
/// crossed book.
pub fn book_depth(snapshot: &OrderBookSnapshot) -> Result<Depth, BookError> {
    let levels = |levels: &[BookLevel]| -> Vec<Level> {
        levels
            .iter()
            .map(|l| Level {
                price: l.price,
                quantity: l.quantity,
            })
            .collect()
    };
    Depth::new(&levels(&snapshot.bids), &levels(&snapshot.asks))
}

/// The price bands of `levels`, in tool order.
#[must_use]
pub fn liquidation_bands(levels: &LiquidationLevels) -> Vec<PriceBand> {
    levels
        .levels
        .iter()
        .map(|l| PriceBand {
            low: l.low,
            high: l.high,
            size: l.size,
        })
        .collect()
}

/// An estimated liquidation size, shortened in the locale's scales, with its asset (`12.5M USDT`, `1,250万 USDT`).
#[must_use]
pub fn liquidation_size_text(levels: &LiquidationLevels, size: f64, locale: Locale) -> String {
    format!("{} {}", count_text(Some(size), locale), levels.size_asset)
}

/// A level's distance from the mid, a fraction (`-0.00123`), as a signed percent to two places (`-0.12%`): the
/// best levels sit a hair from the mid, which `Measure::Percent`'s `<0.01%` floor would write without its side.
#[must_use]
pub fn distance_text(distance: Option<f64>, locale: Locale) -> String {
    format_signed_percent(distance.map(|d| d * 100.0), 2, locale.format())
}

/// The texts of filling a side through one level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookRowText {
    /// The side's label.
    pub side: &'static str,
    /// The level's price.
    pub price: String,
    /// Its distance from the mid; nothing for a one-sided book.
    pub distance: String,
    /// The average fill price through the level.
    pub average_price: String,
    /// The size through the level, with the base asset (`3.25 BTC`).
    pub base: String,
    /// The value through the level, with the quote asset (`316,560 USDT`).
    pub quote: String,
}

/// The texts of `summary`, prices to the book's significant digits and sizes to its decimals.
#[must_use]
pub fn book_row_text(
    snapshot: &OrderBookSnapshot,
    summary: &RowSummary,
    locale: Locale,
) -> BookRowText {
    let price = |value| crypto_price_text(Some(value), snapshot.price_digits, locale);
    let pair = &snapshot.pair;
    BookRowText {
        side: depth(locale).side(summary.side),
        price: price(summary.price),
        distance: distance_text(summary.distance, locale),
        average_price: price(summary.average_price),
        base: format!(
            "{} {}",
            amount_text(Some(summary.cum_base), snapshot.base_decimals, locale),
            pair.base
        ),
        quote: format!(
            "{} {}",
            amount_text(Some(summary.cum_quote), snapshot.quote_decimals, locale),
            pair.quote
        ),
    }
}
