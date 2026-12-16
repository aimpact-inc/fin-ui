//! The data of the fixed-income bond cards and charts, as the data tool returns it.
//!
//! Covers Phase 1 (bond quote, dealer quotes, risk analytics, terms, quote book, calculator),
//! Phase 2 (price/yield dual-axis chart, credit spread heatmap, new-issue pricing matrix, maturity
//! wall, stacked bar + line chart, multi-curve comparison, yield-tenor scatter), and Phase 3
//! (rating changes, default tracker, new issues, bond offers, league tables, peer rankings, rating
//! distribution, 7x24 newsflash, unusual moves, and market ticker).

use nsh_core::prelude::*;

/// Day-count convention for fixed-income accrual and year-fraction calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BondDayCount {
    #[default]
    Act365,
    Act360,
    ActAct,
    Thirty360,
}

impl BondDayCount {
    /// The same convention in the core's terms.
    #[must_use]
    pub const fn core(self) -> crate::core::bonds::DayCount {
        use crate::core::bonds::DayCount as D;
        match self {
            Self::Act365 => D::Act365,
            Self::Act360 => D::Act360,
            Self::ActAct => D::ActAct,
            Self::Thirty360 => D::Thirty360,
        }
    }
}

/// Coupon compounding frequency per year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BondCompounding {
    #[default]
    SemiAnnual,
    Annual,
    Quarterly,
}

impl BondCompounding {
    /// The same frequency in the core's terms.
    #[must_use]
    pub const fn core(self) -> crate::core::bonds::Compounding {
        use crate::core::bonds::Compounding as C;
        match self {
            Self::SemiAnnual => C::SemiAnnual,
            Self::Annual => C::Annual,
            Self::Quarterly => C::Quarterly,
        }
    }
}

/// Side of a dealer quote or order book.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum QuoteSide {
    #[default]
    Bid,
    Ask,
}

/// Direction of an issuer or bond credit rating action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum RatingDirection {
    #[default]
    Affirm,
    Upgrade,
    Downgrade,
    Watch,
}

/// Classification of an intraday or session unusual price/yield move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum UnusualMoveKind {
    #[default]
    Amplitude,
    Rise,
    Fall,
}

// -----------------------------------------------------------------------------
// Phase 1: Core bond quote, dealer levels, risk analytics, terms, book, calculator
// -----------------------------------------------------------------------------

/// Headline quote and key analytics for a single bond.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondQuoteSnapshot {
    pub as_of: SharedString,
    pub name: SharedString,
    pub isin: SharedString,
    pub issuer: SharedString,
    pub currency: SharedString,
    #[prop(skip_none)]
    pub category: Option<SharedString>,
    #[prop(skip_none)]
    pub status: Option<SharedString>,
    #[prop(skip_none)]
    pub rating: Option<SharedString>,
    #[prop(skip_none)]
    pub price: Option<f64>,
    #[prop(skip_none)]
    pub ytm_percent: Option<f64>,
    #[prop(skip_none)]
    pub change_percent: Option<f64>,
    #[prop(skip_none)]
    pub change_bps: Option<f64>,
    #[prop(skip_none)]
    pub coupon_percent: Option<f64>,
    #[prop(skip_none)]
    pub maturity_date: Option<SharedString>,
    #[prop(skip_none)]
    pub remaining_years: Option<f64>,
    #[prop(skip_none)]
    pub clean_price: Option<f64>,
    #[prop(skip_none)]
    pub accrued_interest: Option<f64>,
    #[prop(skip_none)]
    pub modified_duration: Option<f64>,
    #[prop(skip_none)]
    pub g_spread_bps: Option<f64>,
}

/// One side (bid, mid, or ask) of a dealer or valuation source's quote.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct DealerQuoteLevel {
    #[prop(skip_none)]
    pub price: Option<f64>,
    #[prop(skip_none)]
    pub yield_percent: Option<f64>,
    #[prop(skip_none)]
    pub change_bps: Option<f64>,
}

