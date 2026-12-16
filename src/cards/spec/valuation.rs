use nsh_core::prelude::*;

use super::Subject;

use super::MissingReasons;
use super::{ChangeKind, MetricKind, Unit};

/// A KPI's change, as the data tool computed it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct KpiChange {
    /// The change, or null.
    pub value: Option<f64>,
    /// How the change is measured.
    pub unit: ChangeKind,
    /// What the change compares with, such as "Q3 2026" or "consensus".
    #[prop(skip_none)]
    pub vs: Option<SharedString>,
}

/// One headline figure.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct Kpi {
    /// Identifier unique in the snapshot.
    pub id: SharedString,
    /// The label as the data tool wrote it.
    pub label: SharedString,
    /// The kind of figure.
    pub kind: MetricKind,
    /// The figure, or null.
    pub value: Option<f64>,
    /// How the figure changed, when reported.
    #[prop(skip_none)]
    pub change: Option<KpiChange>,
}

/// Headline figures of one subject.
///
/// The Host requires unique IDs, a unit for amounts, and a currency for amounts
/// and per-share figures. Only percent KPIs can have a percentage-point change.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct KpiSnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// The security the snapshot is about, as the data tool returned it.
    pub subject: Subject,
    /// Three-letter currency code when supplied.
    #[prop(skip_none)]
    pub currency: Option<SharedString>,
    /// Unit of amount figures, when supplied.
    #[prop(skip_none)]
    pub unit: Option<Unit>,
    /// Headline figures, in the tool's order.
    pub items: Vec<Kpi>,
    /// Why some null figures are missing, when the tool says.
    #[prop(skip_none)]
    pub missing_reasons: Option<MissingReasons>,
    /// The data source's display name, as the data tool gave it ("HKEX filings"), when it names one.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}

/// A sensitivity result's label and measure.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct SensitivityMetric {
    /// Result label.
    pub label: SharedString,
    /// Result measure.
    pub kind: MetricKind,
}

/// The measures an assumption axis can use without a currency scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SensitivityAxisKind {
    /// Per-share figure.
    #[prop(rename = "per_share")]
    PerShare,
    /// Percentage.
    #[default]
    Percent,
    /// Multiple.
    Ratio,
    /// Count.
    Count,
    /// Days.
    Days,
}

impl From<SensitivityAxisKind> for MetricKind {
    fn from(kind: SensitivityAxisKind) -> Self {
        match kind {
            SensitivityAxisKind::PerShare => Self::PerShare,
            SensitivityAxisKind::Percent => Self::Percent,
            SensitivityAxisKind::Ratio => Self::Ratio,
            SensitivityAxisKind::Count => Self::Count,
            SensitivityAxisKind::Days => Self::Days,
        }
    }
}

/// The assumptions on one sensitivity axis. The Host requires unique values.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct SensitivityAxis {
    /// Name of the assumption.
    pub label: SharedString,
    /// Measure of its values.
    pub kind: SensitivityAxisKind,
    /// Values in display order.
    pub values: Vec<f64>,
}

/// Coordinates of the base case.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct SensitivityBase {
    /// Zero-based row.
    pub row: usize,
    /// Zero-based column.
    pub column: usize,
}

/// A reference figure to compare with the grid's values.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct SensitivityReference {
    /// Reference label, such as "Last close".
    pub label: SharedString,
    /// Reference figure in the grid's measure.
    pub value: f64,
}

/// A two-way valuation sensitivity grid.
///
/// The Host requires a unit for amounts and a currency for amounts and per-share
/// figures. The grid must have one row per row assumption and one cell per
/// column assumption in each row. Base coordinates must be in bounds.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ValuationSensitivitySnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// The security the snapshot is about, as the data tool returned it.
    pub subject: Subject,
    /// Three-letter currency code when supplied.
    #[prop(skip_none)]
    pub currency: Option<SharedString>,
    /// Unit of an amount result, when supplied.
    #[prop(skip_none)]
    pub unit: Option<Unit>,
    /// Label and measure of the grid's results.
    pub metric: SensitivityMetric,
    /// Row assumption axis.
    pub rows: SensitivityAxis,
    /// Column assumption axis.
    pub columns: SensitivityAxis,
    /// Row-major results, with nulls for missing figures.
    pub values: Vec<Vec<Option<f64>>>,
    /// Highlighted base coordinates, when supplied.
    #[prop(skip_none)]
    pub base: Option<SensitivityBase>,
    /// Reference to compare with, when supplied.
    #[prop(skip_none)]
    pub reference: Option<SensitivityReference>,
    /// Why some null results are missing, when the tool says.
    #[prop(skip_none)]
    pub missing_reasons: Option<MissingReasons>,
    /// The data source's display name, as the data tool gave it ("HKEX filings"), when it names one.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}
