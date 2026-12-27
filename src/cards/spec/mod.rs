//! Finance snapshot and display types: the wire contract fin-ui owns.
//!
//! [`contract`] states the value bounds, date and currency formats and cross-field rules of these types, and
//! `packages/fin-ui-spec` projects all of it (JSON Schema, TypeScript types, a validator and the limits) for JS
//! consumers. A required nullable member uses `Option` because NSH decodes both null and absence as `None`. Such
//! members emit explicit null; optional members use `skip_none` to omit absent values.

mod book;
mod chips;
mod companies;
pub mod contract;
mod crypto;
mod derivatives;
mod figure;
mod flows;
mod funding;
mod limits;
mod markers;
mod props;
mod sectors;
mod security;
mod signals;
mod snapshots;
mod supply;
mod trends;
mod valuation;
mod web;
mod wire;

pub use book::*;
pub use chips::*;
pub use companies::*;
pub use crypto::*;
pub use derivatives::*;
pub use figure::*;
pub use flows::*;
pub use funding::*;
pub use limits::*;
pub use markers::*;
pub use props::*;
pub use sectors::*;
pub use security::*;
pub use signals::*;
pub use snapshots::*;
pub use supply::*;
pub use trends::*;
pub use valuation::*;
pub use web::*;
pub use wire::Record;

use nsh_core::prelude::*;

use crate::core::format::{AmountUnit, ChangeUnit, Measure};

/// The scale an amount is given in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum Unit {
    #[default]
    One,
    Thousand,
    #[prop(rename = "ten_thousand")]
    TenThousand,
    Million,
    #[prop(rename = "hundred_million")]
    HundredMillion,
    Trillion,
}

impl From<Unit> for AmountUnit {
    fn from(unit: Unit) -> Self {
        match unit {
            Unit::One => Self::One,
            Unit::Thousand => Self::Thousand,
            Unit::TenThousand => Self::TenThousand,
            Unit::Million => Self::Million,
            Unit::HundredMillion => Self::HundredMillion,
            Unit::Trillion => Self::Trillion,
        }
    }
}

/// What a figure measures, which decides how it is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MetricKind {
    /// Money, in the snapshot's unit.
    #[default]
    Amount,
    /// Per share: a price, EPS.
    #[prop(rename = "per_share")]
    PerShare,
    /// A percentage: 1.23 is 1.23%.
    Percent,
    /// A ratio or multiple: P/E.
    Ratio,
    /// A count: shares, holders.
    Count,
    /// Days: DSO.
    Days,
}

impl MetricKind {
    /// The formatter's measure, an amount in `unit`.
    #[must_use]
    pub fn measure(self, unit: Unit) -> Measure {
        match self {
            Self::Amount => Measure::Amount(unit.into()),
            Self::PerShare => Measure::PerShare,
            Self::Percent => Measure::Percent,
            Self::Ratio => Measure::Ratio,
            Self::Count => Measure::Count,
            Self::Days => Measure::Days,
        }
    }
}

/// How a precomputed change is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChangeKind {
    /// Percent change.
    #[default]
    Percent,
    /// Percentage points (a percent metric only).
    Pp,
    /// The difference, in the metric's own measure.
    Abs,
}

impl From<ChangeKind> for ChangeUnit {
    fn from(kind: ChangeKind) -> Self {
        match kind {
            ChangeKind::Percent => Self::Percent,
            ChangeKind::Pp => Self::Pp,
            ChangeKind::Abs => Self::Abs,
        }
    }
}

/// A declared metric, with an ID used in snapshot records.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct Metric {
    /// The metric identifier.
    pub id: SharedString,
    /// The data tool's display label.
    pub label: SharedString,
    /// The measure of the figures.
    pub kind: MetricKind,
}

/// The report that supplies a set of metrics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ReportKind {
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
    /// Financial ratios.
    Ratios,
}

/// The fiscal span covered by a reporting period.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PeriodType {
    /// Full fiscal year.
    #[default]
    #[prop(rename = "FY")]
    Fy,
    /// First half of the fiscal year.
    #[prop(rename = "H1")]
    H1,
    /// First fiscal quarter.
    #[prop(rename = "Q1")]
    Q1,
    /// Second fiscal quarter.
    #[prop(rename = "Q2")]
    Q2,
    /// Third fiscal quarter.
    #[prop(rename = "Q3")]
    Q3,
    /// Fourth fiscal quarter.
    #[prop(rename = "Q4")]
    Q4,
    /// First nine months of the fiscal year.
    #[prop(rename = "9M")]
    NineMonths,
    /// Trailing twelve months.
    #[prop(rename = "TTM")]
    Ttm,
}

/// A fiscal reporting period.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct Period {
    /// ISO period-end date.
    pub period_end: SharedString,
    /// Fiscal span.
    pub period_type: PeriodType,
}
