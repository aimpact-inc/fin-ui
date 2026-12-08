use super::metrics::{periodic_risk_free, sharpe_slice, volatility_slice};
use super::series::validate_periods;
use super::{Date, ReturnSeries, StatsError};

/// A single dated observation of a trailing rolling statistic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RollingPoint {
    /// End date of the rolling window (inclusive).
    pub date: Date,
    /// Statistic value computed over the trailing `window` observations ending on `date`.
    pub value: f64,
}

fn validate_window(len: usize, window: usize) -> Result<(), StatsError> {
    if window < 2 {
        return Err(StatsError::InvalidParameter {
            name: "window",
            reason: "must be at least 2 for sample dispersion statistics",
        });
    }
    if window > len {
        return Err(StatsError::InsufficientData {
            required: window,
            actual: len,
        });
    }
    Ok(())
}

/// Computes trailing rolling annualized volatility over `window` periods.
///
/// # Definition
/// For each end index `i` in `(window - 1)..N`, computes
/// `std(r[i + 1 - window ..= i], ddof=1) * sqrt(periods_per_year)`
/// dated at `dates[i]`.
///
/// Citation: Hull, J. C. (2018), *Options, Futures, and Other Derivatives* (10th ed.), Ch. 15.
///
/// # Errors
/// - [`StatsError::InvalidParameter`] if `window < 2` or `periods_per_year` is invalid.
/// - [`StatsError::InsufficientData`] if `series.len() < window`.
pub fn rolling_volatility(
    series: &ReturnSeries,
    window: usize,
    periods_per_year: f64,
) -> Result<Vec<RollingPoint>, StatsError> {
    validate_periods(periods_per_year)?;
    validate_window(series.len(), window)?;

    let dates = series.dates();
    let returns = series.returns();
    let mut out = Vec::with_capacity(returns.len() - window + 1);
    for end in (window - 1)..returns.len() {
        let slice = &returns[(end + 1 - window)..=end];
        let val = volatility_slice(slice, periods_per_year)?;
        out.push(RollingPoint {
            date: dates[end],
            value: val,
        });
    }
    Ok(out)
}

/// Computes trailing rolling annualized Sharpe ratio over `window` periods.
///
/// # Definition
/// Uses geometric per-period risk-free rate `r_{f,p} = (1 + r_f)^(1 / P) - 1`.
/// For each end index `i` in `(window - 1)..N`, computes
/// `(mean(r_win - r_{f,p}) / std(r_win, ddof=1)) * sqrt(periods_per_year)`
/// dated at `dates[i]`.
///
/// Citation: Sharpe, W. F. (1994), "The Sharpe Ratio", *Journal of Portfolio Management*,
/// 21(1), 49–58.
///
/// # Errors
/// - [`StatsError::InvalidParameter`] if `window < 2`, `risk_free_rate` is invalid,
///   or `periods_per_year` is invalid.
/// - [`StatsError::InsufficientData`] if `series.len() < window`.
/// - [`StatsError::ZeroVariance`] if any rolling window has zero sample variance.
pub fn rolling_sharpe(
    series: &ReturnSeries,
    risk_free_rate: f64,
    window: usize,
    periods_per_year: f64,
) -> Result<Vec<RollingPoint>, StatsError> {
    let rf_period = periodic_risk_free(risk_free_rate, periods_per_year)?;
    validate_window(series.len(), window)?;

    let dates = series.dates();
    let returns = series.returns();
    let mut out = Vec::with_capacity(returns.len() - window + 1);
    for end in (window - 1)..returns.len() {
        let slice = &returns[(end + 1 - window)..=end];
        let val = sharpe_slice(slice, rf_period, periods_per_year)?;
        out.push(RollingPoint {
            date: dates[end],
            value: val,
        });
    }
    Ok(out)
}
