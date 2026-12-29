//! What the backtest report shows, computed from its snapshot.

use nsh_core::prelude::*;

use super::spec::{BacktestSnapshot, BacktestTrade};
use crate::core::stats::{
    Date, MaxDrawdown, ReturnSeries, StatsError, TradeStats, drawdown_series, max_drawdown,
    sharpe_ratio, trade_stats,
};

/// The trades on one page of the table.
pub const PAGE_TRADES: usize = 10;

/// The account's curve and the figures read off it.
#[derive(Debug, Clone, PartialEq)]
pub struct BacktestCurve {
    pub dates: Vec<SharedString>,
    pub equity: Vec<f64>,
    /// How far each day closed below the highest value so far, the starting capital included, in percent (`<= 0`).
    pub underwater: Vec<f64>,
    /// The last value less the starting capital.
    pub net_profit: f64,
    /// The net profit in percent of the starting capital.
    pub return_percent: f64,
    pub max_drawdown: MaxDrawdown,
    /// Annualized, over no risk-free rate; `None` for a curve too short or too flat to have one.
    pub sharpe: Option<f64>,
}

/// The curve of `s`. The first day's return is counted from the starting capital.
///
/// # Errors
/// [`StatsError`] when there are no points, their dates are not ascending ISO dates, or a value or the starting
/// capital is not finite and above zero (an account that lost everything has no drawdown or Sharpe ratio).
pub fn backtest_curve(s: &BacktestSnapshot) -> Result<BacktestCurve, StatsError> {
    let dates = s
        .points
        .iter()
        .map(|p| Date::from_iso(&p.date))
        .collect::<Result<Vec<_>, _>>()?;
    if !(s.initial_capital.is_finite() && s.initial_capital > 0.0) {
        return Err(StatsError::InvalidParameter {
            name: "initial_capital",
            reason: "must be finite and strictly positive",
        });
    }
    let equity: Vec<f64> = s.points.iter().map(|p| p.equity).collect();
    if let Some(index) = equity.iter().position(|v| !(v.is_finite() && *v > 0.0)) {
        return Err(StatsError::NonPositiveWealth { index });
    }
    let returns = std::iter::once(&s.initial_capital)
        .chain(&equity)
        .zip(&equity)
        .map(|(before, after)| after / before - 1.0)
        .collect();
    let series = ReturnSeries::new(dates, returns)?;
    let net_profit = equity[equity.len() - 1] - s.initial_capital;
    Ok(BacktestCurve {
        dates: s.points.iter().map(|p| p.date.clone()).collect(),
        underwater: drawdown_series(&series)?
            .iter()
            .map(|p| p.value * 100.0)
            .collect(),
        net_profit,
        return_percent: net_profit / s.initial_capital * 100.0,
        max_drawdown: max_drawdown(&series)?,
        sharpe: sharpe_ratio(&series, 0.0, s.periods_per_year).ok(),
        equity,
    })
}

/// The statistics of the closed trades of `s`.
///
/// # Errors
/// [`StatsError::NonFiniteValue`] when a trade's profit is not a finite number.
pub fn backtest_trades(s: &BacktestSnapshot) -> Result<TradeStats, StatsError> {
    trade_stats(&s.trades.iter().map(|t| t.pnl).collect::<Vec<_>>())
}

/// The first and last rows of `dates` a trade was open on, by day; `None` when it was open on none of them.
#[must_use]
pub fn trade_span(dates: &[SharedString], trade: &BacktestTrade) -> Option<(usize, usize)> {
    let day = |at: &SharedString| at.get(..10).map(str::to_owned);
    let (entry, exit) = (day(&trade.entry_date)?, day(&trade.exit_date)?);
    let first = dates.iter().position(|d| d.as_ref() >= entry.as_str())?;
    let last = dates.iter().rposition(|d| d.as_ref() <= exit.as_str())?;
    (first <= last).then_some((first, last))
}

/// The pages `trades` trades take; one, empty, without any.
#[must_use]
pub fn page_count(trades: usize) -> usize {
    trades.div_ceil(PAGE_TRADES).max(1)
}

/// The trades of page `page`, newest exit first.
pub fn page_trades(trades: &[BacktestTrade], page: usize) -> impl Iterator<Item = &BacktestTrade> {
    trades
        .iter()
        .rev()
        .skip(page * PAGE_TRADES)
        .take(PAGE_TRADES)
}

/// The page trade `id` is on; `None` when there is no such trade.
#[must_use]
pub fn page_of(trades: &[BacktestTrade], id: &str) -> Option<usize> {
    trades
        .iter()
        .rev()
        .position(|t| t.id.as_ref() == id)
        .map(|at| at / PAGE_TRADES)
}
