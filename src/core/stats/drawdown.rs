use super::metrics::cagr;
use super::{Date, ReturnSeries, StatsError};

/// A single dated point on the underwater (drawdown) curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawdownPoint {
    /// Observation date.
    pub date: Date,
    /// Signed drawdown from the running wealth high-water mark (`<= 0.0`, e.g. `-0.12` for -12%).
    pub value: f64,
}

/// Summary of the worst peak-to-trough drawdown in a return series.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaxDrawdown {
    /// Maximum drawdown as a non-positive fraction (`<= 0.0`, e.g. `-0.25` for -25%).
    pub value: f64,
    /// Date on which the high-water mark preceding the trough was achieved.
    /// `None` if the worst drawdown fell from initial pre-series capital (`1.0`)
    /// before wealth ever reached or exceeded `1.0`.
    pub peak_date: Option<Date>,
    /// Date on which the maximum drawdown trough was reached.
    pub trough_date: Date,
    /// First date after `trough_date` on which compounded wealth regained or
    /// exceeded the prior high-water mark, or `None` if unrecovered by series end.
    pub recovery_date: Option<Date>,
}

pub(super) fn compute_drawdown_state(
    series: &ReturnSeries,
) -> Result<(Vec<DrawdownPoint>, MaxDrawdown), StatsError> {
    let dates = series.dates();
    let returns = series.returns();
    let n = returns.len();

    let mut wealths = Vec::with_capacity(n);
    let mut curve = Vec::with_capacity(n);

    let mut wealth = 1.0_f64;
    let mut running_peak = 1.0_f64;
    let mut peak_idx: Option<usize> = None;

    let mut worst_dd = 0.0_f64;
    let mut worst_peak_idx: Option<usize> = None;
    let mut worst_peak_wealth = 1.0_f64;
    let mut worst_trough_idx = 0_usize;

    for (i, (&date, &r)) in dates.iter().zip(returns.iter()).enumerate() {
        let factor = 1.0 + r;
        if factor <= 0.0 {
            return Err(StatsError::NonPositiveWealth { index: i });
        }
        wealth *= factor;
        if !wealth.is_finite() || wealth <= 0.0 {
            return Err(StatsError::NonPositiveWealth { index: i });
        }
        wealths.push(wealth);

        if wealth >= running_peak {
            running_peak = wealth;
            peak_idx = Some(i);
        }

        let dd = wealth / running_peak - 1.0;
        curve.push(DrawdownPoint { date, value: dd });

        if dd < worst_dd {
            worst_dd = dd;
            worst_peak_idx = peak_idx;
            worst_peak_wealth = running_peak;
            worst_trough_idx = i;
        }
    }

    let summary = if worst_dd == 0.0 {
        MaxDrawdown {
            value: 0.0,
            peak_date: Some(dates[0]),
            trough_date: dates[0],
            recovery_date: Some(dates[0]),
        }
    } else {
        let recovery_date = ((worst_trough_idx + 1)..n)
            .find(|&j| wealths[j] >= worst_peak_wealth)
            .map(|j| dates[j]);
        MaxDrawdown {
            value: worst_dd,
            peak_date: worst_peak_idx.map(|j| dates[j]),
            trough_date: dates[worst_trough_idx],
            recovery_date,
        }
    };

    Ok((curve, summary))
}

/// Computes the underwater (drawdown) curve from compounded wealth starting at `1.0`.
///
/// # Definition
/// Let `W_t = prod_{i=0}^t (1 + r_i)` and `M_t = max(1.0, max_{0 <= i <= t} W_i)`.
/// The drawdown at time `t` is `D_t = W_t / M_t - 1 <= 0`.
/// Starting `M_t` at initial capital `1.0` ensures a negative return on day 0 is
/// reflected immediately as a drawdown (matching QuantStats `to_drawdown_series`).
///
/// Citation: Magdon-Ismail, M. & Atiya, A. F. (2004), "Maximum Drawdown",
/// *Risk Magazine*, 17(10), 99–102; Bacon, C. R. (2008), Ch. 3.
///
/// # Errors
/// - [`StatsError::NonPositiveWealth`] if any return is `<= -1.0` or compounded
///   wealth underflows/overflows non-positively.
pub fn drawdown_series(series: &ReturnSeries) -> Result<Vec<DrawdownPoint>, StatsError> {
    Ok(compute_drawdown_state(series)?.0)
}

/// Computes the maximum peak-to-trough drawdown along with its peak, trough, and
/// recovery dates.
///
/// # Definition
/// Finds the minimum value of the underwater series `D_t = W_t / M_t - 1`, the
/// date of the high-water mark `M_t` preceding the trough, and the first subsequent
/// date where `W_j >= M_t` (or `None` if unrecovered).
///
/// Note on QuantStats convention: QuantStats' `drawdown_details` reports the first
/// and last *underwater* dates (`start` / `end`) and sets `end` to the final series
/// date even when unrecovered; this function reports the high-water mark `peak_date`,
/// `trough_date`, and `recovery_date: Option<Date>` (`None` when unrecovered).
/// The drawdown magnitude (`value`) and trough date (`trough_date`) match QuantStats.
///
/// Citation: Magdon-Ismail, M. & Atiya, A. F. (2004), "Maximum Drawdown",
/// *Risk Magazine*, 17(10), 99–102.
///
/// # Errors
/// - [`StatsError::NonPositiveWealth`] if compounded wealth reaches `<= 0.0`.
pub fn max_drawdown(series: &ReturnSeries) -> Result<MaxDrawdown, StatsError> {
    Ok(compute_drawdown_state(series)?.1)
}

/// Computes the Calmar ratio: `CAGR / |max_drawdown|`.
///
/// # Definition
/// `Calmar = CAGR(r, periods_per_year) / |max_drawdown(r)|`.
///
/// Citation: Young, T. W. (1991), "Calmar Ratio: A Smoother Tool",
/// *Futures Magazine*, 20(10), 40.
///
/// # Errors
/// - [`StatsError::InvalidParameter`] if `periods_per_year` is non-finite or `<= 0.0`.
/// - [`StatsError::NonPositiveWealth`] if compounded wealth reaches `<= 0.0`.
/// - [`StatsError::ZeroDenominator`] if the series has zero drawdown (`max_drawdown == 0.0`).
pub fn calmar_ratio(series: &ReturnSeries, periods_per_year: f64) -> Result<f64, StatsError> {
    let annual_return = cagr(series, periods_per_year)?;
    let mdd = max_drawdown(series)?;
    if mdd.value == 0.0 {
        return Err(StatsError::ZeroDenominator {
            context: "calmar_ratio",
        });
    }
    Ok(annual_return / mdd.value.abs())
}
