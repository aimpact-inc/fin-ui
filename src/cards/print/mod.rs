//! Static SVG for the finance charts, for print documents: NSH cannot capture what a canvas paints, so an app puts
//! these in its print HTML instead.
//!
//! Each chart is drawn from the same snapshot the on-screen chart takes. Every value and label goes through fin-ui's
//! own formatter and labels ([`crate::cards::data`], [`crate::cards::labels`]), the value axes through
//! [`crate::core::layout::LinearScale`], and `price_trend` through [`crate::core::kline::layout()`], so print writes the
//! same figures as the screen. The axes pick their round steps with the core scale; the screen's plot picks its own,
//! so a print axis may stop at different round values than the screen's while writing them the same way.
//!
//! Output is one self-contained `<svg>`: literal colors from [`ChartPalette`], no classes, no `id`s, every text
//! escaped. A snapshot that cannot be drawn is an error, never a placeholder.

mod charts;
mod kline;
mod svg;

use std::fmt;

pub use svg::escape;

use crate::base::{Locale, PriceConvention, direction_class};
use crate::cards::data::FinanceItem;
use crate::cards::labels::labels;
use crate::core::format::Direction;
use crate::core::layout::LayoutError;

/// Literal colors for a print chart: SVG cannot read the app's theme tokens.
///
/// The defaults are the gallery theme's light tokens. Any CSS color string works, `var(--chart-1)` included when the
/// SVG is inlined in a page that defines it; values are escaped, never parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChartPalette {
    /// Fill behind the chart, or none for a transparent one.
    pub background: Option<String>,
    /// Primary text: line labels, the subject's name.
    pub foreground: String,
    /// Secondary text, ticks and the zero line.
    pub muted_foreground: String,
    /// Grid lines.
    pub border: String,
    /// `chart-1` to `chart-5`: series colors in order (the sixth series takes the foreground).
    pub chart: [String; 5],
    /// The `price-up` token: a rise under the green-up convention.
    pub price_up: String,
    /// The `price-down` token: a fall under the green-up convention.
    pub price_down: String,
}

impl Default for ChartPalette {
    fn default() -> Self {
        Self {
            background: None,
            foreground: "#21201c".into(),
            muted_foreground: "#5f5d57".into(),
            border: "#e3e0d7".into(),
            chart: [
                "#b5532f".into(),
                "#208368".into(),
                "#3e63dd".into(),
                "#ab6400".into(),
                "#8e4ec6".into(),
            ],
            price_up: "#008932".into(),
            price_down: "#d70015".into(),
        }
    }
}

/// The default font stack: the app's sans with CJK fallbacks.
pub const DEFAULT_FONT_FAMILY: &str =
    "Geist, system-ui, -apple-system, 'Segoe UI', 'PingFang SC', 'Noto Sans CJK SC', sans-serif";

/// The default width, in CSS pixels: a print page's content width.
pub const DEFAULT_WIDTH: f64 = 712.0;

/// The narrowest chart that still has room for its axis.
pub const MIN_WIDTH: f64 = 240.0;

/// The widest chart drawn.
pub const MAX_WIDTH: f64 = 4096.0;

/// How a print chart is drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartSvgOptions {
    /// The language the figures and chrome are written in.
    pub locale: Locale,
    /// Width in CSS pixels, [`MIN_WIDTH`] to [`MAX_WIDTH`]. Height follows from the chart and its data.
    pub width: f64,
    /// Which color a rise takes; the locale's by default.
    pub convention: Option<PriceConvention>,
    /// Colors.
    pub palette: ChartPalette,
    /// The CSS font family of all text.
    pub font_family: String,
    /// What screen readers say of the chart; the component's localized name by default.
    pub label: Option<String>,
}

impl ChartSvgOptions {
    /// Defaults for `locale`.
    #[must_use]
    pub fn new(locale: Locale) -> Self {
        Self {
            locale,
            width: DEFAULT_WIDTH,
            convention: None,
            palette: ChartPalette::default(),
            font_family: DEFAULT_FONT_FAMILY.into(),
            label: None,
        }
    }
}

/// Why a chart could not be drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChartSvgError(String);

impl ChartSvgError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for ChartSvgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ChartSvgError {}

impl From<LayoutError> for ChartSvgError {
    fn from(error: LayoutError) -> Self {
        Self(format!("layout: {error}"))
    }
}

