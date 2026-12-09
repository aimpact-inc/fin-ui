//! The figures of a perpetual's funding, written for display.

use super::super::labels::funding;
use super::super::spec::{FundingMatrixSnapshot, FundingSnapshot};
use super::quote::{funding_clock, seconds_left};
use crate::base::Locale;
use crate::cards::portfolio::direction;
use crate::core::format::{Delta, NO_VALUE, format_signed_number, format_signed_percent};
use crate::core::funding::{ANNUALIZED_PLACES, RATE_PLACES, RateBasis, annualized_rate};
use crate::core::kline::UtcDateTime;
use crate::core::layout::{HeatGrid, LayoutError, VenueFunding, funding_grid};
use crate::core::stats::{HistogramBin, histogram_of, percentile_rank, z_score};

/// Decimal places of a z-score: `+1.8σ`.
const Z_PLACES: u8 = 1;

/// Which rate a funding view shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FundingBasis {
    /// Per settlement interval, as the venue quotes it.
    #[default]
    Interval,
    /// The simple annual rate of paying it every interval for a year.
    Annualized,
}

/// `rate_percent` per interval of `interval_hours`, in `basis`; `None` when it cannot be annualized.
#[must_use]
pub fn rate_in(rate_percent: f64, basis: FundingBasis, interval_hours: u16) -> Option<f64> {
    match basis {
        FundingBasis::Interval => Some(rate_percent),
        FundingBasis::Annualized => annualized_rate(rate_percent, interval_hours).ok(),
    }
}

/// A rate already in `basis`, signed: `+0.0100%` per interval, `+10.95%` annualized.
#[must_use]
pub fn basis_text(value: f64, basis: FundingBasis, locale: Locale) -> String {
    let places = match basis {
        FundingBasis::Interval => RATE_PLACES,
        FundingBasis::Annualized => ANNUALIZED_PLACES,
    };
    format_signed_percent(Some(value), places, locale.format())
}

/// A rate per interval written in `basis`, with its sign's direction for its color.
#[must_use]
pub fn funding_rate_text(
    rate_percent: f64,
    basis: FundingBasis,
    interval_hours: u16,
    locale: Locale,
) -> Delta {
    let value = rate_in(rate_percent, basis, interval_hours);
    Delta {
        direction: direction(value),
        text: value.map_or_else(|| NO_VALUE.to_owned(), |v| basis_text(v, basis, locale)),
    }
}

/// The date of a UTC timestamp, `2026-11-05`; blank when it does not parse.
fn date_of(time: &str) -> String {
    UtcDateTime::parse(time).map_or_else(
        || NO_VALUE.to_owned(),
        |t| format!("{:04}-{:02}-{:02}", t.year, t.month, t.day),
    )
}

/// A funding view's rates and history.
#[derive(Debug, Clone, PartialEq)]
pub struct FundingRateModel {
    /// The rate now accruing.
    pub current: Delta,
    /// The venue's estimate of the next interval.
    pub predicted: Option<Delta>,
    /// The settled rates in `basis`, oldest first; a rate that cannot be annualized is `NaN`, which a plot skips.
    pub values: Vec<f64>,
    /// The first and the last settlement's dates.
    pub span: [String; 2],
    /// The interval switch's two labels: the interval (`8h`), then annualized.
    pub bases: [String; 2],
}

/// The display texts of `snapshot` in `basis`.
#[must_use]
pub fn funding_rate_model(
    snapshot: &FundingSnapshot,
    basis: FundingBasis,
    locale: Locale,
) -> FundingRateModel {
    let hours = snapshot.interval_hours;
    let text = |rate: f64| funding_rate_text(rate, basis, hours, locale);
    let words = funding(locale);
    FundingRateModel {
        current: text(snapshot.current_rate_percent),
        predicted: snapshot.predicted_rate_percent.map(text),
        values: snapshot
            .history
            .iter()
            .map(|p| rate_in(p.rate_percent, basis, hours).unwrap_or(f64::NAN))
            .collect(),
        span: [snapshot.history.first(), snapshot.history.last()]
            .map(|p| p.map_or_else(|| NO_VALUE.to_owned(), |p| date_of(&p.time))),
        bases: [(words.interval)(hours), words.annualized.to_owned()],
    }
}

