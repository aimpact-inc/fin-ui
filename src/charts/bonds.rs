//! Fixed-income bond charts on NSH's own plot (`nsh_base::plot`): intraday and dual-axis
//! historical price/yield, debt maturity wall, stacked bars with an overlay line, multi-curve
//! comparison, and yield-by-tenor scatter. Each is the body of its widget: the app's frame holds
//! the title and the date.

use nsh_base::plot::{
    AreaY0, AxisPlacement, BarBase, Curve, DotRadius, PlotText, PlotTextAlign, Scale, TickFormat,
    area, bar, dot, grid, line, plot, plot_axis, plot_label,
};
use nsh_core::{
    element::{RowAccessor, Rows, Style as ElementStyle},
    prelude::*,
};

use super::finance::{
    LegendEntry, SERIES, TICK, band, caption, cls, dash, key, legend, owned, right_axis, runs,
    series,
};
use super::options::{ticks, xy_line};
use crate::base::{Locale, PriceConvention, direction_class, segmented};
use crate::cards::bonds::labels::bond_labels;
use crate::cards::bonds::spec::{
    BondCurveCompareSnapshot, BondCurvePoint, BondPriceYieldSnapshot, MaturityBucket,
    MaturityWallSnapshot, StackedBarLineSnapshot, YieldTenorPoint, YieldTenorScatterSnapshot,
};
use crate::cards::bonds::{bond_fixed_text, bond_price_text, bond_yield_text, bps_text};
use crate::cards::data::currency_text;
use crate::core::format::{Direction, NO_VALUE, format_fixed, format_number};
use crate::core::layout::bonds::{
    AxisRange, DualAxisBounds, downsample_indices, dual_axis_bounds, padded_range,
    project_right_to_left, stacked_bar_line_layout,
};

/// Maximum plotted observations in a bond price/yield time series.
const MAX_PLOT_POINTS: usize = 240;

/// Active series index for intraday price view in [`BondPriceYieldChart`].
const INTRADAY_PRICE: usize = 0;

/// The props of [`BondPriceYieldChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BondPriceYieldChartProps {
    /// The price and yield observations, as the bond tool returned them.
    pub snapshot: Prop<BondPriceYieldSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
    /// What screen readers say of the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The props of [`MaturityWall`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MaturityWallProps {
    /// Upcoming debt maturity buckets, as the bond tool returned them.
    pub snapshot: Prop<MaturityWallSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// What screen readers say of the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The props of [`StackedBarLineChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StackedBarLineChartProps {
    /// Stacked bar series and overlay line across periods, as the bond tool returned them.
    pub snapshot: Prop<StackedBarLineSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// What screen readers say of the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The props of [`BondCurveCompare`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BondCurveCompareProps {
    /// Named curves to compare across a shared x-axis, as the bond tool returned them.
    pub snapshot: Prop<BondCurveCompareSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// What screen readers say of the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The props of [`YieldTenorScatter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct YieldTenorScatterProps {
    /// Bonds positioned by remaining tenor and yield, as the bond tool returned them.
    pub snapshot: Prop<YieldTenorScatterSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// What screen readers say of the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

// -----------------------------------------------------------------------------
// Shared pure & NSH plot helpers
// -----------------------------------------------------------------------------

fn empty_state(locale: Locale) -> View {
    view()
        .app_class(cls("py-4"))
        .child(caption(bond_labels(locale).empty))
}

fn left_axis(format: impl Fn(f64) -> String + 'static) -> impl IntoElement {
    plot_axis()
        .placement(AxisPlacement::Left)
        .ticks(Some(4))
        .format(Some(TickFormat::from_fn(move |v, _| format(v).into())))
        .label_class(owned(format!("pr-2 {TICK}")))
}

/// Maps a left-axis coordinate back to its corresponding right-axis value under `bounds`.
///
/// Inverse of [`project_right_to_left`]: maps `bounds.left.min` to `bounds.right.min` and
/// `bounds.left.max` to `bounds.right.max`.
fn unproject_left_to_right(left_value: f64, bounds: DualAxisBounds) -> f64 {
    if !left_value.is_finite()
        || !bounds.left.min.is_finite()
        || !bounds.left.max.is_finite()
        || !bounds.right.min.is_finite()
        || !bounds.right.max.is_finite()
    {
        return f64::NAN;
    }
    let l_span = bounds.left.span();
    if !l_span.is_finite() || l_span == 0.0 {
        return bounds.right.min * 0.5 + bounds.right.max * 0.5;
    }
    let t = (left_value - bounds.left.min) / l_span;
    let out = bounds.right.min + t * bounds.right.span();
    if out == 0.0 { 0.0 } else { out }
}

/// Safe wrapper around [`ticks`] that avoids non-finite or zero-span domains.
fn safe_ticks(lo: f64, hi: f64, count: f64) -> Vec<f64> {
    if !lo.is_finite() || !hi.is_finite() || !count.is_finite() || count <= 0.0 {
        return Vec::new();
    }
    let span = hi - lo;
    if !span.is_finite() || span <= 1e-12 {
        return vec![lo];
    }
    ticks(lo, hi, count)
}

/// Evenly spaced x-axis row indices (always preserving endpoints) for discrete labels.
fn x_tick_indices(len: usize, max_ticks: usize) -> Vec<f64> {
    if len == 0 || max_ticks == 0 {
        return Vec::new();
    }
    if len <= max_ticks {
        (0..len).map(|i| i as f64).collect()
    } else {
        downsample_indices(len, max_ticks)
            .into_iter()
            .map(|i| i as f64)
            .collect()
    }
}

fn index_axis(labels: Vec<SharedString>, max_ticks: usize) -> impl IntoElement {
    let tick_values = x_tick_indices(labels.len(), max_ticks);
    plot_axis()
        .tick_values(Some(tick_values))
        .format(Some(TickFormat::from_fn(move |v, _| {
            let idx = v.round();
            if idx.is_finite() && idx >= 0.0 {
                labels.get(idx as usize).cloned().unwrap_or_default()
            } else {
                SharedString::default()
            }
        })))
        .label_class(owned(format!("pt-2 {TICK}")))
}

/// Rounds small axis values cleanly to two decimals (removing `-0.0` and float jitter).
fn round_clean(value: f64) -> f64 {
    if !value.is_finite() {
        return value;
    }
    let rounded = (value * 100.0).round() / 100.0;
    if rounded == 0.0 { 0.0 } else { rounded }
}

fn format_axis_number(value: f64, locale: Locale) -> String {
    if !value.is_finite() {
        return NO_VALUE.to_owned();
    }
    format_number(round_clean(value), locale.format())
}

fn format_compact_value(value: f64, locale: Locale) -> String {
    if !value.is_finite() {
        return NO_VALUE.to_owned();
    }
    let v = if value.abs() < 1e4 {
        round_clean(value)
    } else {
        value
    };
    currency_text(Some(v), locale)
}

fn format_unit_tick(value: f64, unit: Option<&str>, compact: bool, locale: Locale) -> String {
    if !value.is_finite() {
        return NO_VALUE.to_owned();
    }
    match unit.map(str::trim) {
        Some("%") => bond_yield_text(Some(value), locale),
        Some("bp" | "bps" | "BP" | "BPS") => bps_text(Some(value), locale),
        _ if compact => format_compact_value(value, locale),
        _ => bond_fixed_text(Some(value), 2, locale),
    }
}