/// One pricing source's bid, mid, and ask quote levels.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct DealerQuoteSource {
    pub source: SharedString,
    pub bid: DealerQuoteLevel,
    pub mid: DealerQuoteLevel,
    pub ask: DealerQuoteLevel,
}

/// Multi-source dealer and valuation quote comparison for a bond.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct DealerQuoteSnapshot {
    pub as_of: SharedString,
    pub bond_name: SharedString,
    #[prop(skip_none)]
    pub isin: Option<SharedString>,
    pub sources: Vec<DealerQuoteSource>,
}

/// One row of a bond risk / spread analytics table across bid, mid, and ask.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondRiskRow {
    pub label: SharedString,
    #[prop(skip_none)]
    pub bid: Option<f64>,
    #[prop(skip_none)]
    pub mid: Option<f64>,
    #[prop(skip_none)]
    pub ask: Option<f64>,
    #[prop(skip_none)]
    pub unit: Option<SharedString>,
    #[prop(skip_none)]
    pub colored: Option<bool>,
}

/// Risk sensitivities and spread metrics for a bond.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondRiskSnapshot {
    pub as_of: SharedString,
    pub bond_name: SharedString,
    pub rows: Vec<BondRiskRow>,
}

/// One key-value bond term entry.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondTermItem {
    pub label: SharedString,
    pub value: SharedString,
}

/// A titled group of bond issuance, structure, or covenant terms.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondTermSection {
    pub title: SharedString,
    pub items: Vec<BondTermItem>,
}

/// Grouped bond reference terms and indenture summary.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondTermsSnapshot {
    pub as_of: SharedString,
    pub bond_name: SharedString,
    pub sections: Vec<BondTermSection>,
}

/// One dealer's bid or ask entry in a bond quote book.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct DealerBookEntry {
    pub offerer: SharedString,
    #[prop(skip_none)]
    pub price: Option<f64>,
    #[prop(skip_none)]
    pub quantity: Option<f64>,
    #[prop(skip_none)]
    pub yield_percent: Option<f64>,
}

/// Two-sided OTC dealer quote book for a bond.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondQuoteBookSnapshot {
    pub as_of: SharedString,
    pub bond_name: SharedString,
    pub issuer: SharedString,
    pub isin: SharedString,
    pub currency: SharedString,
    #[prop(skip_none)]
    pub rating: Option<SharedString>,
    #[prop(skip_none)]
    pub remaining_term: Option<SharedString>,
    #[prop(skip_none)]
    pub quantity_unit: Option<SharedString>,
    pub bids: Vec<DealerBookEntry>,
    pub asks: Vec<DealerBookEntry>,
    #[prop(skip_none)]
    pub preview_rows: Option<u32>,
}

/// Initial inputs and defaults for an interactive price/yield bond calculator.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondCalculatorSnapshot {
    pub bond_name: SharedString,
    #[prop(skip_none)]
    pub isin: Option<SharedString>,
    pub currency: SharedString,
    pub coupon_percent: f64,
    pub maturity_date: SharedString,
    pub settlement_date: SharedString,
    pub default_face_value: f64,
    #[prop(skip_none)]
    pub default_price: Option<f64>,
    #[prop(skip_none)]
    pub default_yield_percent: Option<f64>,
    #[prop(skip_none)]
    pub day_count: Option<BondDayCount>,
    #[prop(skip_none)]
    pub compounding: Option<BondCompounding>,
    /// Coupons fall on the last day of each month, which needs a month-end `maturity_date`;
    /// otherwise they keep the maturity's day of month. Absent means `false`.
    #[prop(skip_none)]
    pub end_of_month: Option<bool>,
}

// -----------------------------------------------------------------------------
// Phase 2: Fixed-income charts and analytical matrices
// -----------------------------------------------------------------------------

/// One timestamped price and yield observation on a bond time series.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondPriceYieldPoint {
    pub label: SharedString,
    #[prop(skip_none)]
    pub price: Option<f64>,
    #[prop(skip_none)]
    pub yield_percent: Option<f64>,
}

