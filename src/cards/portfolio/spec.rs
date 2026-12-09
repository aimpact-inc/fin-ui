//! The data of the asset-management cards, as a portfolio tool returns it. Amounts are in ones of `currency`;
//! percentages are given as numbers of percent (`12.5` is 12.5%).

use nsh_core::prelude::*;

/// The headline of a portfolio: what it is worth, and what it made today, to date and per year.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PortfolioSummarySnapshot {
    /// ISO date of the valuation.
    pub as_of: SharedString,
    /// ISO 4217 code the amounts are in.
    pub currency: SharedString,
    /// Total assets, cash included.
    pub total_value: f64,
    /// Cash available to invest.
    #[prop(skip_none)]
    pub cash: Option<f64>,
    /// How many accounts the figures add up, when more than one.
    #[prop(skip_none)]
    pub accounts: Option<u32>,
    /// Gain or loss today.
    #[prop(skip_none)]
    pub day_change: Option<f64>,
    /// Today's gain or loss in percent of yesterday's value.
    #[prop(skip_none)]
    pub day_change_percent: Option<f64>,
    /// Gain or loss since `since`.
    #[prop(skip_none)]
    pub total_return: Option<f64>,
    /// Return since `since`, in percent.
    #[prop(skip_none)]
    pub total_return_percent: Option<f64>,
    /// ISO date the return is counted from.
    #[prop(skip_none)]
    pub since: Option<SharedString>,
    /// Annualized return, in percent.
    #[prop(skip_none)]
    pub annualized_return_percent: Option<f64>,
    /// The benchmark's annualized return over the same time, in percent.
    #[prop(skip_none)]
    pub benchmark_annualized_percent: Option<f64>,
}

/// One series of a performance chart: a value (NAV, total value or an index level) per date.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct NavSeries {
    /// What the series is (the portfolio's name, the benchmark index).
    pub name: SharedString,
    /// One value per date of the snapshot; missing is null.
    pub values: Vec<Option<f64>>,
}

/// A portfolio's value over time, against a benchmark.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct NavSnapshot {
    /// ISO date of the last value.
    pub as_of: SharedString,
    /// ISO dates, oldest first.
    pub dates: Vec<SharedString>,
    /// The portfolio.
    pub portfolio: NavSeries,
    /// The benchmark, drawn dashed.
    #[prop(skip_none)]
    pub benchmark: Option<NavSeries>,
}

/// A part of an allocation: its share now and the share it should have.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct AllocationSlice {
    /// The asset class, sector or region.
    pub label: SharedString,
    /// Its share now, in percent.
    pub percent: f64,
    /// Its target share, in percent.
    #[prop(skip_none)]
    pub target_percent: Option<f64>,
}

/// One way of splitting a portfolio (by asset class, by sector, by region).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct AllocationGrouping {
    /// What the split is by ("Asset class").
    pub name: SharedString,
    /// The parts, largest first as the tool orders them.
    pub slices: Vec<AllocationSlice>,
}

/// How a portfolio is split, and how far each part is from its target.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct AllocationSnapshot {
    /// ISO date of the valuation.
    pub as_of: SharedString,
    /// The splits; a switch above the chart picks one when there are several.
    pub groupings: Vec<AllocationGrouping>,
    /// How many percentage points a part may be off its target and still be on target (2 when not given).
    #[prop(skip_none)]
    pub tolerance: Option<f64>,
}

/// A position in a portfolio.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct Holding {
    /// Security name.
    pub name: SharedString,
    /// Ticker or fund code.
    pub symbol: SharedString,
    /// Share of the portfolio, in percent.
    pub weight_percent: f64,
    /// Market value.
    pub market_value: f64,
    /// Today's price move, in percent.
    #[prop(skip_none)]
    pub day_change_percent: Option<f64>,
    /// Unrealized gain or loss.
    #[prop(skip_none)]
    pub gain: Option<f64>,
    /// Unrealized gain or loss, in percent of cost.
    #[prop(skip_none)]
    pub gain_percent: Option<f64>,
    /// Recent closes, oldest first, for the sparkline.
    #[prop(skip_none)]
    pub trend: Option<Vec<f64>>,
}

/// A portfolio's positions.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct HoldingsSnapshot {
    /// ISO date of the valuation.
    pub as_of: SharedString,
    /// ISO 4217 code the amounts are in.
    pub currency: SharedString,
    /// The positions shown, in the tool's order.
    pub holdings: Vec<Holding>,
    /// How many positions the portfolio has, when more than are shown.
    #[prop(skip_none)]
    pub total_count: Option<u32>,
    /// How many days the sparklines cover.
    #[prop(skip_none)]
    pub trend_days: Option<u32>,
}

/// What one item added to or took from a total, in percentage points of it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ContributionItem {
    /// The position, sector or factor.
    pub label: SharedString,
    /// Its contribution, in percentage points.
    pub value: f64,
}

