use super::series::{validate_finite_param, validate_periods};
use super::{ReturnSeries, StatsError};

pub(super) fn mean_slice(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / (xs.len() as f64)
}

/// Computes the unbiased sample variance (`ddof = 1`) via a two-pass algorithm.
pub(super) fn sample_variance_slice(xs: &[f64]) -> Result<f64, StatsError> {
    if xs.len() < 2 {
        return Err(StatsError::InsufficientData {
            required: 2,
            actual: xs.len(),
        });
    }
    let m = mean_slice(xs);
    let ss: f64 = xs.iter().map(|&x| (x - m).powi(2)).sum();
    Ok(ss / ((xs.len() - 1) as f64))
}

/// Converts an annualized risk-free rate `rf` to an equivalent per-period simple
/// rate via geometric de-compounding: `(1 + rf)^(1 / periods_per_year) - 1`.
pub(super) fn periodic_risk_free(
    risk_free_rate: f64,
    periods_per_year: f64,
) -> Result<f64, StatsError> {
    validate_finite_param("risk_free_rate", risk_free_rate)?;
    validate_periods(periods_per_year)?;
    if risk_free_rate <= -1.0 {
        return Err(StatsError::InvalidParameter {
            name: "risk_free_rate",
            reason: "must be strictly greater than -1.0",
        });
    }
    if risk_free_rate == 0.0 {
        return Ok(0.0);
    }
    Ok((1.0 + risk_free_rate).powf(1.0 / periods_per_year) - 1.0)
}

pub(super) fn volatility_slice(returns: &[f64], periods_per_year: f64) -> Result<f64, StatsError> {
    validate_periods(periods_per_year)?;
    let var = sample_variance_slice(returns)?;
    Ok(var.sqrt() * periods_per_year.sqrt())
}

pub(super) fn sharpe_slice(
    returns: &[f64],
    rf_period: f64,
    periods_per_year: f64,
) -> Result<f64, StatsError> {
    if returns.len() < 2 {
        return Err(StatsError::InsufficientData {
            required: 2,
            actual: returns.len(),
        });
    }
    let mean_excess = mean_slice(returns) - rf_period;
    // Subtracting a constant `rf_period` leaves sample standard deviation unchanged.
    let std = sample_variance_slice(returns)?.sqrt();
    if std == 0.0 {
        return Err(StatsError::ZeroVariance {
            context: "sharpe_ratio",
        });
    }
    Ok((mean_excess / std) * periods_per_year.sqrt())
}

/// Computes the compounded cumulative return over the entire series.
///
/// # Definition
/// `R_cum = prod_{t=1}^N (1 + r_t) - 1`.
///
/// Citation: Bacon, C. R. (2008), *Practical Portfolio Performance Measurement
/// and Attribution* (2nd ed.), Ch. 2.
pub fn cumulative_return(series: &ReturnSeries) -> Result<f64, StatsError> {
    let mut growth = 1.0_f64;
    for (i, &r) in series.returns().iter().enumerate() {
        growth *= 1.0 + r;
        if !growth.is_finite() {
            return Err(StatsError::NonFiniteValue { index: i });
        }
    }
    Ok(growth - 1.0)
}

/// Computes the Compound Annual Growth Rate (CAGR) on a trading-period basis.
///
/// # Definition
/// For `N` periodic returns at `P = periods_per_year` (typically `252.0`):
/// `CAGR = (prod_{t=1}^N (1 + r_t))^(P / N) - 1`.
///
/// Citation: Bacon, C. R. (2008), *Practical Portfolio Performance Measurement
/// and Attribution* (2nd ed.), Ch. 2 (annualized geometric return). Matches
/// QuantStats' `cagr(periods=252)` trading-day annualization convention.
///
/// # Errors
/// - [`StatsError::InvalidParameter`] if `periods_per_year` is non-finite or `<= 0.0`.
/// - [`StatsError::NonPositiveWealth`] if compounded wealth reaches `<= 0.0`
///   (for example, any return `<= -1.0`).
pub fn cagr(series: &ReturnSeries, periods_per_year: f64) -> Result<f64, StatsError> {
    validate_periods(periods_per_year)?;
    let mut wealth = 1.0_f64;
    for (i, &r) in series.returns().iter().enumerate() {
        let factor = 1.0 + r;
        if factor <= 0.0 {
            return Err(StatsError::NonPositiveWealth { index: i });
        }
        wealth *= factor;
        if !wealth.is_finite() || wealth <= 0.0 {
            return Err(StatsError::NonPositiveWealth { index: i });
        }
    }
    let years = (series.len() as f64) / periods_per_year;
    let rate = wealth.powf(1.0 / years) - 1.0;
    if !rate.is_finite() {
        return Err(StatsError::NonFiniteValue {
            index: series.len() - 1,
        });
    }
    Ok(rate)
}