/// The time to a funding view's next settlement: a countdown from the app's time now, or the settlement's own time.
#[derive(Debug, Clone, PartialEq)]
pub struct FundingClock {
    /// Time left to the next settlement (`07:59:12`), when the app passes the time now.
    pub countdown: Option<String>,
    /// The share of the interval already passed, in `[0, 1]`, for the countdown ring; with the countdown.
    pub elapsed: Option<f32>,
    /// The next settlement's UTC time (`08:00 UTC`), when the app passes no time now.
    pub next_funding: Option<String>,
}

/// The clock of `snapshot` at `now`, the UTC timestamp the countdown counts from. The component reads no clock, so
/// without it the settlement time shows instead.
#[must_use]
pub fn funding_clock_model(snapshot: &FundingSnapshot, now: Option<&str>) -> FundingClock {
    let next = snapshot.next_funding_time.as_str();
    let (countdown, next_funding) = funding_clock(next, now);
    let interval_seconds = f64::from(snapshot.interval_hours) * 3600.0;
    let elapsed = now
        .and_then(|now| seconds_left(next, now))
        .filter(|_| interval_seconds > 0.0)
        .map(|left| (1.0 - left as f64 / interval_seconds).clamp(0.0, 1.0) as f32);
    FundingClock {
        countdown,
        elapsed,
        next_funding,
    }
}

/// The current rate against its history's distribution.
#[derive(Debug, Clone, PartialEq)]
pub struct FundingDistributionModel {
    /// Equal-width bins of the history's rates; none when the history is empty or every rate is the same.
    pub bins: Vec<HistogramBin>,
    /// The bin the current rate falls in, the first or last when it lies outside the history.
    pub current_bin: Option<usize>,
    /// The rate now accruing.
    pub current: Delta,
    /// Its percentile rank in the history (`92nd percentile`); none for an empty history.
    pub percentile: Option<String>,
    /// Its z-score against the history (`+1.8σ`); none when the history has under two rates or no spread.
    pub z_score: Option<String>,
    /// The history's lowest and highest rates.
    pub range: Option<[String; 2]>,
}

/// The distribution of `snapshot`'s history in `bins` equal-width bins, per interval, with the current rate placed
/// in it.
#[must_use]
pub fn funding_distribution_model(
    snapshot: &FundingSnapshot,
    bins: usize,
    locale: Locale,
) -> FundingDistributionModel {
    let rates: Vec<f64> = snapshot.history.iter().map(|p| p.rate_percent).collect();
    let current = snapshot.current_rate_percent;
    let histogram = histogram_of(&rates, bins).ok();
    let current_bin = histogram.as_ref().map(|h| {
        let last = h.bins().len() - 1;
        h.bins()
            .iter()
            .position(|b| current < b.upper)
            .unwrap_or(last)
    });
    let rate = |v: f64| basis_text(v, FundingBasis::Interval, locale);
    FundingDistributionModel {
        current_bin,
        current: funding_rate_text(
            current,
            FundingBasis::Interval,
            snapshot.interval_hours,
            locale,
        ),
        percentile: percentile_rank(&rates, current)
            .ok()
            .map(|p| (funding(locale).percentile)(p.round() as u8)),
        z_score: z_score(&rates, current).ok().map(|z| {
            format!(
                "{}σ",
                format_signed_number(Some(z), Z_PLACES, locale.format())
            )
        }),
        range: histogram.as_ref().map(|h| [rate(h.min()), rate(h.max())]),
        bins: histogram.map(|h| h.bins().to_vec()).unwrap_or_default(),
    }
}

/// The grid of a funding matrix snapshot, every rate restated on `basis`.
///
/// # Errors
/// As [`funding_grid`]: a rate not finite, an interval of 0 hours, or a row without one entry per venue.
pub fn funding_matrix_grid(
    snapshot: &FundingMatrixSnapshot,
    basis: RateBasis,
) -> Result<HeatGrid, LayoutError> {
    let rates: Vec<Vec<Option<VenueFunding>>> = snapshot
        .rows
        .iter()
        .map(|row| {
            row.rates
                .iter()
                .map(|cell| {
                    cell.as_ref().map(|c| VenueFunding {
                        rate_percent: c.rate_percent,
                        interval_hours: c.interval_hours,
                    })
                })
                .collect()
        })
        .collect();
    funding_grid(
        snapshot.rows.iter().map(|r| r.asset.to_string()).collect(),
        snapshot.venues.iter().map(ToString::to_string).collect(),
        &rates,
        basis,
    )
}
