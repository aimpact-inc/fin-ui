//! The static projection of the finance catalog: each component's view as one self-contained SVG, for print
//! documents, shared pages and any surface that does not run NSH. NSH cannot capture what a canvas paints, so an app
//! puts these in its HTML instead.
//!
//! Sixteen of the seventeen catalog components draw here: the eight charts, the seven cards (`kpi_strip`,
//! `metric_compare`, `shareholding`, `change_list`, `event_timeline`, `valuation_sensitivity`, `security_summary`)
//! and the one-line `figure_chip`. `metric_table` is a table on screen too, so its projection is its Data table
//! ([`crate::cards::data::finance_tables`]), which every component also has: an app prints the SVG for what the reader
//! sees and the table for the figures underneath.
//!
//! A card's projection is the whole card, not the screen's preview of it: `event_timeline` writes every event, not
//! the first three behind "+N more", and a figure the tool left blank writes the reason under it, since paper has no
//! cue to press. A link writes its label and address; nothing in the SVG can be pressed.
//!
//! Each view is drawn from the same snapshot the on-screen view takes. Every value and label goes through fin-ui's
//! own formatter and labels ([`crate::cards::data`], [`crate::cards::labels`]), the value axes through
//! [`crate::core::layout::LinearScale`], and `price_trend` through [`crate::core::kline::layout()`], so print writes the
//! same figures as the screen. The axes pick their round steps with the core scale; the screen's plot picks its own,
//! so a print axis may stop at different round values than the screen's while writing them the same way.
//!
//! A snapshot that names its source ends with the source line the screen draws beside its as-of line; the as-of line
//! itself stays with the app's frame, in print as on screen.
//!
//! Output is one self-contained `<svg>`: literal colors from [`ChartPalette`], no classes, no `id`s, every text
//! escaped. A snapshot that cannot be drawn is an error, never a placeholder.

mod cards;
mod charts;
mod kline;
mod svg;
mod workbench;

use std::fmt;

pub use svg::escape;
pub use workbench::{DEFAULT_KLINE_HEIGHT, KLinePicture, MIN_KLINE_HEIGHT, render_kline_svg};

use crate::base::{ChartPaletteName, Locale, PriceConvention, direction_class};
use crate::cards::data::{FinanceItem, WebModel, WebView, web_model};
use crate::cards::labels::{labels, web};
use crate::cards::spec::{FinanceProps, WebSourcedSnapshot};
use crate::core::format::Direction;
use crate::core::layout::LayoutError;

/// Literal colors for a print chart: SVG cannot read the app's theme tokens.
///
/// The defaults are the gallery theme's light tokens, its series and heat colors those of the default [`ChartPaletteName`]. Any CSS color string works, `var(--chart-1)` included when the
/// SVG is inlined in a page that defines it; values are escaped, never parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChartPalette {
    /// Fill behind the chart, or none for a transparent one.
    pub background: Option<String>,
    /// Primary text: line labels, the subject's name.
    pub foreground: String,
    /// Secondary text, ticks and the zero line.
    pub muted_foreground: String,
    /// Grid lines and the rules between a list's rows.
    pub border: String,
    /// The `muted` token: a card's tiles, a bar's empty track and the boxed base case.
    pub muted: String,
    /// `chart-1` to `chart-5`: series colors in order (the sixth series takes the foreground).
    pub chart: [String; 5],
    /// The `price-up` token: a rise under the green-up convention.
    pub price_up: String,
    /// The `price-down` token: a fall under the green-up convention.
    pub price_down: String,
    /// The `heat-low` token: a heatmap's fill below its center.
    pub heat_low: String,
    /// The `heat-high` token: a heatmap's fill above its center.
    pub heat_high: String,
}

