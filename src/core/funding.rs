//! Perpetual funding math: a rate's annualized carry, and the funding a position paid or received over a window.
//!
//! Rates are in percent, as venues quote them (`0.01` is 0.01% per interval). Crypto trades every day of the year, so
//! annualization counts [`CRYPTO_DAYS_PER_YEAR`], not the equity calendar's trading days.

use crate::core::stats::StatsError;

/// Days per year of a market that never closes.
pub const CRYPTO_DAYS_PER_YEAR: f64 = 365.0;

/// Decimal places a funding rate per settlement interval is read at: `+0.0100%`.
pub const RATE_PLACES: u8 = 4;
/// Decimal places an annualized funding rate is read at: `+10.95%`.
pub const ANNUALIZED_PLACES: u8 = 2;

/// The settlement interval [`RateBasis::Per8h`] restates a rate on: the most common venue interval.
const BASIS_HOURS: u16 = 8;

/// One basis on which rates of venues settling on different intervals compare: `0.01` every 8 hours and `0.00125`
/// every hour are the same carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RateBasis {
    /// The simple annual rate, as [`annualized_rate`] gives it.
    #[default]
    Annualized,
    /// The rate the same carry pays every 8 hours.
    Per8h,
}

impl RateBasis {
    /// `rate_percent` paid every `interval_hours`, restated on this basis.
    ///
    /// # Errors
    /// As [`annualized_rate`]: `interval_hours` is 0 or `rate_percent` is not finite.
    pub fn rate(self, rate_percent: f64, interval_hours: u16) -> Result<f64, StatsError> {
        let annual = annualized_rate(rate_percent, interval_hours)?;
        match self {
            Self::Annualized => Ok(annual),
            Self::Per8h => Ok(annual / settlements_per_year(BASIS_HOURS)?),
        }
    }

    /// The decimal places a rate on this basis is read at.
    #[must_use]
    pub const fn places(self) -> u8 {
        match self {
            Self::Annualized => ANNUALIZED_PLACES,
            Self::Per8h => RATE_PLACES,
        }
    }
}

/// How many times a year a funding of every `interval_hours` settles: `365 × 24 / interval_hours`.
///
/// # Errors
/// [`StatsError::InvalidParameter`] if `interval_hours` is 0.
pub fn settlements_per_year(interval_hours: u16) -> Result<f64, StatsError> {
    if interval_hours == 0 {
        return Err(StatsError::InvalidParameter {
            name: "interval_hours",
            reason: "must be at least 1",
        });
    }
    Ok(CRYPTO_DAYS_PER_YEAR * 24.0 / f64::from(interval_hours))
}

/// The simple (not compounded) annual rate of `rate_percent` paid every `interval_hours`, in percent, as venues quote
/// a funding APR: `0.01` every 8 hours is `10.95`.
///
/// # Errors
/// - [`StatsError::InvalidParameter`] if `interval_hours` is 0 or `rate_percent` is not finite.
pub fn annualized_rate(rate_percent: f64, interval_hours: u16) -> Result<f64, StatsError> {
    if !rate_percent.is_finite() {
        return Err(StatsError::InvalidParameter {
            name: "rate_percent",
            reason: "must be finite",
        });
    }
    Ok(rate_percent * settlements_per_year(interval_hours)?)
}

/// Which way a position faces, for the side of each funding payment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Pays a positive rate, receives a negative one.
    Long,
    /// Receives a positive rate, pays a negative one.
    Short,
}

/// A settled funding: when it settled and its rate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settlement {
    /// Settlement time in Unix seconds (as `UtcDateTime::unix_seconds` gives it).
    pub time: i64,
    /// The settled rate in percent (`0.01` is 0.01%).
    pub rate_percent: f64,
}

/// The funding a position of `notional` (a magnitude in the settlement asset) facing `side` paid or received over the
/// window `(from, to]`: each settlement after `from` and up to and including `to` counts, so a position opened at
/// `from` and still held at `to` pays the settlements in between and the one at `to`. Positive is received, negative
/// paid: a long pays a positive rate. No settlement in the window sums to 0.
///
/// # Errors
/// - [`StatsError::InvalidParameter`] if `notional` is negative or not finite, `from` is after `to`, or the
///   settlement times are not strictly ascending.
/// - [`StatsError::NonFiniteValue`] if a settlement's rate is `NaN` or infinite.
pub fn cumulative_funding(
    settlements: &[Settlement],
    side: Side,
    notional: f64,
    from: i64,
    to: i64,
) -> Result<f64, StatsError> {
    if !notional.is_finite() || notional < 0.0 {
        return Err(StatsError::InvalidParameter {
            name: "notional",
            reason: "must be finite and at least 0",
        });
    }
    if from > to {
        return Err(StatsError::InvalidParameter {
            name: "from",
            reason: "must not be after `to`",
        });
    }
    if settlements.windows(2).any(|w| w[1].time <= w[0].time) {
        return Err(StatsError::InvalidParameter {
            name: "settlements",
            reason: "times must be strictly ascending",
        });
    }
    if let Some(index) = settlements.iter().position(|s| !s.rate_percent.is_finite()) {
        return Err(StatsError::NonFiniteValue { index });
    }
    let paid = match side {
        Side::Long => -1.0,
        Side::Short => 1.0,
    };
    Ok(settlements
        .iter()
        .filter(|s| from < s.time && s.time <= to)
        .fold(0.0, |sum, s| sum + paid * notional * s.rate_percent / 100.0))
}