/// One period's contributions.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ContributionPeriod {
    /// The period ("This month").
    pub label: SharedString,
    /// The total return of the period, in percent.
    pub total: f64,
    /// The items, in any order: the card sorts them.
    pub items: Vec<ContributionItem>,
}

/// Where a return came from: positive and negative contributions per item.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ContributionSnapshot {
    /// ISO date of the last value.
    pub as_of: SharedString,
    /// The periods; a switch picks one when there are several.
    pub periods: Vec<ContributionPeriod>,
    /// How many items to draw before the rest are summed up (7 when not given).
    #[prop(skip_none)]
    pub limit: Option<u32>,
}

/// A portfolio's risk figures over a window.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct RiskSnapshot {
    /// ISO date of the last value.
    pub as_of: SharedString,
    /// The window the figures cover ("1Y"), shown beside them.
    #[prop(skip_none)]
    pub window: Option<SharedString>,
    /// Annualized volatility, in percent.
    #[prop(skip_none)]
    pub volatility_percent: Option<f64>,
    /// Maximum drawdown, in percent, as a negative number.
    #[prop(skip_none)]
    pub max_drawdown_percent: Option<f64>,
    /// ISO date of the peak before the maximum drawdown.
    #[prop(skip_none)]
    pub drawdown_peak: Option<SharedString>,
    /// ISO date of the trough of the maximum drawdown.
    #[prop(skip_none)]
    pub drawdown_trough: Option<SharedString>,
    /// Sharpe ratio.
    #[prop(skip_none)]
    pub sharpe: Option<f64>,
    /// Beta against the benchmark.
    #[prop(skip_none)]
    pub beta: Option<f64>,
    /// Share of the largest three positions, in percent.
    #[prop(skip_none)]
    pub top3_percent: Option<f64>,
}

/// A part of a portfolio with its share now and its target share.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct RebalanceRow {
    /// The asset class or position.
    pub label: SharedString,
    /// Its share now, in percent.
    pub current_percent: f64,
    /// Its target share, in percent.
    pub target_percent: f64,
}

/// What to buy and sell to bring a portfolio back to its targets.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct RebalanceSnapshot {
    /// ISO date of the prices the trades are estimated at.
    pub as_of: SharedString,
    /// ISO 4217 code the amounts are in.
    pub currency: SharedString,
    /// Total value of the portfolio.
    pub total_value: f64,
    /// The parts.
    pub rows: Vec<RebalanceRow>,
    /// How many percentage points a part may be off its target and be left alone (2 when not given).
    #[prop(skip_none)]
    pub tolerance: Option<f64>,
}

/// What a cash flow is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CashflowKind {
    /// A stock's dividend.
    #[default]
    Dividend,
    /// A fund's distribution.
    Distribution,
    /// A bond's coupon or a deposit's interest.
    Interest,
}

/// Where a cash flow stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CashflowStatus {
    /// Expected from past payments; not announced yet.
    #[default]
    Expected,
    /// Announced, not paid yet.
    Announced,
    /// Paid into the account.
    Received,
}

/// A dividend, distribution or interest payment.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct Cashflow {
    /// ISO payment date.
    pub date: SharedString,
    /// The security that pays.
    pub name: SharedString,
    /// What it is.
    pub kind: CashflowKind,
    /// The amount.
    pub amount: f64,
    /// Where it stands.
    pub status: CashflowStatus,
}

/// Payments into a portfolio by date.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct CashflowSnapshot {
    /// ISO date of the list.
    pub as_of: SharedString,
    /// ISO 4217 code the amounts are in.
    pub currency: SharedString,
    /// The payments, in the order to show.
    pub entries: Vec<Cashflow>,
    /// Payments not yet received in the next `upcoming_days`, added up.
    #[prop(skip_none)]
    pub upcoming_total: Option<f64>,
    /// The days `upcoming_total` covers.
    #[prop(skip_none)]
    pub upcoming_days: Option<u32>,
}

/// A maturity on a yield curve.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct Tenor {
    /// Its label as the market writes it ("3M", "10Y").
    pub label: SharedString,
    /// Its length in years (0.25 for three months).
    pub years: f64,
}

/// One curve: a yield per tenor.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct YieldCurveSeries {
    /// When or what the curve is ("Today", "1 month ago").
    pub label: SharedString,
    /// One yield per tenor, in percent; missing is null.
    pub yields: Vec<Option<f64>>,
}

/// Yields across maturities; the first curve is the current one, the others (dashed) are for comparison.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct YieldCurveSnapshot {
    /// ISO date of the current curve.
    pub as_of: SharedString,
    /// The bonds ("China government bonds").
    #[prop(skip_none)]
    pub name: Option<SharedString>,
    /// The maturities, shortest first.
    pub tenors: Vec<Tenor>,
    /// The curves, the current one first.
    pub curves: Vec<YieldCurveSeries>,
}
