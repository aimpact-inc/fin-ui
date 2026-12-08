use nsh_core::prelude::*;

use super::{Metric, Record, Unit};

/// A company in a metric table or comparison.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct Company {
    /// Company code, used as a record key.
    pub code: SharedString,
    /// Display name.
    pub name: SharedString,
    /// Three-letter currency code when reported.
    #[prop(skip_none)]
    pub currency: Option<SharedString>,
}

/// A peer comparison across one or more metrics.
///
/// The Host requires unique metric IDs and company codes, exactly those IDs
/// in the values record, and exactly those codes in each row. The subject must
/// be a declared company. Amount metrics require a unit. Amount and per-share
/// metrics require every company to have the same currency.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PeerComparisonSnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// Unit of amount metrics, when supplied.
    #[prop(skip_none)]
    pub unit: Option<Unit>,
    /// Code of the company being compared with its peers.
    pub subject: SharedString,
    /// Metrics, in display order.
    pub metrics: Vec<Metric>,
    /// Companies, in display order.
    pub companies: Vec<Company>,
    /// Figures or explicit nulls keyed by metric ID and company code.
    pub values: Record<Record<Option<f64>>>,
}

/// A reported figure and its own date.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct MetricTableCell {
    /// The reported figure.
    pub value: f64,
    /// ISO date of this figure.
    pub as_of: SharedString,
}

/// A table of figures by metric and company.
///
/// The Host requires unique metric IDs and company codes, exactly those IDs
/// in the cells record, and exactly those codes in each row. Amount metrics
/// require a unit. Amount and per-share metrics require a currency for each
/// company, which may differ between companies.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct MetricTableSnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// Unit of amount metrics, when supplied.
    #[prop(skip_none)]
    pub unit: Option<Unit>,
    /// Metrics, in row order.
    pub metrics: Vec<Metric>,
    /// Companies, in column order.
    pub companies: Vec<Company>,
    /// Dated figures or explicit nulls keyed by metric ID and company code.
    pub cells: Record<Record<Option<MetricTableCell>>>,
}
