//! Derivatives account views: the margin-usage level, a performance curve's period window and the rows its
//! maximum drawdown spans.

use crate::core::stats::{Date, ReturnSeries, StatsError, max_drawdown};

/// Margin usage, in percent, from which the usage bar warns and from which it shows danger.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarginThresholds {
    /// Usage at or above this percentage warns. Default: `50.0`.
    pub warning: f64,
    /// Usage at or above this percentage shows danger. Default: `80.0`.
    pub danger: f64,
}

impl Default for MarginThresholds {
    fn default() -> Self {
        Self {
            warning: 50.0,
            danger: 80.0,
        }
    }
}

/// How close an account's margin usage is to liquidation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarginLevel {
    /// Below the warning threshold.
    Normal,
    /// At or above the warning threshold, below the danger threshold.
    Warning,
    /// At or above the danger threshold.
    Danger,
}

/// The level of `usage_percent` against `thresholds`. The danger threshold wins when both are crossed.
#[must_use]
pub fn margin_level(usage_percent: f64, thresholds: MarginThresholds) -> MarginLevel {
    if usage_percent >= thresholds.danger {
        MarginLevel::Danger
    } else if usage_percent >= thresholds.warning {
        MarginLevel::Warning
    } else {
        MarginLevel::Normal
    }
}

/// The index of the first of ascending `dates` inside the trailing `days`-day window ending at the last date
/// (the last date and the `days - 1` days before it); `0` for the whole series (`None`) or no dates.
#[must_use]
pub fn period_start(dates: &[Date], days: Option<u32>) -> usize {
    let (Some(days), Some(&last)) = (days, dates.last()) else {
        return 0;
    };
    dates
        .iter()
        .position(|&date| date.days_until(last) < i64::from(days))
        .unwrap_or(0)
}

/// The maximum drawdown of a curve: the rows of its peak and trough, and its depth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawdownInterval {
    /// Row of the high before the fall.
    pub peak: usize,
    /// Row of the lowest point of the fall.
    pub trough: usize,
    /// Depth as a negative fraction (`-0.25` for -25%).
    pub value: f64,
}

/// The maximum drawdown of an account value curve, as [`max_drawdown`] finds it on the compounded returns
/// between consecutive `values` (the first date's return is `0`, so the curve starts at its own first value).
/// `None` when the curve never falls below a previous high.
///
/// # Errors
/// - [`StatsError::MismatchedLengths`], [`StatsError::EmptySeries`], [`StatsError::UnsortedDates`] if `dates`
///   and `values` are not the same non-empty length or `dates` are not strictly ascending.
/// - [`StatsError::NonFiniteValue`] or [`StatsError::NonPositiveWealth`] if a value is not finite and positive.
pub fn drawdown_interval(
    dates: &[Date],
    values: &[f64],
) -> Result<Option<DrawdownInterval>, StatsError> {
    if let Some(index) = values.iter().position(|&v| !(v.is_finite() && v > 0.0)) {
        return Err(if values[index].is_finite() {
            StatsError::NonPositiveWealth { index }
        } else {
            StatsError::NonFiniteValue { index }
        });
    }
    let returns = values
        .first()
        .map(|_| 0.0)
        .into_iter()
        .chain(values.windows(2).map(|pair| pair[1] / pair[0] - 1.0))
        .collect();
    let series = ReturnSeries::new(dates.to_vec(), returns)?;
    let worst = max_drawdown(&series)?;
    if worst.value == 0.0 {
        return Ok(None);
    }
    let index = |date: Date| dates.iter().position(|&d| d == date);
    // The first return is 0, so wealth reaches its starting high on the first date and a peak always exists.
    Ok(worst
        .peak_date
        .and_then(index)
        .zip(index(worst.trough_date))
        .map(|(peak, trough)| DrawdownInterval {
            peak,
            trough,
            value: worst.value,
        }))
}