/// Computes the annualized sample volatility (`ddof = 1`).
///
/// # Definition
/// `sigma_ann = sqrt( (1 / (N - 1)) * sum_{t=1}^N (r_t - r_bar)^2 ) * sqrt(P)`
/// with `P = periods_per_year` (typically `252.0`).
///
/// Citation: Hull, J. C. (2018), *Options, Futures, and Other Derivatives* (10th ed.), Ch. 15;
/// Bacon, C. R. (2008), Ch. 3.
///
/// # Errors
/// - [`StatsError::InvalidParameter`] if `periods_per_year` is non-finite or `<= 0.0`.
/// - [`StatsError::InsufficientData`] if the series has fewer than 2 observations.
pub fn annualized_volatility(
    series: &ReturnSeries,
    periods_per_year: f64,
) -> Result<f64, StatsError> {
    volatility_slice(series.returns(), periods_per_year)
}

/// Computes the annualized Sharpe ratio relative to an annualized `risk_free_rate`.
///
/// # Definition
/// Converts annualized `risk_free_rate` to a per-period rate via geometric
/// de-compounding `r_{f,p} = (1 + r_f)^(1 / P) - 1`, forms excess returns
/// `e_t = r_t - r_{f,p}`, and computes
/// `Sharpe = (mean(e) / std(e, ddof=1)) * sqrt(P)`.
///
/// Citations:
/// - Sharpe, W. F. (1994), "The Sharpe Ratio", *Journal of Portfolio Management*, 21(1), 49–58.
/// - Lo, A. W. (2002), "The Statistics of Sharpe Ratios", *Financial Analysts Journal*, 58(4), 36–52.
///
/// # Errors
/// - [`StatsError::InvalidParameter`] if `risk_free_rate` is non-finite or `<= -1.0`,
///   or if `periods_per_year` is non-finite or `<= 0.0`.
/// - [`StatsError::InsufficientData`] if the series has fewer than 2 observations.
/// - [`StatsError::ZeroVariance`] if the return series has zero sample standard deviation.
pub fn sharpe_ratio(
    series: &ReturnSeries,
    risk_free_rate: f64,
    periods_per_year: f64,
) -> Result<f64, StatsError> {
    let rf_period = periodic_risk_free(risk_free_rate, periods_per_year)?;
    sharpe_slice(series.returns(), rf_period, periods_per_year)
}

/// Computes the annualized Sortino ratio relative to an annualized `risk_free_rate`.
///
/// # Definition
/// Uses per-period minimum acceptable return `r_{f,p} = (1 + r_f)^(1 / P) - 1`,
/// excess returns `e_t = r_t - r_{f,p}`, and lower partial moment downside
/// deviation over all `N` observations:
/// `sigma_D = sqrt( (1 / N) * sum_{t=1}^N min(e_t, 0)^2 )`,
/// `Sortino = (mean(e) / sigma_D) * sqrt(P)`.
///
/// Citations:
/// - Sortino, F. A. & Price, L. N. (1994), "Performance Measurement in a Downside
///   Risk Framework", *Journal of Investing*, 3(3), 59–64.
/// - Bacon, C. R. (2008), *Practical Portfolio Performance Measurement and Attribution*
///   (2nd ed.), Ch. 4 (full-sample `N` denominator for downside deviation).
///
/// # Errors
/// - [`StatsError::InvalidParameter`] if `risk_free_rate` or `periods_per_year` is invalid.
/// - [`StatsError::InsufficientData`] if the series has fewer than 2 observations.
/// - [`StatsError::ZeroVariance`] if no excess return is strictly negative (`sigma_D == 0`).
pub fn sortino_ratio(
    series: &ReturnSeries,
    risk_free_rate: f64,
    periods_per_year: f64,
) -> Result<f64, StatsError> {
    let rf_period = periodic_risk_free(risk_free_rate, periods_per_year)?;
    let returns = series.returns();
    if returns.len() < 2 {
        return Err(StatsError::InsufficientData {
            required: 2,
            actual: returns.len(),
        });
    }
    let n = returns.len() as f64;
    let mut sum_excess = 0.0_f64;
    let mut sum_downside_sq = 0.0_f64;
    for &r in returns {
        let excess = r - rf_period;
        sum_excess += excess;
        if excess < 0.0 {
            sum_downside_sq += excess * excess;
        }
    }
    let downside_dev = (sum_downside_sq / n).sqrt();
    if downside_dev == 0.0 {
        return Err(StatsError::ZeroVariance {
            context: "sortino_ratio",
        });
    }
    let mean_excess = sum_excess / n;
    Ok((mean_excess / downside_dev) * periods_per_year.sqrt())
}

