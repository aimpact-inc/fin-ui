use nsh_core::prelude::*;

use super::Subject;

/// A dated closing price, encoded as the JS tuple `[date, price]`.
pub type PricePoint = InContext<SharedString, f64>;

/// How prices are adjusted for corporate actions (splits, dividends).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum AdjustmentBasis {
    /// Prices as traded.
    Unadjusted,
    /// Earlier prices adjusted to the latest share basis.
    Forward,
    /// Later prices adjusted to the earliest share basis.
    Backward,
}

/// A series of closing prices. The Host requires strictly ascending dates.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PriceChartSnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// The security the snapshot is about, as the data tool returned it.
    pub subject: Subject,
    /// Three-letter currency code.
    pub currency: SharedString,
    /// How the prices are adjusted for corporate actions, when the tool states it.
    #[prop(skip_none)]
    pub adjustment_basis: Option<AdjustmentBasis>,
    /// Dated closing prices.
    pub points: Vec<PricePoint>,
    /// The data source's display name, as the data tool gave it ("HKEX filings"), when it names one.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}

/// One daily bar and its traded volume.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PriceBar {
    /// ISO trading date.
    pub date: SharedString,
    /// Opening price, or null.
    pub open: Option<f64>,
    /// High price, or null.
    pub high: Option<f64>,
    /// Low price, or null.
    pub low: Option<f64>,
    /// Closing price.
    pub close: f64,
    /// Number of shares traded, or null.
    pub volume: Option<u64>,
}

/// OHLCV data. The Host requires strictly ascending bar dates.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PriceTrendSnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// The security the snapshot is about, as the data tool returned it.
    pub subject: Subject,
    /// Three-letter currency code.
    pub currency: SharedString,
    /// How the prices are adjusted for corporate actions, when the tool states it.
    #[prop(skip_none)]
    pub adjustment_basis: Option<AdjustmentBasis>,
    /// Dated bars. Indicators derive from these bars.
    pub bars: Vec<PriceBar>,
    /// The data source's display name, as the data tool gave it ("HKEX filings"), when it names one.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}

/// How a series participates in a relative comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum RelativeSeriesRole {
    /// A security being compared.
    #[default]
    Subject,
    /// A benchmark used for comparison.
    Benchmark,
}

/// One series of levels in a relative comparison.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct RelativeSeries {
    /// Display name.
    pub name: SharedString,
    /// Role in the comparison.
    pub role: RelativeSeriesRole,
    /// A level or null for each date.
    pub values: Vec<Option<f64>>,
}

/// Series compared from a common start date.
///
/// The Host requires strictly ascending dates, one value per date in each
/// series, and a positive first value in each series.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct RelativeTrendSnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// Common dates of the series.
    pub dates: Vec<SharedString>,
    /// Series to compare.
    pub series: Vec<RelativeSeries>,
    /// The data source's display name, as the data tool gave it ("HKEX filings"), when it names one.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}

/// Financial figures for a reporting period, in ones of the currency.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FinancialPeriod {
    /// ISO period-end date.
    pub period_end: SharedString,
    /// Revenue, or null.
    pub revenue: Option<f64>,
    /// Net income attributable to the parent, or null.
    pub parent_net_income: Option<f64>,
}

/// A set of dated financial figures. The Host requires nondecreasing period-end dates.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FinancialTrendSnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// The security the snapshot is about, as the data tool returned it.
    pub subject: Subject,
    /// Three-letter currency code.
    pub currency: SharedString,
    /// Financial reporting periods.
    pub periods: Vec<FinancialPeriod>,
    /// The data source's display name, as the data tool gave it ("HKEX filings"), when it names one.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}