fn sanitize_non_negative(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

fn unit_caption(currency: &str, unit_label: &str) -> Option<String> {
    let cur = currency.trim();
    let unit = unit_label.trim();
    match (cur.is_empty(), unit.is_empty()) {
        (true, true) => None,
        (false, true) => Some(cur.to_owned()),
        (true, false) => Some(unit.to_owned()),
        (false, false) => Some(format!("{cur} · {unit}")),
    }
}

fn format_volume_with_unit(value: f64, unit_label: &str, locale: Locale) -> String {
    let num = format_compact_value(value, locale);
    let unit = unit_label.trim();
    if num.is_empty() || unit.is_empty() {
        num
    } else {
        format!("{num} {unit}")
    }
}

/// Latest finite price (or yield) across every observation. The plotted series is downsampled,
/// so reading it could drop a recent quote that sits between two sampled indices.
fn latest_quote(snapshot: &BondPriceYieldSnapshot, price: bool) -> Option<f64> {
    snapshot
        .points
        .iter()
        .rev()
        .find_map(|p| if price { p.price } else { p.yield_percent }.filter(|v| v.is_finite()))
}

/// Intraday plot domain: the sampled series plus the latest quote, which the sample can miss,
/// and the average and previous-close reference lines.
fn intraday_range(
    sampled: &[Option<f64>],
    latest: f64,
    references: [Option<f64>; 2],
) -> Option<AxisRange> {
    let mut values = sampled.to_vec();
    values.push(Some(latest));
    values.extend(references);
    padded_range(&values, 0.08)
}

fn signed_text_direction(text: &str) -> Direction {
    if text.starts_with('+') {
        Direction::Up
    } else if text.starts_with('−') {
        Direction::Down
    } else {
        Direction::Flat
    }
}

/// Remaps original point indices in `day_markers` into the downsampled coordinate space `0..sampled.len()`.
fn remap_day_markers(orig_len: usize, sampled: &[usize], markers: &[u32]) -> Vec<f64> {
    if orig_len == 0 || sampled.len() <= 1 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for &raw in markers {
        let idx = raw as usize;
        if idx == 0 || idx >= orig_len {
            continue;
        }
        let pos = sampled.partition_point(|&i| i < idx);
        let mapped = if pos >= sampled.len() {
            sampled.len() - 1
        } else if pos > 0 && idx - sampled[pos - 1] < sampled[pos] - idx {
            pos - 1
        } else {
            pos
        };
        if mapped > 0 && mapped < sampled.len() {
            let x = mapped as f64;
            if out.last().copied() != Some(x) {
                out.push(x);
            }
        }
    }
    out
}

/// Splits an arbitrary `(x, Option<y>)` sequence into contiguous finite `(x, y)` runs.
fn xy_runs(points: &[(f64, Option<f64>)]) -> Vec<Vec<(f64, f64)>> {
    let mut found = Vec::new();
    let mut run = Vec::new();
    for &(x, y) in points {
        match y {
            Some(yv) if x.is_finite() && yv.is_finite() => run.push((x, yv)),
            _ if !run.is_empty() => found.push(std::mem::take(&mut run)),
            _ => {}
        }
    }
    if !run.is_empty() {
        found.push(run);
    }
    found
}

/// Renders contiguous runs of an index-based `Option<f64>` series as optional filled area + line.
fn indexed_area_and_line(
    values: &[Option<f64>],
    y_floor: f64,
    swatch: &'static str,
    fill_area: bool,
) -> Vec<AnyElement> {
    let mut elements = Vec::new();
    for run in runs(values) {
        let len = run.len();
        let rows = Rows::from_columns(
            len,
            [
                (
                    SharedString::from("x"),
                    run.iter().map(|&(i, _)| i as f64).collect(),
                ),
                (
                    SharedString::from("y"),
                    run.iter().map(|&(_, v)| v).collect(),
                ),
            ],
        );
        if fill_area && len >= 2 {
            elements.push(
                area()
                    .data(Some(rows.clone()))
                    .x(key("x"))
                    .y0(Some(AreaY0::Value(y_floor)))
                    .y1(key("y"))
                    .curve(Curve::Linear)
                    .hover_dot_class(cls("hidden"))
                    .app_class(owned(format!("fill-{swatch}/15")))
                    .into_element(),
            );
        }
        elements.push(
            line()
                .data(Some(rows))
                .x(key("x"))
                .y(key("y"))
                .curve(Curve::Linear)
                .dot(len == 1)
                .dot_class(owned(format!("size-1.5 rounded-full bg-{swatch}")))
                .app_class(owned(format!("stroke-{swatch} stroke-2")))
                .into_element(),
        );
    }
    elements
}

/// Renders a gapped line over a `Band` x-scale of length `n` so each run aligns with its exact band centers.
fn band_gapped_line(values: &[Option<f64>], n: usize, swatch: &'static str) -> Vec<AnyElement> {
    runs(values)
        .into_iter()
        .map(|run| {
            let mut col = vec![f64::NAN; n];
            for (i, v) in run {
                if i < n {
                    col[i] = v;
                }
            }
            let run_rows = Rows::from_columns(n, [(SharedString::from("v"), col)]);
            line()
                .data(Some(run_rows))
                .y(key("v"))
                .curve(Curve::Linear)
                .dot(true)
                .dot_class(owned(format!(
                    "size-2 rounded-full border-2 border-{swatch} bg-card"
                )))
                .app_class(owned(format!("stroke-{swatch} stroke-2")))
                .into_element()
        })
        .collect()
}

/// Total volume and bond count across all buckets in a [`MaturityWallSnapshot`].
fn maturity_wall_totals(buckets: &[MaturityBucket]) -> (f64, u32) {
    buckets.iter().fold((0.0_f64, 0_u32), |(vol, count), b| {
        (
            vol + sanitize_non_negative(b.volume),
            count.saturating_add(b.bond_count),
        )
    })
}

/// Whether a [`StackedBarLineSnapshot`] needs a separate projected right axis for its overlay line.
fn stacked_bar_line_uses_dual_axis(bar_unit: &str, line_unit: Option<&str>) -> bool {
    match line_unit.map(str::trim) {
        Some(unit) if !unit.is_empty() => !unit.eq_ignore_ascii_case(bar_unit.trim()),
        _ => false,
    }
}

/// Collects sorted, deduplicated `(x, label)` ticks from curves that provide custom `x_label` values.
fn curve_x_labels(curves: &[&[BondCurvePoint]]) -> Vec<(f64, SharedString)> {
    let mut labeled: Vec<(f64, SharedString)> = curves
        .iter()
        .flat_map(|pts| pts.iter())
        .filter_map(|p| {
            if !p.x.is_finite() {
                return None;
            }
            let label = p.x_label.as_ref()?;
            if label.trim().is_empty() {
                return None;
            }
            Some((p.x, label.clone()))
        })
        .collect();
    labeled.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut deduped: Vec<(f64, SharedString)> = Vec::with_capacity(labeled.len());
    for (x, label) in labeled {
        if deduped
            .last()
            .is_none_or(|(prev_x, _)| (x - *prev_x).abs() > 1e-9)
        {
            deduped.push((x, label));
        }
    }
    deduped
}

/// Distinct non-empty category names across finite scatter points, preserving first-seen order.
fn distinct_categories(points: &[YieldTenorPoint]) -> Vec<SharedString> {
    let mut categories: Vec<SharedString> = Vec::new();
    for p in points {
        if !p.tenor_years.is_finite() || !p.yield_percent.is_finite() {
            continue;
        }
        if p.category.trim().is_empty() {
            continue;
        }
        if !categories.iter().any(|c| c == &p.category) {
            categories.push(p.category.clone());
        }
    }
    categories
}

/// Summary ranges over the visible points of a [`YieldTenorScatter`].
#[derive(Debug, Clone, Copy, PartialEq)]
struct ScatterStats {
    count: usize,
    min_yield: f64,
    max_yield: f64,
    min_tenor: f64,
    max_tenor: f64,
}

fn scatter_summary(points: &[&YieldTenorPoint]) -> Option<ScatterStats> {
    let mut count = 0usize;
    let mut min_yield = f64::INFINITY;
    let mut max_yield = f64::NEG_INFINITY;
    let mut min_tenor = f64::INFINITY;
    let mut max_tenor = f64::NEG_INFINITY;
    for p in points {
        if p.tenor_years.is_finite() && p.yield_percent.is_finite() {
            count += 1;
            min_yield = min_yield.min(p.yield_percent);
            max_yield = max_yield.max(p.yield_percent);
            min_tenor = min_tenor.min(p.tenor_years);
            max_tenor = max_tenor.max(p.tenor_years);
        }
    }
    (count > 0).then_some(ScatterStats {
        count,
        min_yield,
        max_yield,
        min_tenor,
        max_tenor,
    })
}

fn axis_caption(x_label: &str, y_label: &str, y_unit: Option<&str>) -> Option<String> {
    let x = x_label.trim();
    let y = y_label.trim();
    let y_full = match (
        y.is_empty(),
        y_unit.map(str::trim).filter(|u| !u.is_empty()),
    ) {
        (true, None) => String::new(),
        (true, Some(u)) => u.to_owned(),
        (false, None) => y.to_owned(),
        (false, Some(u)) => format!("{y} ({u})"),
    };
    match (x.is_empty(), y_full.is_empty()) {
        (true, true) => None,
        (false, true) => Some(format!("{x} →")),
        (true, false) => Some(format!("{y_full} ↑")),
        (false, false) => Some(format!("{x} → · {y_full} ↑")),
    }
}

fn padded_top(max_val: f64, ratio: f64) -> f64 {
    if !max_val.is_finite() || max_val <= 0.0 {
        return 1.0;
    }
    let scaled = max_val * (1.0 + ratio);
    if scaled.is_finite() && scaled > max_val {
        scaled
    } else {
        max_val
    }
}

fn format_range_pair(lo: String, hi: String) -> String {
    if lo == hi {
        lo
    } else {
        format!("{lo} – {hi}")
    }
}

struct SingleAxisSpec<'a> {
    n: usize,
    x_domain: [f64; 2],
    range: AxisRange,
    marks: Vec<AnyElement>,
    markers: &'a [f64],
    labels: Vec<SharedString>,
    is_price: bool,
    locale: Locale,
    accessibility_label: Option<SharedString>,
}

