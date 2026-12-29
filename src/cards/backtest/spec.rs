//! The data of the backtest report, as the app's backtest engine gives it.

use nsh_core::prelude::*;

use crate::cards::spec::PositionSide;

/// A day's close of the backtested account.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BacktestPoint {
    /// ISO date (`YYYY-MM-DD`): one point per day.
    pub date: SharedString,
    /// The account's value at the day's close, open positions included.
    pub equity: f64,
}

/// A trade the strategy opened and closed.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BacktestTrade {
    /// Its id, unique in the report.
    pub id: SharedString,
    /// Long or short.
    pub side: PositionSide,
    /// When it opened: an ISO date, or a date and time (`2026-12-04T08:00:00Z`).
    pub entry_date: SharedString,
    /// When it closed.
    pub exit_date: SharedString,
    /// Average entry price.
    pub entry_price: f64,
    /// Average exit price.
    pub exit_price: f64,
    /// Return on the trade in percent (`2.5` is 2.5%), as the engine computes it.
    pub return_percent: f64,
    /// Profit or loss net of costs, signed, in the report's currency.
    pub pnl: f64,
    /// What opened and closed it, such as `MA cross → stop`.
    #[prop(skip_none)]
    pub signal: Option<SharedString>,
}

/// A strategy's backtest: its daily equity and its closed trades. fin-ui computes the headline figures from these.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BacktestSnapshot {
    /// ISO date the backtest ran.
    pub as_of: SharedString,
    /// The currency or asset of the amounts, such as `USD`.
    pub currency: SharedString,
    /// Decimal places the amounts are shown to, 0 to 100.
    pub decimals: u16,
    /// The account's value before the first day, above zero.
    pub initial_capital: f64,
    /// Points in a year, which annualizes the Sharpe ratio: 252 for a stock market, 365 for one that never closes.
    pub periods_per_year: f64,
    /// Daily closes, dates strictly ascending.
    pub points: Vec<BacktestPoint>,
    /// Closed trades, oldest exit first.
    pub trades: Vec<BacktestTrade>,
}
