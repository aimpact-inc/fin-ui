use nsh_core::prelude::*;

use super::MissingReasons;
use super::{Metric, Period, PeriodType, Record, ReportKind, Unit};

/// A comparison of two reporting periods.
///
/// The Host requires unique metric IDs and exactly those keys in `values`.
/// If there is no previous period, every previous value must be null.
/// Otherwise, the current and previous date/type pairs must differ.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct MetricCompareSnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// The security the snapshot is about, as the data tool returned it.
    pub subject: Subject,
    /// Three-letter currency code.
    pub currency: SharedString,
    /// Unit of amount metrics.
    pub unit: Unit,
    /// Report supplying the metrics.
    pub report_kind: ReportKind,
    /// Current reporting period.
    pub current: Period,
    /// Previous reporting period, or null.
    pub previous: Option<Period>,
    /// Metrics declared by the data tool.
    pub metrics: Vec<Metric>,
    /// Comparison values keyed by metric ID.
    pub values: Record<MetricCompareValues>,
    /// Why some null figures are missing, when the tool says.
    #[prop(skip_none)]
    pub missing_reasons: Option<MissingReasons>,
    /// The data source's display name, as the data tool gave it ("HKEX filings"), when it names one.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}

/// The pair of figures compared for a metric.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct MetricCompareValues {
    /// Current figure, or null.
    pub current: Option<f64>,
    /// Previous figure, or null.
    pub previous: Option<f64>,
}

/// The financial statements supported by the statement chart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StatementReportKind {
    /// Income statement.
    #[default]
    #[prop(rename = "income_statement")]
    IncomeStatement,
    /// Balance sheet.
    #[prop(rename = "balance_sheet")]
    BalanceSheet,
    /// Cash flow statement.
    #[prop(rename = "cash_flow")]
    CashFlow,
}

impl From<StatementReportKind> for ReportKind {
    fn from(kind: StatementReportKind) -> Self {
        match kind {
            StatementReportKind::IncomeStatement => Self::IncomeStatement,
            StatementReportKind::BalanceSheet => Self::BalanceSheet,
            StatementReportKind::CashFlow => Self::CashFlow,
        }
    }
}

/// The only metric kind accepted by a statement chart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AmountMetricKind {
    /// An amount in the snapshot's currency and unit.
    #[default]
    Amount,
}

/// A statement line which always measures an amount.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct AmountMetric {
    /// The metric identifier.
    pub id: SharedString,
    /// The data tool's display label.
    pub label: SharedString,
    /// The amount kind.
    pub kind: AmountMetricKind,
}

/// The amount metrics for one fiscal period.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct StatementPeriod {
    /// ISO period-end date.
    pub period_end: SharedString,
    /// Fiscal span.
    pub period_type: PeriodType,
    /// Amounts or explicit nulls keyed by metric ID.
    pub metrics: Record<Option<f64>>,
}

/// Statement lines for one or more reporting periods.
///
/// The Host requires unique metric IDs and date/type pairs, and every period's
/// metric record must have exactly the declared IDs.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct StatementChartSnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// The security the snapshot is about, as the data tool returned it.
    pub subject: Subject,
    /// Three-letter currency code.
    pub currency: SharedString,
    /// Unit of the figures.
    pub unit: Unit,
    /// Financial statement supplying the figures.
    pub report_kind: StatementReportKind,
    /// Declared statement lines.
    pub metrics: Vec<AmountMetric>,
    /// Periods and their figures.
    pub periods: Vec<StatementPeriod>,
    /// The data source's display name, as the data tool gave it ("HKEX filings"), when it names one.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}

/// A shareholder and their disclosed holding.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct Shareholder {
    /// Holder name.
    pub name: SharedString,
    /// Percentage held.
    pub held_percent: f64,
    /// Number of shares held.
    pub held_shares: u64,
    /// ISO date of the holder's latest filing, when it differs by holder.
    #[prop(skip_none)]
    pub as_of: Option<SharedString>,
}

/// Disclosed holdings and shareholder totals.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ShareholdingSnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// The security the snapshot is about, as the data tool returned it.
    pub subject: Subject,
    /// Holders included in the snapshot.
    pub holders: Vec<Shareholder>,
    /// Total number of holders.
    pub total_holders: u64,
    /// Percentage of shares in free float, when reported.
    #[prop(skip_none)]
    pub free_float_percent: Option<f64>,
    /// Total issued shares, when reported.
    #[prop(skip_none)]
    pub issued_shares: Option<u64>,
    /// Percentage held by everyone outside `holders` ("Other / Public"), when the data tool reports it.
    #[prop(skip_none)]
    pub other_percent: Option<f64>,
    /// The data source's display name, as the data tool gave it ("HKEX filings"), when it names one.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}

/// A category of corporate action or announcement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum EventType {
    /// Dividend.
    Dividend,
    /// Share buyback.
    Buyback,
    /// Share split.
    Split,
    /// Share consolidation.
    Consolidation,
    /// Bonus issue.
    Bonus,
    /// Rights issue.
    Rights,
    /// Placing.
    Placing,
    /// Results announcement.
    Earnings,
    /// Disclosure of interests by a director, chief executive or substantial shareholder.
    Insider,
    /// Initial public offering milestone.
    Ipo,
    /// Lock-up expiry.
    Lockup,
    /// Company announcement.
    Announcement,
    /// Other event.
    #[default]
    Other,
}

/// Tool-supplied link text and address. The Host controls whether it can open.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct EventLink {
    /// Display text.
    pub label: SharedString,
    /// Link address.
    pub url: SharedString,
}

/// A single dated corporate event.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FinanceEvent {
    /// ISO date of the event.
    pub date: SharedString,
    /// Event category.
    #[prop(rename = "type")]
    pub r#type: EventType,
    /// Event title from the data tool.
    pub title: SharedString,
    /// Event terms, when provided.
    #[prop(skip_none)]
    pub terms: Option<SharedString>,
    /// A related link, when provided.
    #[prop(skip_none)]
    pub link: Option<EventLink>,
}

/// Dated corporate events. The Host requires dates in nonincreasing order.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct EventTimelineSnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// The security the snapshot is about, as the data tool returned it.
    pub subject: Subject,
    /// Events from newest to oldest.
    pub events: Vec<FinanceEvent>,
    /// The data source's display name, as the data tool gave it ("HKEX filings"), when it names one.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}

/// One watchlist entry with a precomputed change.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ChangeListEntry {
    /// Security code.
    pub code: SharedString,
    /// Security name.
    pub name: SharedString,
    /// Change in percent, or null.
    pub change_percent: Option<f64>,
    /// Sparkline values. The Host allows an empty series or at least two points.
    pub series: Vec<f64>,
    /// Note from the data tool.
    pub note: SharedString,
}

/// Changes for a watchlist.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ChangeListSnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// Watchlist entries, in tool order.
    pub items: Vec<ChangeListEntry>,
    /// The data source's display name, as the data tool gave it ("HKEX filings"), when it names one.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}

/// The security a single-subject snapshot is about. Cards show it, and the Host exempts its code from the number
/// check, only from the bound snapshot: never from model-written props.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct Subject {
    /// Security code, such as `0700.HK`.
    pub code: SharedString,
    /// Display name.
    pub name: SharedString,
}
