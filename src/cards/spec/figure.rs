use nsh_core::prelude::*;

use super::{ChangeKind, MetricKind, Subject, Unit};

/// A figure's change, as the data tool computed it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FigureChange {
    /// The change.
    pub value: f64,
    /// How the change is measured.
    pub kind: ChangeKind,
}

/// One verified figure, written on a single line: what it is of, its value, its move and its time.
///
/// The Host requires a unit for an amount and a currency for an amount or a per-share figure. Only a percent figure
/// can have a percentage-point change.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FigureChipSnapshot {
    /// ISO date or UTC timestamp of the figure.
    pub as_of: SharedString,
    /// What the figure is of, as the data tool wrote it.
    pub label: SharedString,
    /// The security the figure is about, when it is about one, as the data tool returned it.
    #[prop(skip_none)]
    pub subject: Option<Subject>,
    /// The figure.
    pub value: f64,
    /// The kind of figure.
    pub kind: MetricKind,
    /// Unit of an amount, when supplied.
    #[prop(skip_none)]
    pub unit: Option<Unit>,
    /// Three-letter currency code when supplied.
    #[prop(skip_none)]
    pub currency: Option<SharedString>,
    /// How the figure changed, when reported.
    #[prop(skip_none)]
    pub change: Option<FigureChange>,
    /// The data source's display name, as the data tool gave it ("HKEX filings"), when it names one.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}
