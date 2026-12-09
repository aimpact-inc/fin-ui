//! The figures of a crypto quote, written for display.

use super::super::labels::quote_labels;
use super::super::spec::{CryptoQuoteSnapshot, Pair};
use super::relative_change;
use crate::base::Locale;
use crate::core::format::{
    AmountUnit, Comparison, Delta, Figure, Measure, format_difference, format_figure,
    format_signed_percent,
};
use crate::core::kline::UtcDateTime;

/// Decimal places of a funding rate in percent: `+0.0100%`.
pub(crate) const FUNDING_PLACES: u8 = 4;

/// A crypto quote's display texts. Each `Option` is a field the snapshot may leave out; `None` renders nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuoteModel {
    /// `BASE/QUOTE`.
    pub pair: String,
    /// The venue, as the tool named it.
    pub venue: String,
    /// The contract kind, with a future's expiry after it when given.
    pub contract: String,
    /// Last price.
    pub last: String,
    /// Change over the rolling 24 hours, in price.
    pub change: Delta,
    /// Change over the rolling 24 hours, in percent.
    pub change_percent: Delta,
    /// 24h high.
    pub high: String,
    /// 24h low.
    pub low: String,
    /// 24h volume with the base asset code.
    pub base_volume: String,
    /// 24h volume with the quote asset code.
    pub quote_volume: String,
    /// Mark price.
    pub mark: Option<String>,
    /// Index price.
    pub index: Option<String>,
    /// Funding rate, `+0.0100%`.
    pub funding: Option<String>,
    /// Time left to the next funding (`07:59:12`), when the app passes the time now.
    pub countdown: Option<String>,
    /// The next funding's UTC time (`08:00 UTC`), when the app passes no time now.
    pub next_funding: Option<String>,
    /// Open interest with the quote asset code.
    pub open_interest: Option<String>,
}

/// `BASE/QUOTE`.
#[must_use]
pub fn pair_text(pair: &Pair) -> String {
    format!("{}/{}", pair.base, pair.quote)
}

/// Whole seconds from `now` to `next`, two UTC timestamps (`YYYY-MM-DDTHH:MM:SSZ`), `0` once `next` has passed;
/// `None` when either does not parse.
pub(crate) fn seconds_left(next: &str, now: &str) -> Option<i64> {
    let left = UtcDateTime::parse(next)?.unix_seconds() - UtcDateTime::parse(now)?.unix_seconds();
    Some(left.max(0))
}

/// The time from `now` to `next`, two UTC timestamps (`YYYY-MM-DDTHH:MM:SSZ`), as `HH:MM:SS`; hours past a day keep
/// counting (`26:00:00`). A time already passed reads `00:00:00`. `None` when either does not parse.
#[must_use]
pub fn countdown(next: &str, now: &str) -> Option<String> {
    let left = seconds_left(next, now)?;
    Some(format!(
        "{:02}:{:02}:{:02}",
        left / 3600,
        left % 3600 / 60,
        left % 60
    ))
}

/// The next funding at `next` as either a countdown from `now` (`07:59:12`) or, without a time now, its own UTC time
/// (`08:00 UTC`): a countdown frozen at the data's time would go wrong while the screen stays open.
pub(crate) fn funding_clock(next: &str, now: Option<&str>) -> (Option<String>, Option<String>) {
    match now {
        Some(now) => (countdown(next, now), None),
        None => (
            None,
            UtcDateTime::parse(next).map(|t| format!("{:02}:{:02} UTC", t.hour, t.minute)),
        ),
    }
}

/// The display texts of `snapshot`. `now` is the UTC timestamp the next-funding countdown counts from: the component
/// reads no clock, and a countdown frozen at the quote's time would go wrong while the screen stays open, so without
/// it the funding time itself shows.
#[must_use]
pub fn quote_model(
    snapshot: &CryptoQuoteSnapshot,
    now: Option<&str>,
    locale: Locale,
) -> QuoteModel {
    let format = locale.format();
    let digits = |n: u16| u8::try_from(n).expect("Host-bounded digit count");
    let price_measure = Measure::Price {
        sig_digits: digits(snapshot.price_digits),
    };
    let price = |value: f64| format_figure(Figure::new(price_measure, Some(value)), format);
    let in_quote = |value: f64| {
        let amount = format_figure(
            Figure::new(Measure::Amount(AmountUnit::One), Some(value)),
            format,
        );
        format!("{amount} {}", snapshot.pair.quote)
    };
    let pair = &snapshot.pair;
    let contract = quote_labels(locale).contract(pair.contract);
    let (countdown, next_funding) = match snapshot.next_funding_time.as_deref() {
        Some(next) => funding_clock(next, now),
        None => (None, None),
    };
    QuoteModel {
        pair: pair_text(pair),
        venue: pair.venue.to_string(),
        contract: match &pair.expiry {
            Some(expiry) => format!("{contract} {expiry}"),
            None => contract.to_owned(),
        },
        last: price(snapshot.last),
        change: format_difference(
            Comparison::new(price_measure, Some(snapshot.last), Some(snapshot.open_24h)),
            format,
        ),
        change_percent: relative_change(&[Some(snapshot.open_24h), Some(snapshot.last)], 1, locale),
        high: price(snapshot.high_24h),
        low: price(snapshot.low_24h),
        base_volume: format!(
            "{} {}",
            format_figure(
                Figure::new(
                    Measure::Quantity {
                        decimals: digits(snapshot.base_decimals)
                    },
                    Some(snapshot.base_volume_24h)
                ),
                format
            ),
            pair.base
        ),
        quote_volume: in_quote(snapshot.quote_volume_24h),
        mark: snapshot.mark.map(price),
        index: snapshot.index.map(price),
        funding: snapshot
            .funding_rate_percent
            .map(|rate| format_signed_percent(Some(rate), FUNDING_PLACES, format)),
        countdown,
        next_funding,
        open_interest: snapshot.open_interest.map(in_quote),
    }
}