/// Computes the win rate: fraction of active (non-zero return) periods that were positive.
///
/// # Definition
/// `win_rate = count(r_t > 0) / count(r_t != 0)`.
///
/// Excluding flat (`r_t == 0.0`) periods follows the active-period hit-rate
/// convention (Bacon 2008, Ch. 3; QuantStats `win_rate`).
///
/// # Errors
/// - [`StatsError::ZeroDenominator`] if every return in the series is `0.0`.
pub fn win_rate(series: &ReturnSeries) -> Result<f64, StatsError> {
    let mut wins = 0_usize;
    let mut non_zero = 0_usize;
    for &r in series.returns() {
        if r > 0.0 {
            wins += 1;
            non_zero += 1;
        } else if r < 0.0 {
            non_zero += 1;
        }
    }
    if non_zero == 0 {
        return Err(StatsError::ZeroDenominator {
            context: "win_rate",
        });
    }
    Ok(wins as f64 / non_zero as f64)
}

/// Computes the payoff ratio (win/loss ratio): average winning return divided by
/// the absolute average losing return.
///
/// # Definition
/// `payoff_ratio = mean({r_t : r_t > 0}) / |mean({r_t : r_t < 0})|`.
///
/// Citation: Pardo, R. (2008), *The Evaluation and Optimization of Trading Strategies*
/// (2nd ed.), Ch. 6; Vince, R. (1992), *The Mathematics of Money Management*.
///
/// # Errors
/// - [`StatsError::ZeroDenominator`] if there are no strictly positive returns
///   or no strictly negative returns.
pub fn payoff_ratio(series: &ReturnSeries) -> Result<f64, StatsError> {
    let mut win_sum = 0.0_f64;
    let mut win_count = 0_usize;
    let mut loss_sum = 0.0_f64;
    let mut loss_count = 0_usize;
    for &r in series.returns() {
        if r > 0.0 {
            win_sum += r;
            win_count += 1;
        } else if r < 0.0 {
            loss_sum += r;
            loss_count += 1;
        }
    }
    if win_count == 0 || loss_count == 0 {
        return Err(StatsError::ZeroDenominator {
            context: "payoff_ratio",
        });
    }
    let avg_win = win_sum / (win_count as f64);
    let avg_loss = (loss_sum / (loss_count as f64)).abs();
    Ok(avg_win / avg_loss)
}

/// Computes the profit factor: gross positive returns divided by absolute gross
/// negative returns.
///
/// # Definition
/// `profit_factor = sum_{r_t > 0} r_t / |sum_{r_t < 0} r_t|`.
///
/// Citation: Kaufman, P. J. (2013), *Trading Systems and Methods* (5th ed.), Ch. 21;
/// Pardo, R. (2008), Ch. 6.
///
/// # Errors
/// - [`StatsError::ZeroDenominator`] if there are no strictly negative returns.
pub fn profit_factor(series: &ReturnSeries) -> Result<f64, StatsError> {
    let mut gross_wins = 0.0_f64;
    let mut gross_losses = 0.0_f64;
    for &r in series.returns() {
        if r > 0.0 {
            gross_wins += r;
        } else if r < 0.0 {
            gross_losses += r;
        }
    }
    if gross_losses == 0.0 {
        return Err(StatsError::ZeroDenominator {
            context: "profit_factor",
        });
    }
    Ok(gross_wins / gross_losses.abs())
}

/// Computes the historical (empirical) Value at Risk (VaR) at the given `confidence`
/// level (for example, `0.95` for 95% VaR).
///
/// # Definition
/// Returns the signed empirical `(1 - confidence)` quantile of the return series
/// using linear interpolation (Hyndman & Fan 1996, Type 7 — the same quantile
/// definition used by NumPy and pandas). A negative value denotes a loss threshold.
///
/// Note on QuantStats convention: QuantStats' `qs.stats.var` computes *parametric*
/// Gaussian VaR (`mu + z * sigma`), whereas this function computes *historical*
/// (non-parametric empirical) VaR as defined in Jorion (2007).
///
/// Citations:
/// - Jorion, P. (2007), *Value at Risk* (3rd ed.), Ch. 5 (Historical Simulation VaR).
/// - Hyndman, R. J. & Fan, Y. (1996), "Sample Quantiles in Statistical Packages",
///   *The American Statistician*, 50(4), 361–365 (Definition 7).
///
/// # Errors
/// - [`StatsError::InvalidParameter`] if `confidence` is not finite or not in `(0.0, 1.0)`.
pub fn historical_var(series: &ReturnSeries, confidence: f64) -> Result<f64, StatsError> {
    if !confidence.is_finite() || confidence <= 0.0 || confidence >= 1.0 {
        return Err(StatsError::InvalidParameter {
            name: "confidence",
            reason: "must be finite and strictly within (0.0, 1.0)",
        });
    }
    let mut sorted = series.returns().to_vec();
    sorted.sort_by(f64::total_cmp);

    let q = 1.0 - confidence;
    let pos = q * ((sorted.len() - 1) as f64);
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - (lo as f64);
    Ok(sorted[lo] + frac * (sorted[hi] - sorted[lo]))
}

