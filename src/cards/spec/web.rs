use nsh_core::prelude::*;

use super::{
    KpiSnapshot, MetricTableSnapshot, PeerComparisonSnapshot, Record, StatementChartSnapshot,
};

/// Whether the page gives a figure as positive or negative. A loss in brackets is negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum WebSign {
    #[default]
    Positive,
    Negative,
}

/// The scale a page prints a figure in. Wider than [`super::Unit`]: a page also prints cents and billions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum WebScale {
    /// A hundredth of the currency: cents, 分.
    Hundredth,
    #[default]
    One,
    Thousand,
    #[prop(rename = "ten_thousand")]
    TenThousand,
    Million,
    #[prop(rename = "hundred_million")]
    HundredMillion,
    Billion,
    Trillion,
}

/// A figure's scale and the quote that states it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct WebFigureScale {
    /// The scale the page prints.
    pub value: WebScale,
    /// ID of the quote that states the scale.
    pub cite: SharedString,
}

/// How a page prints one figure of the view.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct WebFigure {
    /// The name of the row or figure as the page prints it.
    pub row: SharedString,
    /// The digits as the page prints them, without sign or scale: `1,234.5`.
    pub digits: SharedString,
    /// The figure's sign.
    pub sign: WebSign,
    /// The scale the digits are in.
    pub scale: WebFigureScale,
    /// ID of the quote the digits are in.
    pub cite: SharedString,
}

/// Words of a page that the Host found in the text it read.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct WebQuote {
    /// Identifier unique in the snapshot.
    pub id: SharedString,
    /// ID of the source the words are from.
    pub source_id: SharedString,
    /// The words, as the page has them.
    pub text: SharedString,
}

/// A page the Host read.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct WebSource {
    /// Identifier unique in the snapshot.
    pub id: SharedString,
    /// The page's final address, as the Host recorded it.
    pub url: SharedString,
    /// The site's name.
    pub site: SharedString,
    /// The page's title.
    pub title: SharedString,
    /// When the page says it was published, or null.
    pub published_at: Option<SharedString>,
    /// When the Host read the page. It never stands in for a data or publish date.
    pub captured_at: SharedString,
    /// SHA-256 of the text the Host read, in lowercase hexadecimal.
    pub text_hash: SharedString,
}

/// Figures a model read on public web pages, each with the words that state it: never verified data.
///
/// It wraps exactly one fin-ui snapshot. The keys of `figures` and `citations` are RFC 6901 pointers from this object
/// (`/statementChart/periods/0/metrics/revenue`). The Host checks each quote against the page and computes each
/// figure from its digits and scale before it accepts the snapshot.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct WebSourcedSnapshot {
    /// The view, when it is a KPI strip.
    #[prop(skip_none)]
    pub kpi_strip: Option<KpiSnapshot>,
    /// The view, when it is a metric table.
    #[prop(skip_none)]
    pub metric_table: Option<MetricTableSnapshot>,
    /// The view, when it is a statement chart.
    #[prop(skip_none)]
    pub statement_chart: Option<StatementChartSnapshot>,
    /// The view, when it is a peer comparison.
    #[prop(skip_none)]
    pub peer_comparison: Option<PeerComparisonSnapshot>,
    /// How the page prints each figure of the view: one entry for every figure that is not null.
    pub figures: Record<WebFigure>,
    /// IDs of the quotes that state each data date, currency and period of the view.
    pub citations: Record<Vec<SharedString>>,
    /// The quotes the figures and citations name.
    pub quotes: Vec<WebQuote>,
    /// The pages the quotes are from.
    pub sources: Vec<WebSource>,
}