fn single_axis_bond_plot(spec: SingleAxisSpec<'_>) -> impl IntoElement {
    let rows = Rows::from_columns(
        spec.n,
        [(
            SharedString::from("i"),
            (0..spec.n).map(|i| i as f64).collect::<Vec<_>>(),
        )],
    );
    let day_lines: Vec<AnyElement> = spec
        .markers
        .iter()
        .map(|&mx| {
            xy_line(
                &[(mx, spec.range.min), (mx, spec.range.max)],
                "stroke-border stroke-1".to_owned(),
                true,
            )
        })
        .collect();
    let is_price = spec.is_price;
    let locale = spec.locale;
    plot()
        .data(rows)
        .x(key("i"))
        .x_scale(Some(Scale::Linear {
            domain: Some(spec.x_domain),
            reverse: false,
        }))
        .y_scale(Some(Scale::Linear {
            domain: Some([spec.range.min, spec.range.max]),
            reverse: false,
        }))
        .interactive(false)
        .accessibility_label(spec.accessibility_label)
        .app_class(cls("mr-14 mb-6 h-48"))
        .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
        .children(day_lines)
        .children(spec.marks)
        .child(right_axis(move |v| {
            if is_price {
                bond_price_text(Some(v), locale)
            } else {
                bond_yield_text(Some(v), locale)
            }
        }))
        .child(index_axis(spec.labels, 4))
}

// -----------------------------------------------------------------------------
// 1. BondPriceYieldChart
// -----------------------------------------------------------------------------

/// Intraday price/yield switcher with average and previous-close references, or historical
/// dual-axis plot with filled price (`chart-1`, left axis) and projected yield (`chart-2`, right
/// axis).
#[component]
pub fn BondPriceYieldChart(
    props: BondPriceYieldChartProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let mode = signal(INTRADAY_PRICE);
    let switch = dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);
        let intraday = props.snapshot.with(|s| s.intraday);
        intraday.then(|| {
            view().app_class(cls("flex-row")).child(segmented(
                [w.price_series, w.yield_series]
                    .into_iter()
                    .map(SharedString::from)
                    .enumerate(),
                mode,
            ))
        })
    });

    let body = dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = bond_labels(locale);
        let a11y = props.accessibility_label.get();
        props.snapshot.with(|s| {
            if s.points.is_empty() {
                return empty_state(locale).into_element();
            }

            let sampled = downsample_indices(s.points.len(), MAX_PLOT_POINTS);
            let n = sampled.len();
            let labels: Vec<SharedString> =
                sampled.iter().map(|&i| s.points[i].label.clone()).collect();
            let prices: Vec<Option<f64>> = sampled
                .iter()
                .map(|&i| s.points[i].price.filter(|v| v.is_finite()))
                .collect();
            let yields: Vec<Option<f64>> = sampled
                .iter()
                .map(|&i| s.points[i].yield_percent.filter(|v| v.is_finite()))
                .collect();
            let (x_lo, x_hi) = if n <= 1 {
                (-1.0, 1.0)
            } else {
                (0.0, (n - 1) as f64)
            };
            let markers = s
                .day_markers
                .as_deref()
                .map(|m| remap_day_markers(s.points.len(), &sampled, m))
                .unwrap_or_default();

            if s.intraday {
                let show_price = mode.get() == INTRADAY_PRICE;
                let active: &[Option<f64>] = if show_price { &prices } else { &yields };
                let Some(last) = latest_quote(s, show_price) else {
                    return empty_state(locale).into_element();
                };

                let avg_price = s.avg_price.filter(|v| show_price && v.is_finite());
                let prev_close = s.prev_close.filter(|v| show_price && v.is_finite());

                let Some(range) = intraday_range(active, last, [avg_price, prev_close]) else {
                    return empty_state(locale).into_element();
                };

                let swatch = if show_price { series(0) } else { series(1) };
                let mut marks = indexed_area_and_line(active, range.min, swatch, true);
                let mut entries = vec![LegendEntry {
                    label: if show_price {
                        w.price_series.to_owned()
                    } else {
                        w.yield_series.to_owned()
                    },
                    color: swatch,
                    dashed: false,
                    delta: None,
                }];

                if let Some(avg) = avg_price {
                    marks.push(xy_line(
                        &[(x_lo, avg), (x_hi, avg)],
                        format!("stroke-{} stroke-1", series(3)),
                        true,
                    ));
                    entries.push(LegendEntry {
                        label: format!("{} {}", w.avg_price, bond_price_text(Some(avg), locale)),
                        color: series(3),
                        dashed: true,
                        delta: None,
                    });
                }
                if let Some(prev) = prev_close {
                    marks.push(xy_line(
                        &[(x_lo, prev), (x_hi, prev)],
                        "stroke-muted-foreground stroke-1".to_owned(),
                        true,
                    ));
                    entries.push(LegendEntry {
                        label: format!("{} {}", w.prev_close, bond_price_text(Some(prev), locale)),
                        color: "muted-foreground",
                        dashed: true,
                        delta: None,
                    });
                }

                let latest_readout = if show_price {
                    let price_str = bond_price_text(Some(last), locale);
                    let delta_view = prev_close.and_then(|prev| {
                        let diff = last - prev;
                        if !diff.is_finite() {
                            return None;
                        }
                        let diff_str = format_fixed(Some(diff), 3, true, locale.format());
                        let dir = signed_text_direction(&diff_str);
                        let ink = direction_class(Some(dir), convention);
                        let pct = if prev != 0.0 {
                            Some((diff / prev) * 100.0).filter(|v| v.is_finite())
                        } else {
                            None
                        };
                        let summary = match pct {
                            Some(pct) => {
                                let pct_str = format_fixed(Some(pct), 2, true, locale.format());
                                format!("{diff_str} ({pct_str}%)")
                            }
                            None => diff_str,
                        };
                        Some(text(summary).app_class(owned(format!("text-xs tabular-nums {ink}"))))
                    });
                    view()
                        .app_class(cls("flex-row items-baseline gap-2"))
                        .child(
                            text(price_str).app_class(cls(
                                "text-sm font-semibold tabular-nums text-foreground",
                            )),
                        )
                        .children(delta_view)
                } else {
                    view().child(
                        text(bond_yield_text(Some(last), locale))
                            .app_class(cls("text-sm font-semibold tabular-nums text-foreground")),
                    )
                };

                let cur_caption = (show_price && !s.currency.trim().is_empty())
                    .then(|| caption(s.currency.clone()));

                return view()
                    .app_class(cls("gap-2"))
                    .child(
                        view()
                            .app_class(cls("flex-row flex-wrap items-center gap-x-3 gap-y-1"))
                            .children(cur_caption)
                            .child(latest_readout)
                            .child(legend(entries)),
                    )
                    .child(single_axis_bond_plot(SingleAxisSpec {
                        n,
                        x_domain: [x_lo, x_hi],
                        range,
                        marks,
                        markers: &markers,
                        labels,
                        is_price: show_price,
                        locale,
                        accessibility_label: a11y,
                    }))
                    .into_element();
            }

            // Historical mode: dual-axis (price on left, yield on right) with single-series fallback.
            if let Some(bounds) = dual_axis_bounds(&prices, &yields, 0.08) {
                let projected_yields: Vec<Option<f64>> = yields
                    .iter()
                    .map(|y| {
                        y.map(|v| project_right_to_left(v, bounds))
                            .filter(|v| v.is_finite())
                    })
                    .collect();

                let price_marks = indexed_area_and_line(&prices, bounds.left.min, series(0), true);
                let yield_marks =
                    indexed_area_and_line(&projected_yields, bounds.left.min, series(1), false);
                let day_lines: Vec<AnyElement> = markers
                    .iter()
                    .map(|&mx| {
                        xy_line(
                            &[(mx, bounds.left.min), (mx, bounds.left.max)],
                            "stroke-border stroke-1".to_owned(),
                            true,
                        )
                    })
                    .collect();

                let rows = Rows::from_columns(
                    n,
                    [(
                        SharedString::from("i"),
                        (0..n).map(|i| i as f64).collect::<Vec<_>>(),
                    )],
                );
                let entries = vec![
                    LegendEntry {
                        label: w.price_series.to_owned(),
                        color: series(0),
                        dashed: false,
                        delta: None,
                    },
                    LegendEntry {
                        label: w.yield_series.to_owned(),
                        color: series(1),
                        dashed: false,
                        delta: None,
                    },
                ];
                let cur_caption =
                    (!s.currency.trim().is_empty()).then(|| caption(s.currency.clone()));

                return view()
                    .app_class(cls("gap-2"))
                    .child(
                        view()
                            .app_class(cls("flex-row flex-wrap items-center gap-x-3 gap-y-1"))
                            .children(cur_caption)
                            .child(legend(entries)),
                    )
                    .child(
                        plot()
                            .data(rows)
                            .x(key("i"))
                            .x_scale(Some(Scale::Linear {
                                domain: Some([x_lo, x_hi]),
                                reverse: false,
                            }))
                            .y_scale(Some(Scale::Linear {
                                domain: Some([bounds.left.min, bounds.left.max]),
                                reverse: false,
                            }))
                            .interactive(false)
                            .accessibility_label(a11y)
                            .app_class(cls("ml-14 mr-14 mb-6 h-48"))
                            .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                            .children(day_lines)
                            .children(price_marks)
                            .children(yield_marks)
                            .child(left_axis(move |v| bond_price_text(Some(v), locale)))
                            .child(right_axis(move |v| {
                                bond_yield_text(Some(unproject_left_to_right(v, bounds)), locale)
                            }))
                            .child(index_axis(labels, 4)),
                    )
                    .into_element();
            }

            // Fallback when only price or only yield observations are finite.
            if let Some(range) = padded_range(&prices, 0.08) {
                let marks = indexed_area_and_line(&prices, range.min, series(0), true);
                let cur_caption =
                    (!s.currency.trim().is_empty()).then(|| caption(s.currency.clone()));
                return view()
                    .app_class(cls("gap-2"))
                    .child(
                        view()
                            .app_class(cls("flex-row flex-wrap items-center gap-x-3 gap-y-1"))
                            .children(cur_caption)
                            .child(legend(vec![LegendEntry {
                                label: w.price_series.to_owned(),
                                color: series(0),
                                dashed: false,
                                delta: None,
                            }])),
                    )
                    .child(single_axis_bond_plot(SingleAxisSpec {
                        n,
                        x_domain: [x_lo, x_hi],
                        range,
                        marks,
                        markers: &markers,
                        labels,
                        is_price: true,
                        locale,
                        accessibility_label: a11y,
                    }))
                    .into_element();
            }

            if let Some(range) = padded_range(&yields, 0.08) {
                let marks = indexed_area_and_line(&yields, range.min, series(1), true);
                return view()
                    .app_class(cls("gap-2"))
                    .child(legend(vec![LegendEntry {
                        label: w.yield_series.to_owned(),
                        color: series(1),
                        dashed: false,
                        delta: None,
                    }]))
                    .child(single_axis_bond_plot(SingleAxisSpec {
                        n,
                        x_domain: [x_lo, x_hi],
                        range,
                        marks,
                        markers: &markers,
                        labels,
                        is_price: false,
                        locale,
                        accessibility_label: a11y,
                    }))
                    .into_element();
            }

            empty_state(locale).into_element()
        })
    });

    view().app_class(cls("gap-2")).child(switch).child(body)
}