/// Computes the historical Conditional Value at Risk (CVaR / Expected Shortfall)
/// at the given `confidence` level (for example, `0.95` for 95% CVaR).
///
/// # Definition
/// Computes the mean of all return observations at or below the historical VaR
/// threshold: `CVaR_alpha = mean({ r_t : r_t <= VaR_alpha })`.
/// Matches QuantStats `cvar(confidence=0.95, method="historical")`.
///
/// Citation: Rockafellar, R. T. & Uryasev, S. (2000), "Optimization of Conditional
/// Value-at-Risk", *Journal of Risk*, 2(3), 21–41.
///
/// # Errors
/// - [`StatsError::InvalidParameter`] if `confidence` is not finite or not in `(0.0, 1.0)`.
pub fn historical_cvar(series: &ReturnSeries, confidence: f64) -> Result<f64, StatsError> {
    let cutoff = historical_var(series, confidence)?;
    let mut tail_sum = 0.0_f64;
    let mut tail_count = 0_usize;
    for &r in series.returns() {
        if r <= cutoff {
            tail_sum += r;
            tail_count += 1;
        }
    }
    if tail_count == 0 {
        return Err(StatsError::ZeroDenominator {
            context: "historical_cvar",
        });
    }
    Ok(tail_sum / (tail_count as f64))
}

/// Computes the unbiased sample skewness (adjusted Fisher-Pearson coefficient `G_1`).
///
/// # Definition
/// `G_1 = (N / ((N - 1)(N - 2))) * sum_{t=1}^N ((r_t - r_bar) / s)^3`,
/// where `s` is the unbiased sample standard deviation (`ddof = 1`).
///
/// Citation: Joanes, D. N. & Gill, C. A. (1998), "Comparing Measures of Sample
/// Skewness and Kurtosis", *Journal of the Royal Statistical Society: Series D*,
/// 47(1), 183–189.
///
/// # Errors
/// - [`StatsError::InsufficientData`] if the series has fewer than 3 observations.
/// - [`StatsError::ZeroVariance`] if the return series has zero variance.
pub fn skewness(series: &ReturnSeries) -> Result<f64, StatsError> {
    let returns = series.returns();
    let n = returns.len();
    if n < 3 {
        return Err(StatsError::InsufficientData {
            required: 3,
            actual: n,
        });
    }
    let m = mean_slice(returns);
    let std = sample_variance_slice(returns)?.sqrt();
    if std == 0.0 {
        return Err(StatsError::ZeroVariance {
            context: "skewness",
        });
    }
    let sum_z3: f64 = returns.iter().map(|&r| ((r - m) / std).powi(3)).sum();
    let nf = n as f64;
    Ok((nf / ((nf - 1.0) * (nf - 2.0))) * sum_z3)
}

/// Computes the unbiased sample excess kurtosis (adjusted Fisher coefficient `G_2`,
/// where a normal distribution has excess kurtosis `0.0`).
///
/// # Definition
/// `G_2 = (N(N + 1) / ((N - 1)(N - 2)(N - 3))) * sum_{t=1}^N ((r_t - r_bar) / s)^4
///        - 3(N - 1)^2 / ((N - 2)(N - 3))`,
/// where `s` is the unbiased sample standard deviation (`ddof = 1`).
///
/// Citation: Joanes, D. N. & Gill, C. A. (1998), "Comparing Measures of Sample
/// Skewness and Kurtosis", *Journal of the Royal Statistical Society: Series D*,
/// 47(1), 183–189.
///
/// # Errors
/// - [`StatsError::InsufficientData`] if the series has fewer than 4 observations.
/// - [`StatsError::ZeroVariance`] if the return series has zero variance.
pub fn kurtosis(series: &ReturnSeries) -> Result<f64, StatsError> {
    let returns = series.returns();
    let n = returns.len();
    if n < 4 {
        return Err(StatsError::InsufficientData {
            required: 4,
            actual: n,
        });
    }
    let m = mean_slice(returns);
    let std = sample_variance_slice(returns)?.sqrt();
    if std == 0.0 {
        return Err(StatsError::ZeroVariance {
            context: "kurtosis",
        });
    }
    let sum_z4: f64 = returns.iter().map(|&r| ((r - m) / std).powi(4)).sum();
    let nf = n as f64;
    let term1 = (nf * (nf + 1.0)) / ((nf - 1.0) * (nf - 2.0) * (nf - 3.0)) * sum_z4;
    let term2 = (3.0 * (nf - 1.0).powi(2)) / ((nf - 2.0) * (nf - 3.0));
    Ok(term1 - term2)
}
