//! The value types the cards' props share, named as in the widget spec (snake_case values, camelCase fields).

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
}

impl From<Unit> for AmountUnit {
    fn from(unit: Unit) -> Self {
        match unit {
            Unit::One => Self::One,
            Unit::Thousand => Self::Thousand,
            Unit::TenThousand => Self::TenThousand,
            Unit::Million => Self::Million,
            Unit::HundredMillion => Self::HundredMillion,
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