// -----------------------------------------------------------------------------
// 2. MaturityWall
// -----------------------------------------------------------------------------

/// Vertical bar chart of maturing debt volume per period with selectable bucket pills and a
/// summary readout of total and selected bucket volumes and bond counts.
#[component]
pub fn MaturityWall(props: MaturityWallProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let selected = signal(None::<usize>);
    dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);
        let a11y = props.accessibility_label.get();
        props.snapshot.with(|s| {
            if s.buckets.is_empty() {
                return empty_state(locale).into_element();
            }

            let n = s.buckets.len();
            let active = selected.get().filter(|&i| i < n);
            let volumes: Vec<f64> = s
                .buckets
                .iter()
                .map(|b| sanitize_non_negative(b.volume))
                .collect();
            let max_vol = volumes.iter().copied().fold(0.0_f64, f64::max);
            let y_hi = padded_top(max_vol, 0.12);

            let normal: Vec<f64> = volumes
                .iter()
                .enumerate()
                .map(|(i, &v)| if active == Some(i) { f64::NAN } else { v })
                .collect();
            let picked: Vec<f64> = volumes
                .iter()
                .enumerate()
                .map(|(i, &v)| if active == Some(i) { v } else { f64::NAN })
                .collect();
            let rows = Rows::from_columns(
                n,
                [
                    (SharedString::from("normal"), normal),
                    (SharedString::from("picked"), picked),
                ],
            );
            let bucket_labels: Vec<SharedString> =
                s.buckets.iter().map(|b| b.label.clone()).collect();
            let normal_fill = if active.is_some() {
                "fill-chart-1/50"
            } else {
                "fill-chart-1"
            };

            let pills: Vec<View> = s
                .buckets
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    let on = active == Some(i);
                    let vol_text = format_volume_with_unit(
                        sanitize_non_negative(b.volume),
                        &s.unit_label,
                        locale,
                    );
                    let a11y_pill = format!(
                        "{} · {} · {}",
                        b.label,
                        vol_text,
                        (w.bond_count)(b.bond_count)
                    );
                    view()
                        .role(AccessibilityRole::Button)
                        .accessible(true)
                        .label(a11y_pill)
                        .on_press(move |_: &PressEvent| {
                            selected.set(if selected.get() == Some(i) {
                                None
                            } else {
                                Some(i)
                            });
                        })
                        .app_class(cls(if on {
                            "rounded-md bg-primary/15 px-2 py-1"
                        } else {
                            "rounded-md bg-muted px-2 py-1"
                        }))
                        .child(text(b.label.clone()).number_of_lines(1).app_class(cls(
                            if on {
                                "text-xs font-semibold tabular-nums text-primary"
                            } else {
                                "text-xs tabular-nums text-muted-foreground"
                            },
                        )))
                })
                .collect();

            let (total_vol, total_bonds) = maturity_wall_totals(&s.buckets);
            let total_vol_text = format_volume_with_unit(total_vol, &s.unit_label, locale);
            let selected_summary = active.map(|i| {
                let b = &s.buckets[i];
                let vol_text = format_volume_with_unit(
                    sanitize_non_negative(b.volume),
                    &s.unit_label,
                    locale,
                );
                view()
                    .app_class(cls("flex-row flex-wrap items-baseline gap-1.5"))
                    .child(
                        text(b.label.clone()).app_class(cls("text-xs font-semibold text-primary")),
                    )
                    .child(
                        text(vol_text)
                            .app_class(cls("text-xs font-semibold tabular-nums text-foreground")),
                    )
                    .child(
                        text((w.bond_count)(b.bond_count))
                            .app_class(cls("text-xs tabular-nums text-muted-foreground")),
                    )
            });

            let header_caption = unit_caption(&s.currency, &s.unit_label).map(caption);

            view()
                .app_class(cls("gap-2"))
                .children(header_caption)
                .child(
                    plot()
                        .data(rows)
                        .x_scale(Some(band(0.3, 0.12, 0.0, Some(52.0))))
                        .y_scale(Some(Scale::Linear {
                            domain: Some([0.0, y_hi]),
                            reverse: false,
                        }))
                        .interactive(false)
                        .accessibility_label(a11y)
                        .app_class(cls("mr-14 mb-6 h-44"))
                        .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                        .child(
                            bar()
                                .value(key("normal"))
                                .base(BarBase::Value(0.0))
                                .stack(Some(SharedString::from("wall")))
                                .app_class(cls(normal_fill)),
                        )
                        .child(
                            bar()
                                .value(key("picked"))
                                .base(BarBase::Value(0.0))
                                .stack(Some(SharedString::from("wall")))
                                .app_class(cls("fill-primary")),
                        )
                        .child(right_axis(move |v| format_compact_value(v, locale)))
                        .child(index_axis(bucket_labels, 6)),
                )
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap gap-1.5"))
                        .children(pills),
                )
                .child(
                    view()
                        .app_class(cls(
                            "flex-row flex-wrap items-center justify-between gap-2 rounded-lg bg-muted px-3 py-2",
                        ))
                        .child(
                            view()
                                .app_class(cls("flex-row flex-wrap items-baseline gap-1.5"))
                                .child(
                                    text(w.total_volume)
                                        .app_class(cls("text-xs text-muted-foreground")),
                                )
                                .child(text(total_vol_text).app_class(cls(
                                    "text-xs font-semibold tabular-nums text-foreground",
                                )))
                                .child(
                                    text((w.bond_count)(total_bonds)).app_class(cls(
                                        "text-xs tabular-nums text-muted-foreground",
                                    )),
                                ),
                        )
                        .children(selected_summary),
                )
                .into_element()
        })
    })
}