impl Default for ChartPalette {
    fn default() -> Self {
        Self {
            background: None,
            foreground: "#21201c".into(),
            muted_foreground: "#5f5d57".into(),
            border: "#e3e0d7".into(),
            muted: "#efede6".into(),
            chart: {
                let light = ChartPaletteName::default().colors().light;
                [0, 1, 2, 3, 4].map(|i| light[i].to_owned())
            },
            price_up: "#008932".into(),
            price_down: "#d70015".into(),
            heat_low: ChartPaletteName::default().colors().light[5].to_owned(),
            heat_high: ChartPaletteName::default().colors().light[6].to_owned(),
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
    surface: String,
    series: [String; 6],
    price_up: String,
    price_down: String,
    heat_low: String,
    heat_high: String,
    font_family: String,
    convention: PriceConvention,
    /// The localized source line every view ends with, when the snapshot names its source: the line the screen draws
    /// beside its as-of line.
    source: Option<String>,
    /// What a web-sourced view writes around its drawing.
    web: Option<WebFrame>,
}

/// The mark of a web-sourced view and the pages behind it, inside the drawing so that a copy of the image keeps them.
struct WebFrame {
    mark: &'static str,
    facts: String,
    /// The page's names of the rows that the view names differently, what it prints for each figure with the number of
    /// the page, then each numbered page.
    notes: Vec<String>,
}

impl WebFrame {
    fn new(model: &WebModel, locale: Locale) -> Self {
        let web = web(locale);
        let figures: Vec<String> = model
            .figures
            .iter()
            .map(|f| format!("{} {} [{}]", f.name, f.wording(), f.source() + 1))
            .collect();
        let mut notes: Vec<String> = model.row_names(locale).into_iter().collect();
        notes.push((labels(locale).labelled)(web.quotes, &figures.join("; ")));
        for (i, s) in model.sources.iter().enumerate() {
            let mut page = vec![s.site.clone()];
            page.extend((!s.title.is_empty()).then(|| s.title.clone()));
            page.extend(s.published.as_deref().map(web.published_on));
            page.push((web.captured_on)(&s.captured));
            notes.push(format!("[{}] {}", i + 1, page.join(" · ")));
            notes.push(s.url.clone());
        }
        Self {
            mark: model.mark,
            facts: model.facts.join(" · "),
            notes,
        }
    }
}

impl Ink {
    fn new(options: &ChartSvgOptions, source: Option<&str>) -> Self {
        let p = &options.palette;
        let e = |s: &str| escape(s);
        Self {
            background: p.background.as_deref().map(e),
            foreground: e(&p.foreground),
            muted: e(&p.muted_foreground),
            border: e(&p.border),
            surface: e(&p.muted),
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
            heat_low: e(&p.heat_low),
            heat_high: e(&p.heat_high),
            font_family: e(&options.font_family),
            convention: PriceConvention::resolve(options.convention, options.locale),
            source: source.map(|name| options.locale.source(name)),
            web: None,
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

/// `item`'s view as a self-contained SVG document.
///
/// # Errors
///
/// The item is `metric_table` (its projection is its Data table), the width is out of range, or the snapshot breaks a
/// rule the view needs (an empty series, a non-finite figure, a missing record key, an amount metric without a unit).
pub fn render_chart_svg(
    item: FinanceItem<'_>,
    options: &ChartSvgOptions,
) -> Result<String, ChartSvgError> {
    draw(item, options, Ink::new(options, item.source()))
}

/// A web-sourced view as a self-contained SVG document: the mark, the sites and the dates above the drawing, and the
/// numbered pages under it.
///
/// # Errors
///
/// As [`render_chart_svg`], and for a snapshot [`web_model`] refuses. A web-sourced `metric_table` prints its
/// [`crate::cards::data::web_sourced_tables`].
pub fn render_web_sourced_svg(
    snapshot: &WebSourcedSnapshot,
    options: &ChartSvgOptions,
) -> Result<String, ChartSvgError> {
    let locale = options.locale;
    let model = web_model(snapshot, locale).map_err(ChartSvgError::new)?;
    if matches!(model.view, WebView::MetricTable(_)) {
        return Err(ChartSvgError::new(
            "a web-sourced metric_table is a table: print its web_sourced_tables",
        ));
    }
    let mut ink = Ink::new(options, None);
    ink.web = Some(WebFrame::new(&model, locale));
    let name = options.label.as_deref();
    let options = ChartSvgOptions {
        label: Some(format!(
            "{} · {}",
            model.mark,
            name.unwrap_or(model.view.name(locale))
        )),
        ..options.clone()
    };
    draw(model.view.item(&FinanceProps::default()), &options, ink)
}

fn draw(
    item: FinanceItem<'_>,
    options: &ChartSvgOptions,
    ink: Ink,
) -> Result<String, ChartSvgError> {
    if !options.width.is_finite() || !(MIN_WIDTH..=MAX_WIDTH).contains(&options.width) {
        return Err(ChartSvgError::new(format!(
            "width must be {MIN_WIDTH} to {MAX_WIDTH}, got {}",
            options.width
        )));
    }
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
        FinanceItem::KpiStrip(_, s) => {
            cards::kpi_strip(s, locale, &ink, width, &label(words.kpi_strip))
        }
        FinanceItem::MetricCompare(p, s) => {
            cards::metric_compare(p, s, locale, &ink, width, &label(words.metric_compare))
        }
        FinanceItem::Shareholding(_, s) => {
            cards::shareholding(s, locale, &ink, width, &label(words.shareholding))
        }
        FinanceItem::ChangeList(_, s) => {
            cards::change_list(s, locale, &ink, width, &label(words.change_list))
        }
        FinanceItem::EventTimeline(_, s) => {
            cards::event_timeline(s, locale, &ink, width, &label(words.event_timeline))
        }
        FinanceItem::ValuationSensitivity(_, s) => cards::valuation_sensitivity(
            s,
            locale,
            &ink,
            width,
            &label(words.valuation_sensitivity),
        ),
        FinanceItem::FigureChip(_, s) => {
            cards::figure_chip(s, locale, &ink, width, &label(words.figure_chip))
        }
        FinanceItem::SectorMap(_, s) => {
            charts::sector_map(s, locale, &ink, width, &label(words.sector_map))
        }
        FinanceItem::StatementSankey(_, s) => {
            charts::statement_sankey(s, locale, &ink, width, &label(words.statement_sankey))
        }
        FinanceItem::SecuritySummary(_, s) => {
            cards::security_summary(s, locale, &ink, width, &label(words.security_summary))
        }
        FinanceItem::MetricTable(..) => Err(ChartSvgError::new(
            "metric_table is a table: print its finance_tables",
        )),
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
