//! Portfolio and return statistics for dated daily-return series.
//!
//! Pure computation with zero external dependencies and no `nsh_*` imports.
//! All validation errors (empty series, unsorted/mismatched dates, non-finite
//! observations, zero variance, singular matrices) are returned explicitly via
//! [`StatsError`] rather than panicking or silently producing `NaN`.

mod benchmark;
mod date;
mod drawdown;
mod error;
mod histogram;
mod metrics;
mod ols;
mod rolling;
mod series;
mod standing;
mod table;
mod trades;

pub use benchmark::{CorrelationMatrix, beta, correlation, correlation_matrix};
pub use date::Date;
pub use drawdown::{DrawdownPoint, MaxDrawdown, calmar_ratio, drawdown_series, max_drawdown};
pub use error::StatsError;
pub use histogram::{Histogram, HistogramBin, histogram, histogram_of};
pub use metrics::{
    annualized_volatility, cagr, cumulative_return, historical_cvar, historical_var, kurtosis,
    payoff_ratio, profit_factor, sharpe_ratio, skewness, sortino_ratio, win_rate,
};
pub use ols::{OlsResult, ols_factor_exposures};
pub use rolling::{RollingPoint, rolling_sharpe, rolling_volatility};
pub use series::{ReturnPoint, ReturnSeries, TRADING_DAYS_PER_YEAR};
pub use standing::{percentile_rank, z_score};
pub use table::{ReturnTable, YearlyReturnRow, monthly_yearly_returns};
pub use trades::{TradeStats, trade_stats};

/// Configuration parameters for computing an aggregate [`PortfolioStats`] report.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatsConfig {
    /// Annualized risk-free rate (e.g. `0.04` for 4%). Default: `0.0`.
    pub risk_free_rate: f64,
    /// Annualization factor (trading periods per year). Default: `252.0`.
    pub periods_per_year: f64,
    /// Confidence level for historical VaR and CVaR in `(0.0, 1.0)`. Default: `0.95`.
    pub var_confidence: f64,
    /// Window length (in observations) for rolling volatility and Sharpe. Default: `63`.
    pub rolling_window: usize,
    /// Number of equal-width bins for the return distribution histogram. Default: `20`.
    pub histogram_bins: usize,
}

impl Default for StatsConfig {
    fn default() -> Self {
        Self {
            risk_free_rate: 0.0,
            periods_per_year: TRADING_DAYS_PER_YEAR,
            var_confidence: 0.95,
            rolling_window: 63,
            histogram_bins: 20,
        }
    }
}

/// Benchmark-relative metrics computed when a benchmark series is supplied.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BenchmarkStats {
    /// CAPM beta of the portfolio relative to the benchmark.
    pub beta: f64,
    /// Pearson correlation between the portfolio and the benchmark.
    pub correlation: f64,
}

/// Complete single-series portfolio statistics summary (with optional benchmark comparison).
#[derive(Debug, Clone, PartialEq)]
pub struct PortfolioStats {
    /// Compounded total return over the series.
    pub cumulative_return: f64,
    /// Compound Annual Growth Rate (`periods_per_year` basis).
    pub cagr: f64,
    /// Annualized sample volatility (`ddof = 1`).
    pub annualized_volatility: f64,
    /// Annualized Sharpe ratio.
    pub sharpe: f64,
    /// Annualized Sortino ratio.
    pub sortino: f64,
    /// Maximum peak-to-trough drawdown with peak, trough, and recovery dates.
    pub max_drawdown: MaxDrawdown,
    /// Underwater (drawdown) curve across the full series.
    pub drawdown_series: Vec<DrawdownPoint>,
    /// Calmar ratio (`CAGR / |max_drawdown|`).
    pub calmar: f64,
    /// Active-period win rate (`count(r > 0) / count(r != 0)`).
    pub win_rate: f64,
    /// Payoff ratio (`avg_win / |avg_loss|`).
    pub payoff_ratio: f64,
    /// Profit factor (`sum_wins / |sum_losses|`).
    pub profit_factor: f64,
    /// Historical empirical Value at Risk at `config.var_confidence`.
    pub var: f64,
    /// Historical Conditional Value at Risk (Expected Shortfall) at `config.var_confidence`.
    pub cvar: f64,
    /// Unbiased sample skewness (`G_1`).
    pub skew: f64,
    /// Unbiased sample excess kurtosis (`G_2`).
    pub kurtosis: f64,
    /// Calendar monthly and yearly compounded return table.
    pub monthly_yearly_returns: ReturnTable,
    /// Trailing rolling annualized volatility over `config.rolling_window`.
    pub rolling_volatility: Vec<RollingPoint>,
    /// Trailing rolling annualized Sharpe ratio over `config.rolling_window`.
    pub rolling_sharpe: Vec<RollingPoint>,
    /// Return distribution histogram with `config.histogram_bins` bins.
    pub histogram: Histogram,
    /// Benchmark-relative beta and correlation when a benchmark series was supplied.
    pub benchmark: Option<BenchmarkStats>,
}

/// Computes the complete [`PortfolioStats`] summary from a dated daily-return
/// series and an optional aligned benchmark series.
///
/// Reuses every underlying single-metric function so all conventions and error
/// guarantees remain identical across standalone calls and full reports.
pub fn portfolio_stats(
    series: &ReturnSeries,
    benchmark: Option<&ReturnSeries>,
    config: &StatsConfig,
) -> Result<PortfolioStats, StatsError> {
    let cum = cumulative_return(series)?;
    let annual_cagr = cagr(series, config.periods_per_year)?;
    let vol = annualized_volatility(series, config.periods_per_year)?;
    let sharpe = sharpe_ratio(series, config.risk_free_rate, config.periods_per_year)?;
    let sortino = sortino_ratio(series, config.risk_free_rate, config.periods_per_year)?;
    let (dd_series, mdd) = drawdown::compute_drawdown_state(series)?;
    if mdd.value == 0.0 {
        return Err(StatsError::ZeroDenominator {
            context: "calmar_ratio",
        });
    }
    let calmar = annual_cagr / mdd.value.abs();
    let wr = win_rate(series)?;
    let payoff = payoff_ratio(series)?;
    let pf = profit_factor(series)?;
    let var = historical_var(series, config.var_confidence)?;
    let cvar = historical_cvar(series, config.var_confidence)?;
    let skew = skewness(series)?;
    let kurt = kurtosis(series)?;
    let table = monthly_yearly_returns(series)?;
    let r_vol = rolling_volatility(series, config.rolling_window, config.periods_per_year)?;
    let r_sharpe = rolling_sharpe(
        series,
        config.risk_free_rate,
        config.rolling_window,
        config.periods_per_year,
    )?;
    let hist = histogram(series, config.histogram_bins)?;

    let bench_stats = match benchmark {
        Some(b) => Some(BenchmarkStats {
            beta: beta(series, b)?,
            correlation: correlation(series, b)?,
        }),
        None => None,
    };

    Ok(PortfolioStats {
        cumulative_return: cum,
        cagr: annual_cagr,
        annualized_volatility: vol,
        sharpe,
        sortino,
        max_drawdown: mdd,
        drawdown_series: dd_series,
        calmar,
        win_rate: wr,
        payoff_ratio: payoff,
        profit_factor: pf,
        var,
        cvar,
        skew,
        kurtosis: kurt,
        monthly_yearly_returns: table,
        rolling_volatility: r_vol,
        rolling_sharpe: r_sharpe,
        histogram: hist,
        benchmark: bench_stats,
    })
}