// -----------------------------------------------------------------------------
// 3. StackedBarLineChart
// -----------------------------------------------------------------------------

/// Cumulative stacked bar columns across periods with an overlay total or rate line, using
/// synchronized dual axes when the line unit differs from the bar unit.
#[component]
pub fn StackedBarLineChart(
    props: StackedBarLineChartProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);
        let a11y = props.accessibility_label.get();
        props.snapshot.with(|s| {
            let n = s.periods.len();
            if n == 0 {
                return empty_state(locale).into_element();
            }

            let series_refs: Vec<&[f64]> = s.stacks.iter().map(|st| st.values.as_slice()).collect();
            let Ok(layout) = stacked_bar_line_layout(n, &series_refs, &s.line_values) else {
                return empty_state(locale).into_element();
            };

            if layout.max_bar_total == 0.0 && layout.line_range.is_none() {
                return empty_state(locale).into_element();
            }

            let stack_count = s.stacks.len();
            let mut stack_cols: Vec<Vec<f64>> = vec![vec![f64::NAN; n]; stack_count];
            for col in &layout.columns {
                for seg in &col.segments {
                    if seg.series_index < stack_count && col.period_index < n {
                        stack_cols[seg.series_index][col.period_index] = seg.value;
                    }
                }
            }

            let mut columns: Vec<(SharedString, Vec<f64>)> = Vec::with_capacity(stack_count + 1);
            columns.push((
                SharedString::from("i"),
                (0..n).map(|i| i as f64).collect::<Vec<_>>(),
            ));
            for (i, col) in stack_cols.into_iter().enumerate() {
                columns.push((SharedString::from(format!("s{i}")), col));
            }
            let rows = Rows::from_columns(n, columns);

            let line_slice = &s.line_values[..s.line_values.len().min(n)];
            let use_dual = stacked_bar_line_uses_dual_axis(&s.bar_unit, s.line_unit.as_deref())
                && layout.line_range.is_some();

            let (y_domain, dual_bounds, plotted_line) = if use_dual {
                let bar_hi = padded_top(layout.max_bar_total, 0.12);
                let right =
                    padded_range(line_slice, 0.10).unwrap_or(AxisRange { min: 0.0, max: 1.0 });
                let bounds = DualAxisBounds {
                    left: AxisRange::new(0.0, bar_hi),
                    right,
                };
                let projected: Vec<Option<f64>> = (0..n)
                    .map(|i| {
                        line_slice
                            .get(i)
                            .copied()
                            .flatten()
                            .filter(|v| v.is_finite())
                            .map(|v| project_right_to_left(v, bounds))
                            .filter(|v| v.is_finite())
                    })
                    .collect();
                ([bounds.left.min, bounds.left.max], Some(bounds), projected)
            } else {
                let lo_raw = layout.line_range.map_or(0.0, |lr| lr.min.min(0.0));
                let hi_raw = layout
                    .line_range
                    .map_or(layout.max_bar_total, |lr| layout.max_bar_total.max(lr.max));
                let span = (hi_raw - lo_raw).max(0.0);
                let y_lo = if lo_raw < 0.0 && span.is_finite() {
                    let v = lo_raw - span * 0.08;
                    if v.is_finite() { v } else { lo_raw }
                } else {
                    0.0
                };
                let y_hi = if span.is_finite() && span > 0.0 {
                    let v = hi_raw + span * 0.12;
                    if v.is_finite() { v } else { hi_raw }
                } else {
                    y_lo + 1.0
                };
                let raw: Vec<Option<f64>> = (0..n)
                    .map(|i| {
                        line_slice
                            .get(i)
                            .copied()
                            .flatten()
                            .filter(|v| v.is_finite())
                    })
                    .collect();
                ([y_lo, y_hi], None, raw)
            };

            let bars: Vec<AnyElement> = (0..stack_count)
                .map(|i| {
                    let swatch = series(i);
                    bar()
                        .value(Some(RowAccessor::Key(SharedString::from(format!("s{i}")))))
                        .base(BarBase::Value(0.0))
                        .stack(Some(SharedString::from("stack")))
                        .app_class(owned(format!("fill-{swatch}")))
                        .into_element()
                })
                .collect();

            let line_marks = band_gapped_line(&plotted_line, n, "foreground");

            let mut entries: Vec<LegendEntry> = s
                .stacks
                .iter()
                .enumerate()
                .map(|(i, st)| LegendEntry {
                    label: st.label.to_string(),
                    color: series(i),
                    dashed: false,
                    delta: None,
                })
                .collect();
            if layout.line_range.is_some() {
                let line_name = if s.line_label.trim().is_empty() {
                    w.total.to_owned()
                } else {
                    s.line_label.to_string()
                };
                entries.push(LegendEntry {
                    label: line_name,
                    color: "foreground",
                    dashed: false,
                    delta: None,
                });
            }

            let bar_unit_opt = (!s.bar_unit.trim().is_empty()).then(|| s.bar_unit.to_string());
            let line_unit_opt = s
                .line_unit
                .as_deref()
                .map(str::trim)
                .filter(|u| !u.is_empty())
                .map(str::to_owned);
            let note = match (&bar_unit_opt, &line_unit_opt, dual_bounds.is_some()) {
                (Some(b), Some(l), true) => Some(format!("{b} · {l}")),
                (Some(b), _, _) => Some(b.clone()),
                (None, Some(l), _) => Some(l.clone()),
                (None, None, _) => None,
            };

            let periods = s.periods.clone();
            let chart = if let Some(bounds) = dual_bounds {
                let right_unit = line_unit_opt.unwrap_or_default();
                plot()
                    .data(rows)
                    .x_scale(Some(band(0.3, 0.12, 0.0, Some(52.0))))
                    .y_scale(Some(Scale::Linear {
                        domain: Some(y_domain),
                        reverse: false,
                    }))
                    .interactive(false)
                    .accessibility_label(a11y)
                    .app_class(cls("ml-14 mr-14 mb-6 h-48"))
                    .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                    .children(bars)
                    .children(line_marks)
                    .child(left_axis(move |v| format_compact_value(v, locale)))
                    .child(right_axis(move |v| {
                        format_unit_tick(
                            unproject_left_to_right(v, bounds),
                            Some(right_unit.as_str()),
                            true,
                            locale,
                        )
                    }))
                    .child(index_axis(periods, 6))
                    .into_element()
            } else {
                let shared_unit = bar_unit_opt.unwrap_or_default();
                plot()
                    .data(rows)
                    .x_scale(Some(band(0.3, 0.12, 0.0, Some(52.0))))
                    .y_scale(Some(Scale::Linear {
                        domain: Some(y_domain),
                        reverse: false,
                    }))
                    .interactive(false)
                    .accessibility_label(a11y)
                    .app_class(cls("mr-14 mb-6 h-48"))
                    .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                    .children(bars)
                    .children(line_marks)
                    .child(right_axis(move |v| {
                        format_unit_tick(v, Some(shared_unit.as_str()), true, locale)
                    }))
                    .child(index_axis(periods, 6))
                    .into_element()
            };

            view()
                .app_class(cls("gap-2"))
                .child(legend(entries))
                .child(chart)
                .children(note.map(caption))
                .into_element()
        })
    })
}