/// Dual-axis bond price and yield chart snapshot (intraday or historical).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondPriceYieldSnapshot {
    pub as_of: SharedString,
    pub bond_name: SharedString,
    pub currency: SharedString,
    pub intraday: bool,
    #[prop(skip_none)]
    pub avg_price: Option<f64>,
    #[prop(skip_none)]
    pub prev_close: Option<f64>,
    pub points: Vec<BondPriceYieldPoint>,
    #[prop(skip_none)]
    pub day_markers: Option<Vec<u32>>,
}

/// One rating-by-tenor cell in a credit spread change heatmap.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct CreditHeatmapCell {
    pub row: u32,
    pub col: u32,
    #[prop(skip_none)]
    pub bps: Option<f64>,
    pub count: u32,
}

/// Rating-by-tenor diverging credit spread change heatmap.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct CreditHeatmapSnapshot {
    pub as_of: SharedString,
    #[prop(skip_none)]
    pub category: Option<SharedString>,
    #[prop(skip_none)]
    pub threshold_bps: Option<f64>,
    pub ratings: Vec<SharedString>,
    pub tenors: Vec<SharedString>,
    pub cells: Vec<CreditHeatmapCell>,
}

/// One rating-by-tenor cell in a new-issue pricing matrix.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PricingMatrixCell {
    pub row: u32,
    pub col: u32,
    #[prop(skip_none)]
    pub mid_ytm: Option<f64>,
    #[prop(skip_none)]
    pub issue_yield: Option<f64>,
    #[prop(skip_none)]
    pub coupon: Option<f64>,
    pub count: u32,
}

/// Rating-by-tenor primary vs. secondary new-issue pricing matrix.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct NewIssuePricingSnapshot {
    pub as_of: SharedString,
    #[prop(skip_none)]
    pub category: Option<SharedString>,
    pub ratings: Vec<SharedString>,
    pub tenors: Vec<SharedString>,
    pub cells: Vec<PricingMatrixCell>,
}

/// One maturity period bucket in a maturity wall chart.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct MaturityBucket {
    pub label: SharedString,
    pub volume: f64,
    pub bond_count: u32,
}

/// Upcoming debt maturity wall by period.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct MaturityWallSnapshot {
    pub as_of: SharedString,
    pub currency: SharedString,
    pub unit_label: SharedString,
    pub buckets: Vec<MaturityBucket>,
}

/// One stacked bar segment series across periods.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct StackedBarSeries {
    pub label: SharedString,
    pub values: Vec<f64>,
}

/// Stacked bar chart with an overlay total or rate line across periods.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct StackedBarLineSnapshot {
    pub as_of: SharedString,
    pub bar_unit: SharedString,
    pub line_label: SharedString,
    #[prop(skip_none)]
    pub line_unit: Option<SharedString>,
    pub periods: Vec<SharedString>,
    pub stacks: Vec<StackedBarSeries>,
    pub line_values: Vec<Option<f64>>,
}

/// One point on a bond yield, spread, or term-structure curve.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondCurvePoint {
    pub x: f64,
    #[prop(skip_none)]
    pub x_label: Option<SharedString>,
    #[prop(skip_none)]
    pub y: Option<f64>,
}

/// One named curve series for multi-curve comparison.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondCurveSeries {
    pub label: SharedString,
    pub points: Vec<BondCurvePoint>,
}

/// Multi-curve comparison chart (e.g., issuer curve vs. sector or sovereign benchmark).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondCurveCompareSnapshot {
    pub as_of: SharedString,
    pub x_label: SharedString,
    pub y_label: SharedString,
    #[prop(skip_none)]
    pub y_unit: Option<SharedString>,
    pub curves: Vec<BondCurveSeries>,
}