/// The palette escaped once for attributes, and the colors the charts pick from it.
pub(crate) struct Ink {
    background: Option<String>,
    foreground: String,
    muted: String,
    border: String,
    series: [String; 6],
    price_up: String,
    price_down: String,
    font_family: String,
    convention: PriceConvention,
}

impl Ink {
    fn new(options: &ChartSvgOptions) -> Self {
        let p = &options.palette;
        let e = |s: &str| escape(s);
        Self {
            background: p.background.as_deref().map(e),
            foreground: e(&p.foreground),
            muted: e(&p.muted_foreground),
            border: e(&p.border),
            series: [
                e(&p.chart[0]),
                e(&p.chart[1]),
                e(&p.chart[2]),
                e(&p.chart[3]),
                e(&p.chart[4]),
                e(&p.foreground),
            ],
            price_up: e(&p.price_up),
            price_down: e(&p.price_down),
            font_family: e(&options.font_family),
            convention: PriceConvention::resolve(options.convention, options.locale),
        }
    }

    /// Series `index`'s color, as the screen's `series(index)`.
    fn series(&self, index: usize) -> &str {
        &self.series[index % self.series.len()]
    }

    /// The color of a move in `direction` under the convention, by the token the screen's `direction_class` names.
    fn direction(&self, direction: Option<Direction>) -> &str {
        match direction_class(direction, self.convention) {
            "text-price-up" => &self.price_up,
            "text-price-down" => &self.price_down,
            "text-foreground" => &self.foreground,
            _ => &self.muted,
        }
    }
}

/// `item`'s chart as a self-contained SVG document.
///
/// # Errors
///
/// The item is not one of the six charts, the width is out of range, or the snapshot breaks a rule the chart needs
/// (an empty series, a non-finite figure, a missing record key, an amount metric without a unit).
pub fn render_chart_svg(
    item: FinanceItem<'_>,
    options: &ChartSvgOptions,
) -> Result<String, ChartSvgError> {
    if !options.width.is_finite() || !(MIN_WIDTH..=MAX_WIDTH).contains(&options.width) {
        return Err(ChartSvgError::new(format!(
            "width must be {MIN_WIDTH} to {MAX_WIDTH}, got {}",
            options.width
        )));
    }
    let ink = Ink::new(options);
    let words = &labels(options.locale).components;
    let label = |default: &str| options.label.clone().unwrap_or_else(|| default.to_owned());
    let locale = options.locale;
    let width = options.width;
    match item {
        FinanceItem::PriceChart(_, s) => {
            charts::price_chart(s, locale, &ink, width, &label(words.price_chart))
        }
        FinanceItem::PriceTrend(p, s) => {
            kline::price_trend(p, s, locale, &ink, width, &label(words.price_trend))
        }
        FinanceItem::RelativeTrend(_, s) => {
            charts::relative_trend(s, locale, &ink, width, &label(words.relative_trend))
        }
        FinanceItem::FinancialTrend(_, s) => {
            charts::financial_trend(s, locale, &ink, width, &label(words.financial_trend))
        }
        FinanceItem::StatementChart(_, s) => {
            charts::statement_chart(s, locale, &ink, width, &label(words.statement_chart))
        }
        FinanceItem::PeerComparison(_, s) => {
            charts::peer_comparison(s, locale, &ink, width, &label(words.peer_comparison))
        }
        other => Err(ChartSvgError::new(format!(
            "{} has no chart to print",
            component_name(&other)
        ))),
    }
}

fn component_name(item: &FinanceItem<'_>) -> &'static str {
    match item {
        FinanceItem::MetricCompare(..) => "metric_compare",
        FinanceItem::Shareholding(..) => "shareholding",
        FinanceItem::MetricTable(..) => "metric_table",
        FinanceItem::EventTimeline(..) => "event_timeline",
        FinanceItem::ChangeList(..) => "change_list",
        FinanceItem::KpiStrip(..) => "kpi_strip",
        FinanceItem::ValuationSensitivity(..) => "valuation_sensitivity",
        _ => "this component",
    }
}

/// `value`, which must be finite where present.
fn finite(value: Option<f64>, what: &str) -> Result<Option<f64>, ChartSvgError> {
    match value {
        Some(v) if !v.is_finite() => Err(ChartSvgError::new(format!("{what} must be finite"))),
        v => Ok(v),
    }
}

/// `items`, which must not be empty.
fn non_empty<'a, T>(items: &'a [T], what: &str) -> Result<&'a [T], ChartSvgError> {
    if items.is_empty() {
        Err(ChartSvgError::new(format!("{what} must not be empty")))
    } else {
        Ok(items)
    }
}