// -----------------------------------------------------------------------------
// 4. BondCurveCompare
// -----------------------------------------------------------------------------

/// Multi-series bond curve overlay (up to six series) with interactive legend toggles, solid
/// primary curve with vertex dots, dashed comparison curves, and arbitrary x-coordinates.
#[component]
pub fn BondCurveCompare(props: BondCurveCompareProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let hidden = signal(0u8);
    dynamic(move || {
        let locale = props.locale.get();
        let a11y = props.accessibility_label.get();
        props.snapshot.with(|s| {
            let curve_count = s.curves.len().min(SERIES.len());
            if curve_count == 0 {
                return empty_state(locale).into_element();
            }

            let mask = hidden.get();
            let toggles: Vec<View> = s
                .curves
                .iter()
                .take(curve_count)
                .enumerate()
                .map(|(i, c)| {
                    let is_hidden = (mask & (1u8 << i)) != 0;
                    let swatch = if is_hidden {
                        "muted-foreground"
                    } else {
                        series(i)
                    };
                    let dashed = i > 0;
                    let mark = view().app_class(cls("flex-row gap-0.5")).children(if dashed {
                        vec![
                            view().app_class(owned(format!("h-0.5 w-1 rounded-full bg-{swatch}"))),
                            view().app_class(owned(format!("h-0.5 w-1 rounded-full bg-{swatch}"))),
                        ]
                    } else {
                        vec![view().app_class(owned(format!("h-0.5 w-3 rounded-full bg-{swatch}")))]
                    });
                    view()
                        .role(AccessibilityRole::Button)
                        .accessible(true)
                        .label(c.label.clone())
                        .on_press(move |_: &PressEvent| {
                            hidden.set(hidden.get() ^ (1u8 << i));
                        })
                        .app_class(cls(if is_hidden {
                            "flex-row items-center gap-1.5 rounded-md border border-border px-2 py-1 opacity-50"
                        } else {
                            "flex-row items-center gap-1.5 rounded-md bg-muted px-2 py-1"
                        }))
                        .child(mark)
                        .child(text(c.label.clone()).number_of_lines(1).app_class(cls(
                            if is_hidden {
                                "text-xs text-muted-foreground"
                            } else {
                                "text-xs font-medium text-foreground"
                            },
                        )))
                })
                .collect();

            let visible_curves: Vec<(usize, &[BondCurvePoint])> = s
                .curves
                .iter()
                .take(curve_count)
                .enumerate()
                .filter(|(i, _)| (mask & (1u8 << i)) == 0)
                .map(|(i, c)| (i, c.points.as_slice()))
                .collect();

            let all_xs: Vec<Option<f64>> = visible_curves
                .iter()
                .flat_map(|(_, pts)| pts.iter())
                .filter_map(|p| {
                    (p.x.is_finite() && p.y.is_some_and(f64::is_finite)).then_some(Some(p.x))
                })
                .collect();
            let all_ys: Vec<Option<f64>> = visible_curves
                .iter()
                .flat_map(|(_, pts)| pts.iter())
                .filter_map(|p| {
                    let y = p.y?;
                    (p.x.is_finite() && y.is_finite()).then_some(Some(y))
                })
                .collect();

            let (Some(x_range), Some(y_range)) =
                (padded_range(&all_xs, 0.04), padded_range(&all_ys, 0.10))
            else {
                return view()
                    .app_class(cls("gap-2"))
                    .child(
                        view()
                            .app_class(cls("flex-row flex-wrap gap-1.5"))
                            .children(toggles),
                    )
                    .child(empty_state(locale))
                    .into_element();
            };

            let mut lines: Vec<AnyElement> = Vec::new();
            for &(i, pts) in &visible_curves {
                let pairs: Vec<(f64, Option<f64>)> = pts.iter().map(|p| (p.x, p.y)).collect();
                let swatch = series(i);
                let dashed = i > 0;
                for run in xy_runs(&pairs) {
                    let len = run.len();
                    let run_rows = Rows::from_columns(
                        len,
                        [
                            (
                                SharedString::from("x"),
                                run.iter().map(|&(x, _)| x).collect(),
                            ),
                            (
                                SharedString::from("y"),
                                run.iter().map(|&(_, y)| y).collect(),
                            ),
                        ],
                    );
                    lines.push(
                        line()
                            .data(Some(run_rows))
                            .x(key("x"))
                            .y(key("y"))
                            .curve(Curve::Linear)
                            .dot(i == 0 || len == 1)
                            .dot_class(owned(format!(
                                "size-2 rounded-full border-2 border-{swatch} bg-card"
                            )))
                            .app_class(owned(format!("stroke-{swatch} stroke-2")))
                            .inline_style(if dashed {
                                dash()
                            } else {
                                ElementStyle::default()
                            })
                            .into_element(),
                    );
                }
            }

            let visible_slices: Vec<&[BondCurvePoint]> =
                visible_curves.iter().map(|&(_, pts)| pts).collect();
            let x_labels = curve_x_labels(&visible_slices);
            let x_axis = if !x_labels.is_empty() {
                let picked_idx = downsample_indices(x_labels.len(), 6);
                let tick_vals: Vec<f64> = picked_idx.iter().map(|&idx| x_labels[idx].0).collect();
                plot_axis()
                    .tick_values(Some(tick_vals))
                    .format(Some(TickFormat::from_fn(move |v, _| {
                        x_labels
                            .iter()
                            .find(|(lx, _)| (*lx - v).abs() <= 1e-6)
                            .map_or_else(
                                || SharedString::from(format_axis_number(v, locale)),
                                |(_, label)| label.clone(),
                            )
                    })))
                    .label_class(owned(format!("pt-2 {TICK}")))
            } else {
                let tick_vals = safe_ticks(x_range.min, x_range.max, 5.0);
                plot_axis()
                    .tick_values(Some(tick_vals))
                    .format(Some(TickFormat::from_fn(move |v, _| {
                        format_axis_number(v, locale).into()
                    })))
                    .label_class(owned(format!("pt-2 {TICK}")))
            };

            let y_unit = s.y_unit.clone();
            let footer = axis_caption(&s.x_label, &s.y_label, s.y_unit.as_deref()).map(caption);

            view()
                .app_class(cls("gap-2"))
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap gap-1.5"))
                        .children(toggles),
                )
                .child(
                    plot()
                        .x_scale(Some(Scale::Linear {
                            domain: Some([x_range.min, x_range.max]),
                            reverse: false,
                        }))
                        .y_scale(Some(Scale::Linear {
                            domain: Some([y_range.min, y_range.max]),
                            reverse: false,
                        }))
                        .interactive(false)
                        .accessibility_label(a11y)
                        .app_class(cls("mr-14 mb-6 h-48"))
                        .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                        .children(lines)
                        .child(right_axis(move |v| {
                            format_unit_tick(v, y_unit.as_deref(), false, locale)
                        }))
                        .child(x_axis),
                )
                .children(footer)
                .into_element()
        })
    })
}

// -----------------------------------------------------------------------------
// 5. YieldTenorScatter
// -----------------------------------------------------------------------------