/// One bond plotted by remaining tenor and yield.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct YieldTenorPoint {
    pub label: SharedString,
    #[prop(skip_none)]
    pub issuer: Option<SharedString>,
    pub category: SharedString,
    pub tenor_years: f64,
    pub yield_percent: f64,
    #[prop(skip_none)]
    pub price: Option<f64>,
    #[prop(skip_none)]
    pub rating: Option<SharedString>,
}

/// Scatter plot of bonds by remaining tenor (years) and yield (%).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct YieldTenorScatterSnapshot {
    pub as_of: SharedString,
    pub x_label: SharedString,
    pub y_label: SharedString,
    pub points: Vec<YieldTenorPoint>,
}

// -----------------------------------------------------------------------------
// Phase 3: Credit events, primary market, rankings, newsflash, and market feeds
// -----------------------------------------------------------------------------

/// One credit rating action row.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct RatingChangeRow {
    pub issuer: SharedString,
    pub sector: SharedString,
    pub direction: RatingDirection,
    pub action_label: SharedString,
    pub current_rating: SharedString,
    #[prop(skip_none)]
    pub previous_rating: Option<SharedString>,
    pub agency: SharedString,
    pub date: SharedString,
    #[prop(skip_none)]
    pub report_title: Option<SharedString>,
}

/// Recent credit rating upgrades, downgrades, watches, and affirmations.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct RatingChangesSnapshot {
    pub as_of: SharedString,
    pub rows: Vec<RatingChangeRow>,
}

/// One defaulted bond entry.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct DefaultBondItem {
    pub bond_name: SharedString,
    pub isin: SharedString,
    pub issuer: SharedString,
    pub bond_type: SharedString,
    pub industry: SharedString,
    pub default_type: SharedString,
    pub first_default_date: SharedString,
    #[prop(skip_none)]
    pub amount: Option<f64>,
    #[prop(skip_none)]
    pub currency: Option<SharedString>,
    #[prop(skip_none)]
    pub latest_progress: Option<SharedString>,
}

/// Credit default bond tracker list.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct DefaultBondSnapshot {
    pub as_of: SharedString,
    pub items: Vec<DefaultBondItem>,
}

/// One primary-market new bond issuance entry.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct NewIssueItem {
    pub issuer: SharedString,
    pub bond_name: SharedString,
    pub status: SharedString,
    #[prop(skip_none)]
    pub rating: Option<SharedString>,
    #[prop(skip_none)]
    pub tenor: Option<SharedString>,
    #[prop(skip_none)]
    pub scale: Option<SharedString>,
    #[prop(skip_none)]
    pub currency: Option<SharedString>,
    #[prop(skip_none)]
    pub coupon: Option<SharedString>,
    #[prop(skip_none)]
    pub pricing_date: Option<SharedString>,
    pub underwriters: Vec<SharedString>,
}

/// Primary-market new bond issue pipeline and recent pricings.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct NewIssueSnapshot {
    pub as_of: SharedString,
    pub items: Vec<NewIssueItem>,
}

/// One bond tender, exchange, or consent solicitation offer.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondOfferItem {
    pub issuer: SharedString,
    pub bond_name: SharedString,
    pub category: SharedString,
    #[prop(skip_none)]
    pub offer_price: Option<f64>,
    #[prop(skip_none)]
    pub mid_price: Option<f64>,
    #[prop(skip_none)]
    pub industry: Option<SharedString>,
    #[prop(skip_none)]
    pub start_date: Option<SharedString>,
    #[prop(skip_none)]
    pub end_date: Option<SharedString>,
    #[prop(skip_none)]
    pub status: Option<SharedString>,
}

/// Active and recent bond tender/exchange offers.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BondOfferSnapshot {
    pub as_of: SharedString,
    pub items: Vec<BondOfferItem>,
}

/// One ranked institution row in an underwriter or dealer league table.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct LeagueTableRow {
    pub rank: u32,
    pub name: SharedString,
    pub score: f64,
    #[prop(skip_none)]
    pub deal_count: Option<u32>,
    #[prop(skip_none)]
    pub volume: Option<f64>,
}

/// Underwriter, bookrunner, or dealer league table.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct LeagueTableSnapshot {
    pub as_of: SharedString,
    #[prop(skip_none)]
    pub period_label: Option<SharedString>,
    pub score_label: SharedString,
    #[prop(skip_none)]
    pub volume_unit: Option<SharedString>,
    pub rows: Vec<LeagueTableRow>,
}

/// One peer bond or issuer inside a ranked peer-comparison section.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PeerRankItem {
    pub name: SharedString,
    #[prop(skip_none)]
    pub sub_label: Option<SharedString>,
    #[prop(skip_none)]
    pub value: Option<f64>,
    #[prop(skip_none)]
    pub secondary: Option<SharedString>,
    pub is_current: bool,
}

/// One metric's peer ranking section.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PeerRankSection {
    pub title: SharedString,
    #[prop(skip_none)]
    pub subtitle: Option<SharedString>,
    #[prop(skip_none)]
    pub unit: Option<SharedString>,
    #[prop(skip_none)]
    pub ascending: Option<bool>,
    pub items: Vec<PeerRankItem>,
}

/// Multi-section peer comparison ranking bars.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PeerRankSnapshot {
    pub as_of: SharedString,
    pub sections: Vec<PeerRankSection>,
}

/// One credit-rating bucket in a portfolio or sector distribution.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct RatingDistItem {
    pub rating: SharedString,
    pub percent: f64,
    pub count: u32,
}

/// Credit rating distribution bar and breakdown.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct RatingDistributionSnapshot {
    pub as_of: SharedString,
    pub total_bonds: u32,
    pub items: Vec<RatingDistItem>,
}

/// One 7x24 fixed-income newsflash item.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct NewsflashItem {
    pub id: SharedString,
    pub time: SharedString,
    pub title: SharedString,
    #[prop(skip_none)]
    pub summary: Option<SharedString>,
    #[prop(skip_none)]
    pub source: Option<SharedString>,
    pub important: bool,
    #[prop(skip_none)]
    pub tags: Option<Vec<SharedString>>,
}

/// One calendar day's group of newsflash items.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct NewsflashDayGroup {
    pub day_label: SharedString,
    pub items: Vec<NewsflashItem>,
}

/// Grouped 7x24 fixed-income newsflash timeline.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct NewsflashSnapshot {
    pub as_of: SharedString,
    pub groups: Vec<NewsflashDayGroup>,
}

/// One bond unusual price/amplitude move alert.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct UnusualMoveItem {
    pub time: SharedString,
    pub bond_name: SharedString,
    #[prop(skip_none)]
    pub issuer: Option<SharedString>,
    pub kind: UnusualMoveKind,
    pub value_percent: f64,
    #[prop(skip_none)]
    pub price: Option<f64>,
}

/// One date's group of unusual bond move alerts.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct UnusualMoveGroup {
    pub date_label: SharedString,
    pub items: Vec<UnusualMoveItem>,
}

/// Grouped unusual bond price/amplitude move monitor feed.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct UnusualMoveSnapshot {
    pub as_of: SharedString,
    pub groups: Vec<UnusualMoveGroup>,
}

/// One macro or sovereign benchmark quote on a market ticker strip.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct TickerBenchmarkItem {
    pub name: SharedString,
    pub price: f64,
    #[prop(skip_none)]
    pub change: Option<f64>,
    #[prop(skip_none)]
    pub change_percent: Option<f64>,
}

/// One compact unusual-move alert entry on a market ticker strip.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct TickerAlertItem {
    pub bond_name: SharedString,
    pub kind: UnusualMoveKind,
    pub value_percent: f64,
}

/// Fixed-income benchmark ticker strip paired with live unusual-move alerts.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct MarketTickerSnapshot {
    pub as_of: SharedString,
    pub benchmarks: Vec<TickerBenchmarkItem>,
    pub alerts: Vec<TickerAlertItem>,
}