/// 2D scatter plot of bonds by remaining tenor (x) and yield (y), grouped by category with a
/// category filter and compact summary strip.
#[component]
pub fn YieldTenorScatter(props: YieldTenorScatterProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let selected = signal(0usize);
    let switch = dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);
        let categories = props.snapshot.with(|s| distinct_categories(&s.points));
        (categories.len() > 1).then(|| {
            view().app_class(cls("flex-row")).child(segmented(
                std::iter::once((0usize, SharedString::from(w.all))).chain(
                    categories
                        .into_iter()
                        .enumerate()
                        .map(|(i, cat)| (i + 1, cat)),
                ),
                selected,
            ))
        })
    });

    let body = dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);
        let a11y = props.accessibility_label.get();
        props.snapshot.with(|s| {
            let categories = distinct_categories(&s.points);
            let chosen_category = selected
                .get()
                .checked_sub(1)
                .and_then(|idx| categories.get(idx))
                .map(AsRef::as_ref);

            let visible: Vec<&YieldTenorPoint> = s
                .points
                .iter()
                .filter(|p| {
                    p.tenor_years.is_finite()
                        && p.yield_percent.is_finite()
                        && chosen_category.is_none_or(|cat| p.category.as_ref() == cat)
                })
                .collect();

            let Some(stats) = scatter_summary(&visible) else {
                return empty_state(locale).into_element();
            };

            let xs: Vec<Option<f64>> = visible.iter().map(|p| Some(p.tenor_years)).collect();
            let ys: Vec<Option<f64>> = visible.iter().map(|p| Some(p.yield_percent)).collect();
            let mut x_range = padded_range(&xs, 0.08).unwrap_or(AxisRange { min: 0.0, max: 1.0 });
            if stats.min_tenor >= 0.0 && x_range.min < 0.0 && x_range.max > 0.0 {
                x_range.min = 0.0;
            }
            let y_range = padded_range(&ys, 0.12).unwrap_or(AxisRange { min: 0.0, max: 1.0 });

            let has_uncategorized = visible.iter().any(|p| p.category.trim().is_empty());
            let group_count = if categories.is_empty() {
                1
            } else if has_uncategorized {
                categories.len() + 1
            } else {
                categories.len()
            };

            let group_of = |p: &YieldTenorPoint| -> usize {
                if categories.is_empty() {
                    0
                } else {
                    categories
                        .iter()
                        .position(|c| c == &p.category)
                        .unwrap_or(categories.len())
                }
            };

            let mut columns: Vec<(SharedString, Vec<f64>)> = Vec::with_capacity(group_count + 1);
            columns.push((
                SharedString::from("x"),
                visible.iter().map(|p| p.tenor_years).collect(),
            ));
            for g in 0..group_count {
                let col: Vec<f64> = visible
                    .iter()
                    .map(|p| {
                        if group_of(p) == g {
                            p.yield_percent
                        } else {
                            f64::NAN
                        }
                    })
                    .collect();
                columns.push((SharedString::from(format!("g{g}")), col));
            }
            let rows = Rows::from_columns(visible.len(), columns);

            let dots: Vec<AnyElement> = (0..group_count)
                .map(|g| {
                    let swatch = series(g);
                    dot()
                        .value(Some(RowAccessor::Key(SharedString::from(format!("g{g}")))))
                        .r(DotRadius::Points(Points(4.5)))
                        .app_class(owned(format!("fill-{swatch}/75 stroke-{swatch} stroke-1")))
                        .into_element()
                })
                .collect();

            let point_labels: Vec<PlotText> = if visible.len() <= 8 {
                let cutoff = x_range.min + x_range.span() * 0.75;
                visible
                    .iter()
                    .map(|p| {
                        let on_left = p.tenor_years > cutoff;
                        PlotText::new(p.label.clone(), p.tenor_years, p.yield_percent)
                            .align(if on_left {
                                PlotTextAlign::Right
                            } else {
                                PlotTextAlign::Left
                            })
                            .class(format!(
                                "{} -translate-y-1/2 text-xs text-muted-foreground",
                                if on_left { "pr-2" } else { "pl-2" }
                            ))
                    })
                    .collect()
            } else {
                Vec::new()
            };

            let legend_strip = (!categories.is_empty()).then(|| {
                view()
                    .app_class(cls("flex-row flex-wrap items-center gap-x-3 gap-y-1"))
                    .children(
                        categories
                            .iter()
                            .enumerate()
                            .filter(|(_, cat)| chosen_category.is_none_or(|c| c == cat.as_ref()))
                            .map(|(i, cat)| {
                                let swatch = series(i);
                                view()
                                    .app_class(cls("flex-row items-center gap-1"))
                                    .child(view().app_class(owned(format!(
                                        "size-2.5 rounded-full bg-{swatch}"
                                    ))))
                                    .child(
                                        text(cat.clone())
                                            .app_class(cls("text-xs text-muted-foreground")),
                                    )
                            })
                            .collect::<Vec<_>>(),
                    )
            });

            let count_u32 = u32::try_from(stats.count).unwrap_or(u32::MAX);
            let yield_range_text = format_range_pair(
                bond_yield_text(Some(stats.min_yield), locale),
                bond_yield_text(Some(stats.max_yield), locale),
            );
            let tenor_range_text = format_range_pair(
                (w.years)(&format_axis_number(stats.min_tenor, locale)),
                (w.years)(&format_axis_number(stats.max_tenor, locale)),
            );
            let summary_strip = view()
                .app_class(cls(
                    "flex-row flex-wrap items-center gap-x-4 gap-y-1 rounded-lg bg-muted px-3 py-2",
                ))
                .child(
                    text((w.bond_count)(count_u32))
                        .app_class(cls("text-xs font-semibold tabular-nums text-foreground")),
                )
                .child(
                    view()
                        .app_class(cls("flex-row items-baseline gap-1"))
                        .child(text(w.yield_label).app_class(cls("text-xs text-muted-foreground")))
                        .child(
                            text(yield_range_text)
                                .app_class(cls("text-xs tabular-nums text-foreground")),
                        ),
                )
                .child(
                    view()
                        .app_class(cls("flex-row items-baseline gap-1"))
                        .child(text(w.tenor).app_class(cls("text-xs text-muted-foreground")))
                        .child(
                            text(tenor_range_text)
                                .app_class(cls("text-xs tabular-nums text-foreground")),
                        ),
                );

            let x_title = if s.x_label.trim().is_empty() {
                w.tenor
            } else {
                s.x_label.as_ref()
            };
            let y_title = if s.y_label.trim().is_empty() {
                w.yield_label
            } else {
                s.y_label.as_ref()
            };
            let x_tick_values = safe_ticks(x_range.min, x_range.max, 5.0);

            view()
                .app_class(cls("gap-2"))
                .children(legend_strip)
                .child(
                    plot()
                        .data(rows)
                        .x(key("x"))
                        .x_scale(Some(Scale::Linear {
                            domain: Some([x_range.min, x_range.max]),
                            reverse: false,
                        }))
                        .y_scale(Some(Scale::Linear {
                            domain: Some([y_range.min, y_range.max]),
                            reverse: false,
                        }))
                        .interactive(false)
                        .accessibility_label(a11y)
                        .app_class(cls("mr-14 mb-6 h-52"))
                        .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                        .children(dots)
                        .children(
                            (!point_labels.is_empty()).then(|| plot_label().texts(point_labels)),
                        )
                        .child(right_axis(move |v| bond_yield_text(Some(v), locale)))
                        .child(
                            plot_axis()
                                .tick_values(Some(x_tick_values))
                                .format(Some(TickFormat::from_fn(move |v, _| {
                                    let num = format_axis_number(v, locale);
                                    (bond_labels(locale).years)(&num).into()
                                })))
                                .label_class(owned(format!("pt-2 {TICK}"))),
                        ),
                )
                .child(summary_strip)
                .child(caption(format!("{x_title} → · {y_title} ↑")))
                .into_element()
        })
    });

    view().app_class(cls("gap-2")).child(switch).child(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::bonds::spec::BondPriceYieldPoint;

    #[test]
    fn unproject_is_inverse_of_project_right_to_left() {
        let bounds = DualAxisBounds {
            left: AxisRange::new(96.0, 104.0),
            right: AxisRange::new(3.5, 5.5),
        };
        for y in [3.5, 4.0, 4.75, 5.5] {
            let left = project_right_to_left(y, bounds);
            let back = unproject_left_to_right(left, bounds);
            assert!((back - y).abs() < 1e-12, "expected {y}, got {back}");
        }
        assert!(unproject_left_to_right(f64::NAN, bounds).is_nan());
    }

    #[test]
    fn remap_day_markers_handles_identity_and_downsampled_series() {
        let identity: Vec<usize> = (0..100).collect();
        assert_eq!(
            remap_day_markers(100, &identity, &[0, 25, 50, 100, 120]),
            vec![25.0, 50.0]
        );

        let sampled = downsample_indices(500, 101);
        assert_eq!(remap_day_markers(500, &sampled, &[250]), vec![50.0]);
        assert!(remap_day_markers(0, &[], &[10]).is_empty());
        assert!(remap_day_markers(1, &[0], &[0]).is_empty());
    }

    #[test]
    fn xy_runs_splits_on_missing_and_non_finite() {
        let pts = [
            (1.0, Some(4.1)),
            (2.0, None),
            (3.0, Some(f64::NAN)),
            (5.0, Some(4.5)),
            (7.0, Some(4.7)),
            (f64::INFINITY, Some(5.0)),
            (10.0, Some(4.9)),
        ];
        assert_eq!(
            xy_runs(&pts),
            vec![
                vec![(1.0, 4.1)],
                vec![(5.0, 4.5), (7.0, 4.7)],
                vec![(10.0, 4.9)],
            ]
        );
    }

    #[test]
    fn maturity_wall_totals_ignore_negative_and_non_finite() {
        let buckets = vec![
            MaturityBucket {
                label: "2026".into(),
                volume: 120.5,
                bond_count: 3,
            },
            MaturityBucket {
                label: "2027".into(),
                volume: f64::NAN,
                bond_count: 2,
            },
            MaturityBucket {
                label: "2028".into(),
                volume: -10.0,
                bond_count: 1,
            },
            MaturityBucket {
                label: "2029".into(),
                volume: 79.5,
                bond_count: 4,
            },
        ];
        let (vol, count) = maturity_wall_totals(&buckets);
        assert!((vol - 200.0).abs() < 1e-12);
        assert_eq!(count, 10);
    }

    #[test]
    fn stacked_bar_line_dual_axis_detection() {
        assert!(!stacked_bar_line_uses_dual_axis("USD B", None));
        assert!(!stacked_bar_line_uses_dual_axis("USD B", Some("")));
        assert!(!stacked_bar_line_uses_dual_axis("USD B", Some("usd b")));
        assert!(stacked_bar_line_uses_dual_axis("USD B", Some("%")));
        assert!(stacked_bar_line_uses_dual_axis("亿", Some("只")));
    }

    #[test]
    fn curve_x_labels_sorts_and_deduplicates() {
        let c1 = vec![
            BondCurvePoint {
                x: 10.0,
                x_label: Some("10Y".into()),
                y: Some(4.5),
            },
            BondCurvePoint {
                x: 2.0,
                x_label: Some("2Y".into()),
                y: Some(4.1),
            },
        ];
        let c2 = vec![
            BondCurvePoint {
                x: 2.0,
                x_label: Some("2Y".into()),
                y: Some(4.2),
            },
            BondCurvePoint {
                x: 5.0,
                x_label: Some("5Y".into()),
                y: Some(4.3),
            },
        ];
        let got = curve_x_labels(&[&c1, &c2]);
        assert_eq!(
            got,
            vec![
                (2.0, SharedString::from("2Y")),
                (5.0, SharedString::from("5Y")),
                (10.0, SharedString::from("10Y")),
            ]
        );
    }

    #[test]
    fn scatter_categories_and_summary() {
        let pts = vec![
            YieldTenorPoint {
                label: "B1".into(),
                category: "IG".into(),
                tenor_years: 2.0,
                yield_percent: 4.5,
                ..YieldTenorPoint::default()
            },
            YieldTenorPoint {
                label: "B2".into(),
                category: "HY".into(),
                tenor_years: 5.0,
                yield_percent: 7.2,
                ..YieldTenorPoint::default()
            },
            YieldTenorPoint {
                label: "B3".into(),
                category: "IG".into(),
                tenor_years: 10.0,
                yield_percent: 5.1,
                ..YieldTenorPoint::default()
            },
            YieldTenorPoint {
                label: "Bad".into(),
                category: "Distressed".into(),
                tenor_years: f64::NAN,
                yield_percent: 12.0,
                ..YieldTenorPoint::default()
            },
        ];
        assert_eq!(
            distinct_categories(&pts),
            vec![SharedString::from("IG"), SharedString::from("HY")]
        );
        let refs: Vec<&YieldTenorPoint> = pts.iter().collect();
        let stats = scatter_summary(&refs).expect("three finite points");
        assert_eq!(stats.count, 3);
        assert_eq!(stats.min_yield, 4.5);
        assert_eq!(stats.max_yield, 7.2);
        assert_eq!(stats.min_tenor, 2.0);
        assert_eq!(stats.max_tenor, 10.0);
    }

    #[test]
    fn latest_quote_reads_observations_the_plot_downsamples_away() {
        let mut points: Vec<BondPriceYieldPoint> = (0..1_000)
            .map(|_| BondPriceYieldPoint {
                price: Some(100.0),
                yield_percent: Some(4.0),
                ..BondPriceYieldPoint::default()
            })
            .collect();
        points[998].price = Some(101.0);
        points[998].yield_percent = Some(3.9);
        points[999].price = None;
        points[999].yield_percent = Some(f64::NAN);
        assert!(!downsample_indices(points.len(), MAX_PLOT_POINTS).contains(&998));
        let snapshot = BondPriceYieldSnapshot {
            intraday: true,
            prev_close: Some(100.0),
            points,
            ..BondPriceYieldSnapshot::default()
        };
        assert_eq!(latest_quote(&snapshot, true), Some(101.0));
        assert_eq!(latest_quote(&snapshot, false), Some(3.9));

        // With no other price, every sampled value is missing; the domain still spans the quote.
        let only_latest = BondPriceYieldSnapshot {
            prev_close: None,
            points: snapshot
                .points
                .iter()
                .enumerate()
                .map(|(i, p)| BondPriceYieldPoint {
                    price: p.price.filter(|_| i == 998),
                    ..p.clone()
                })
                .collect(),
            ..snapshot
        };
        let sampled: Vec<Option<f64>> =
            downsample_indices(only_latest.points.len(), MAX_PLOT_POINTS)
                .into_iter()
                .map(|i| only_latest.points[i].price)
                .collect();
        assert!(sampled.iter().all(Option::is_none));
        let latest = latest_quote(&only_latest, true).unwrap();
        let range = intraday_range(&sampled, latest, [None, None]).unwrap();
        assert!(range.min < 101.0 && 101.0 < range.max);
    }

    #[test]
    fn safe_ticks_handles_degenerate_domains() {
        assert!(safe_ticks(f64::NAN, 10.0, 5.0).is_empty());
        assert_eq!(safe_ticks(5.0, 5.0, 5.0), vec![5.0]);
        assert_eq!(safe_ticks(10.0, 5.0, 5.0), vec![10.0]);
        assert!(!safe_ticks(0.0, 10.0, 5.0).is_empty());
    }

    #[test]
    fn padded_top_and_formatting_helpers() {
        assert_eq!(padded_top(0.0, 0.12), 1.0);
        assert_eq!(padded_top(-5.0, 0.12), 1.0);
        assert_eq!(padded_top(f64::NAN, 0.12), 1.0);
        assert!((padded_top(100.0, 0.12) - 112.0).abs() < 1e-12);
        assert_eq!(padded_top(f64::MAX, 0.12), f64::MAX);

        assert_eq!(format_range_pair("5.00%".into(), "5.00%".into()), "5.00%");
        assert_eq!(
            format_range_pair("4.50%".into(), "7.20%".into()),
            "4.50% – 7.20%"
        );

        assert_eq!(
            format_unit_tick(4.25, Some("%"), false, Locale::En),
            "4.25%"
        );
        assert_eq!(
            format_unit_tick(125.0, Some("bp"), false, Locale::En),
            "125.0 bp"
        );
        assert_eq!(format_unit_tick(f64::NAN, Some("%"), false, Locale::En), "");

        assert_eq!(signed_text_direction("+0.250"), Direction::Up);
        assert_eq!(signed_text_direction("−0.250"), Direction::Down);
        assert_eq!(signed_text_direction("0.000"), Direction::Flat);
    }
}
