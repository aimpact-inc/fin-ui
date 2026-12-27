//! The plot charts in print: each mirrors its on-screen chart in `crate::charts::finance` (heights, colors, which
//! texts it writes) with the same data helpers.

use super::svg::{
    Anchor, BELOW, Bands, Doc, FONT, GAP, LegendEntry, ROW, extent, n, text_width, value_axis,
};
use super::{ChartSvgError, Ink, finite, non_empty};
use crate::base::Locale;
use crate::cards::data::{
    RebasedChange, currency_text, metric_figure, percent_text, period_text, price_text, rebased,
    relative_change, sector_label, sector_reasons,
};
use crate::cards::labels::labels;
use crate::cards::spec::{
    FinancialTrendSnapshot, MetricKind, PeerComparisonSnapshot, Period, PriceChartSnapshot,
    RelativeSeriesRole, RelativeTrendSnapshot, SectorMapSnapshot, StatementChartSnapshot,
    StatementSankeySnapshot,
};
use crate::charts::finance::{period_color, price_caption, runs};
use crate::charts::sankey::FlowTone;
use crate::charts::sector_map::sector_caption;
use crate::charts::statement_sankey::flow_caption;
use crate::core::format::{Figure, Measure, format_figure};
use crate::core::layout::heatmap::{HeatGrid, HeatScale, HeatShade, HeatSide};
use crate::core::layout::{
    CubicBezier, LinearScale, Point, Rect, SankeyConfig, SankeyLayout, SankeyLinkInput,
    sankey_layout,
};

/// Room above a plot so its top tick label is not cut.
const PAD: f64 = 6.0;

/// Row `index` of `count` across `[x0, x1]`: first at the left edge, last at the right, one alone in the middle.
fn across(index: usize, count: usize, x0: f64, x1: f64) -> f64 {
    if count <= 1 {
        (x0 + x1) / 2.0
    } else {
        x0 + index as f64 / (count - 1) as f64 * (x1 - x0)
    }
}

/// A bar from zero to `value` on a vertical scale, at least half a pixel tall.
fn column(
    doc: &mut Doc<'_>,
    scale: &LinearScale,
    x: f64,
    width: f64,
    value: f64,
    fill: &str,
    opacity: f64,
) -> Result<(f64, f64), ChartSvgError> {
    let (from, to) = (scale.map(0.0)?, scale.map(value)?);
    doc.rect(
        x,
        from.min(to),
        width,
        (to - from).abs().max(0.5),
        fill,
        opacity,
    );
    Ok((from, to))
}

/// The close-price line, its price axis on the right, the first and last dates below.
pub(super) fn price_chart(
    s: &PriceChartSnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let points = non_empty(&s.points, "points")?;
    let closes = points
        .iter()
        .map(|p| finite(Some(p.1), "a close").map(Option::unwrap_or_default))
        .collect::<Result<Vec<f64>, _>>()?;
    let mut doc = Doc::new(ink, width);
    let top = doc.caption(0.0, &price_caption(&s.currency, s.adjustment_basis, locale)) + GAP + PAD;
    let axis = value_axis(extent(closes.iter().copied(), false), |v| {
        price_text(Some(v), locale)
    })?;
    let (x0, x1, bottom) = (0.0, width - axis.width, top + 160.0);
    let scale = LinearScale::new(axis.domain, (bottom, top))?;
    doc.value_axis(&axis, &scale, x0, x1)?;
    let line = closes
        .iter()
        .enumerate()
        .map(|(i, v)| Ok((across(i, closes.len(), x0, x1), scale.map(*v)?)))
        .collect::<Result<Vec<_>, ChartSvgError>>()?;
    doc.polyline(&line, ink.series(0), 2.0, false);
    let last = (points.len() > 1).then(|| &*points[points.len() - 1].0);
    doc.date_axis(&points[0].0, last, x0, x1, bottom);
    Ok(doc.finish(bottom + BELOW, label))
}

/// Each series as its change since the first date, the benchmark dashed, a missing value left as a gap.
pub(super) fn relative_trend(
    s: &RelativeTrendSnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let dates = non_empty(&s.dates, "dates")?;
    non_empty(&s.series, "series")?;
    for x in &s.series {
        if x.values.len() != dates.len() {
            return Err(ChartSvgError::new(format!(
                "series {:?} has {} values for {} dates",
                &*x.name,
                x.values.len(),
                dates.len()
            )));
        }
        for v in &x.values {
            finite(*v, "a level")?;
        }
        if !matches!(x.values.first(), Some(Some(first)) if *first > 0.0) {
            return Err(ChartSvgError::new(format!(
                "series {:?} must start with a positive level",
                &*x.name
            )));
        }
    }
    let words = labels(locale);
    let last = dates.len() - 1;
    let entries: Vec<LegendEntry> = s
        .series
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let benchmark = x.role == RelativeSeriesRole::Benchmark;
            let delta = relative_change(&x.values, last, locale);
            LegendEntry {
                label: if benchmark {
                    (words.qualified)(&x.name, words.benchmark)
                } else {
                    x.name.to_string()
                },
                color: ink.series(i).to_owned(),
                dashed: benchmark,
                delta: Some((delta.text, ink.direction(delta.direction).to_owned())),
            }
        })
        .collect();
    let changes: Vec<Vec<Option<f64>>> = s
        .series
        .iter()
        .map(|x| {
            (0..x.values.len())
                .map(|at| match rebased(&x.values, at) {
                    RebasedChange::Value(v) => v,
                    RebasedChange::AboveRange | RebasedChange::BelowRange => None,
                })
                .collect()
        })
        .collect();
    let mut doc = Doc::new(ink, width);
    let top = doc.legend(0.0, &entries) + GAP + PAD;
    let all = changes.iter().flatten().flatten().copied();
    let axis = value_axis(extent(all, true), |v| percent_text(Some(v), locale))?;
    let (x0, x1, bottom) = (0.0, width - axis.width, top + 144.0);
    let scale = LinearScale::new(axis.domain, (bottom, top))?;
    doc.value_axis(&axis, &scale, x0, x1)?;
    doc.zero_line(&scale, x0, x1)?;
    for (i, (x, values)) in s.series.iter().zip(&changes).enumerate() {
        for run in runs(values) {
            let line = run
                .iter()
                .map(|(at, v)| Ok((across(*at, dates.len(), x0, x1), scale.map(*v)?)))
                .collect::<Result<Vec<_>, ChartSvgError>>()?;
            doc.polyline(
                &line,
                ink.series(i),
                2.0,
                x.role == RelativeSeriesRole::Benchmark,
            );
        }
    }
    doc.date_axis(&dates[0], (last > 0).then(|| &*dates[last]), x0, x1, bottom);
    Ok(doc.finish(bottom + BELOW, label))
}

/// Revenue and net income side by side per period. A negative value grows down; a missing one has no bar.
pub(super) fn financial_trend(
    s: &FinancialTrendSnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let periods = non_empty(&s.periods, "periods")?;
    let mut pairs = Vec::with_capacity(periods.len());
    for p in periods {
        pairs.push([
            finite(p.revenue, "revenue")?,
            finite(p.parent_net_income, "net income")?,
        ]);
    }
    let columns = &labels(locale).columns;
    let mut doc = Doc::new(ink, width);
    let mut top = doc.caption(0.0, &s.currency);
    top += doc.legend(
        top,
        &[
            LegendEntry {
                label: columns.revenue.into(),
                color: ink.series(0).to_owned(),
                dashed: false,
                delta: None,
            },
            LegendEntry {
                label: columns.parent_net_income.into(),
                color: ink.series(1).to_owned(),
                dashed: false,
                delta: None,
            },
        ],
    );
    top += GAP + PAD;
    let mut axis = value_axis(
        extent(pairs.iter().flatten().flatten().copied(), true),
        |v| currency_text(Some(v), locale),
    )?;
    // Periods without a single figure have no scale to show: the zero line only.
    if pairs.iter().flatten().all(Option::is_none) {
        axis.ticks.clear();
        axis.labels.clear();
    }
    let (x0, x1, bottom) = (0.0, width - axis.width, top + 144.0);
    let scale = LinearScale::new(axis.domain, (bottom, top))?;
    doc.value_axis(&axis, &scale, x0, x1)?;
    let bands = Bands::new(periods.len(), x0, x1, 0.3, 0.15, Some(64.0));
    let gap = bands.band * 0.1;
    let bar = (bands.band - gap) / 2.0;
    for (i, pair) in pairs.iter().enumerate() {
        for (k, value) in pair.iter().enumerate() {
            if let Some(v) = value {
                column(
                    &mut doc,
                    &scale,
                    bands.left(i) + k as f64 * (bar + gap),
                    bar,
                    *v,
                    ink.series(k),
                    1.0,
                )?;
            }
        }
    }
    doc.zero_line(&scale, x0, x1)?;
    let muted = ink.muted.clone();
    let baseline = bottom + 14.0;
    let first = &periods[0].period_end;
    if periods.len() == 1 {
        doc.text(
            bands.left(0) + bands.band / 2.0,
            baseline,
            first,
            Anchor::Middle,
            &muted,
        );
    } else {
        let last = periods.len() - 1;
        doc.text(bands.left(0), baseline, first, Anchor::Start, &muted);
        doc.text(
            bands.left(last) + bands.band,
            baseline,
            &periods[last].period_end,
            Anchor::End,
            &muted,
        );
    }
    Ok(doc.finish(bottom + BELOW, label))
}

/// Points per statement line, as the screen's `LINE_HEIGHT`.
const LINE_HEIGHT: f64 = 32.0;

/// Bars across: the current period is the upper bar of each line and the previous one below it.
pub(super) fn statement_chart(
    s: &StatementChartSnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let metrics = non_empty(&s.metrics, "metrics")?;
    let periods = non_empty(&s.periods, "periods")?;
    // The screen draws the current and the comparison period; the legend names every period.
    let drawn = periods.len().min(2);
    let mut values: Vec<Vec<Option<f64>>> = Vec::with_capacity(drawn);
    for p in &periods[..drawn] {
        let mut row = Vec::with_capacity(metrics.len());
        for m in metrics {
            let Some(v) = p.metrics.0.get(&*m.id) else {
                return Err(ChartSvgError::new(format!(
                    "period {} has no figure for metric {:?}",
                    &*p.period_end, &*m.id
                )));
            };
            row.push(finite(*v, "a statement figure")?);
        }
        values.push(row);
    }
    let words = labels(locale);
    let entries: Vec<LegendEntry> = periods
        .iter()
        .enumerate()
        .map(|(i, p)| LegendEntry {
            label: period_text(
                &Period {
                    period_end: p.period_end.clone(),
                    period_type: p.period_type,
                },
                locale,
            ),
            color: ink.series(period_color(i)).to_owned(),
            dashed: false,
            delta: None,
        })
        .collect();
    let mut doc = Doc::new(ink, width);
    let mut top = doc.caption(
        0.0,
        &format!(
            "{} · {}",
            words.reports.get(s.report_kind.into()),
            &*s.currency
        ),
    );
    top += doc.legend(top, &entries) + GAP;
    // The line labels' column, the screen's `w-40`; the value labels' room right of the bars, its `mr-16`.
    let names = (width * 0.3).min(160.0);
    let written = |v: f64| {
        format_figure(
            metric_figure(MetricKind::Amount, Some(s.unit), Some(v)),
            locale.format(),
        )
    };
    // A loss is written left of its bar: it needs room beside the names.
    let losses = values.iter().flatten().flatten().filter(|v| **v < 0.0);
    let loss_room = losses
        .map(|v| text_width(&written(*v), FONT) + 4.0)
        .fold(0.0, f64::max);
    let (x0, x1) = (names + loss_room, width - 64.0);
    let scale = LinearScale::new(
        extent(values.iter().flatten().flatten().copied(), true),
        (x0, x1),
    )?;
    let zero = scale.map(0.0)?;
    let band = LINE_HEIGHT * 0.8;
    let gap = band * 0.1;
    let bar = (band - gap * (drawn - 1) as f64) / drawn as f64;
    let (foreground, muted) = (ink.foreground.clone(), ink.muted.clone());
    for (row, m) in metrics.iter().enumerate() {
        let line_top = top + row as f64 * LINE_HEIGHT;
        doc.clipped_text(
            0.0,
            line_top,
            names - 8.0,
            LINE_HEIGHT,
            &m.label,
            &foreground,
        );
        for (k, period) in values.iter().enumerate() {
            let Some(v) = period[row] else { continue };
            let y = line_top + (LINE_HEIGHT - band) / 2.0 + k as f64 * (bar + gap);
            let end = scale.map(v)?;
            doc.rect(
                zero.min(end),
                y,
                (end - zero).abs().max(0.5),
                bar,
                ink.series(period_color(k)),
                1.0,
            );
            let text = written(v);
            let (x, anchor) = if v < 0.0 {
                (end - 4.0, Anchor::End)
            } else {
                (end + 4.0, Anchor::Start)
            };
            doc.text(x, y + bar / 2.0 + FONT * 0.35, &text, anchor, &muted);
        }
    }
    let bottom = top + metrics.len() as f64 * LINE_HEIGHT;
    doc.line((zero, top), (zero, bottom), &muted, 1.0);
    Ok(doc.finish(bottom + 4.0, label))
}

/// The height of each metric's plot, the screen's `h-16`, and the room above it for value labels, its `mt-4`.
const PEER_PLOT: f64 = 64.0;
const PEER_ROOM: f64 = 16.0;

/// One bar chart per metric across the companies, the subject in its own color and starred under its bar.
pub(super) fn peer_comparison(
    s: &PeerComparisonSnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let metrics = non_empty(&s.metrics, "metrics")?;
    let companies = non_empty(&s.companies, "companies")?;
    if !companies.iter().any(|c| c.code == s.subject) {
        return Err(ChartSvgError::new(format!(
            "subject {:?} is not a listed company",
            &*s.subject
        )));
    }
    let mut table: Vec<Vec<Option<f64>>> = Vec::with_capacity(metrics.len());
    for m in metrics {
        if m.kind == MetricKind::Amount && s.unit.is_none() {
            return Err(ChartSvgError::new(format!(
                "amount metric {:?} requires a unit",
                &*m.id
            )));
        }
        let Some(row) = s.values.0.get(&*m.id) else {
            return Err(ChartSvgError::new(format!(
                "no values for metric {:?}",
                &*m.id
            )));
        };
        let mut figures = Vec::with_capacity(companies.len());
        for c in companies {
            let Some(v) = row.0.get(&*c.code) else {
                return Err(ChartSvgError::new(format!(
                    "metric {:?} has no figure for company {:?}",
                    &*m.id, &*c.code
                )));
            };
            figures.push(finite(*v, "a peer figure")?);
        }
        table.push(figures);
    }
    let words = labels(locale);
    // A metric read in a currency has one currency for every company.
    let currency = companies.first().and_then(|c| c.currency.as_deref());
    let (foreground, muted) = (ink.foreground.clone(), ink.muted.clone());
    let mut doc = Doc::new(ink, width);
    let bands = Bands::new(companies.len(), 0.0, width, 0.3, 0.15, Some(48.0));
    let mut top = 0.0;
    for (index, (metric, figures)) in metrics.iter().zip(&table).enumerate() {
        if index > 0 {
            top += 12.0;
        }
        let heading = match (currency, metric.kind) {
            (Some(c), MetricKind::Amount | MetricKind::PerShare) => {
                (words.qualified)(&metric.label, c)
            }
            _ => metric.label.to_string(),
        };
        doc.text_weighted(
            0.0,
            Doc::baseline(top),
            &heading,
            Anchor::Start,
            &foreground,
            true,
        );
        let plot_top = top + ROW + PEER_ROOM;
        let bottom = plot_top + PEER_PLOT;
        // A negative bar writes its value below its end: room for it above the company names.
        let present = figures.iter().flatten().copied();
        let (lo, hi) = extent(present.clone(), true);
        let domain = if present.clone().any(|v| v < 0.0) {
            (lo - (hi - lo) * 0.35, hi)
        } else {
            (lo, hi)
        };
        let scale = LinearScale::new(domain, (bottom, plot_top))?;
        doc.zero_line(&scale, 0.0, width)?;
        for (i, (company, value)) in companies.iter().zip(figures).enumerate() {
            let subject = company.code == s.subject;
            let center = bands.left(i) + bands.band / 2.0;
            if let Some(v) = value {
                let (fill, opacity) = if subject {
                    (ink.series(0), 1.0)
                } else {
                    (ink.muted.as_str(), 0.4)
                };
                let (_, end) = column(
                    &mut doc,
                    &scale,
                    bands.left(i),
                    bands.band,
                    *v,
                    fill,
                    opacity,
                )?;
                let text = format_figure(
                    metric_figure(metric.kind, s.unit, Some(*v)),
                    locale.format(),
                );
                let y = if *v < 0.0 {
                    end + FONT + 2.0
                } else {
                    end - 4.0
                };
                doc.text(center, y, &text, Anchor::Middle, &muted);
            }
            let (name, color) = if subject {
                (format!("★ {}", &*company.code), &foreground)
            } else {
                (company.code.to_string(), &muted)
            };
            doc.text(center, bottom + 14.0, &name, Anchor::Middle, color);
        }
        top = bottom + BELOW;
    }
    Ok(doc.finish(top, label))
}

/// The Sankey's height, the screen's `h-64`.
const FLOW_HEIGHT: f64 = 256.0;
/// A line's node width and the least gap between two nodes in a column, as the screen's Sankey draws them.
const FLOW_NODE: f64 = 10.0;
const FLOW_GAP: f64 = 18.0;
/// The room kept right of the last column for its labels, and the space between a node and its label.
const FLOW_LABELS: f64 = 132.0;
const FLOW_SPACE: f64 = 6.0;

/// The path data of a ribbon: along its top edge, down, and back along its bottom edge.
fn ribbon(top: &CubicBezier, bottom: &CubicBezier) -> String {
    let p = |p: Point| format!("{} {}", n(p.x), n(p.y));
    format!(
        "M{}C{} {} {}L{}C{} {} {}Z",
        p(top.p0),
        p(top.p1),
        p(top.p2),
        p(top.p3),
        p(bottom.p3),
        p(bottom.p2),
        p(bottom.p1),
        p(bottom.p0)
    )
}

/// The left edge of each column.
fn column_edges(layout: &SankeyLayout) -> Vec<f64> {
    let mut edges = vec![f64::INFINITY; layout.column_count];
    for node in &layout.nodes {
        if let Some(edge) = edges.get_mut(node.column) {
            *edge = edge.min(node.rect.x);
        }
    }
    edges
}

/// One period's flows between the lines of a statement, as the screen's Sankey lays them out: each line's name and
/// value on one line right of its node when every label fits before the next column, else above its node.
pub(super) fn statement_sankey(
    s: &StatementSankeySnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let index = |id: &str| {
        s.nodes
            .iter()
            .position(|n| n.id == id)
            .ok_or_else(|| ChartSvgError::new(format!("a link names an unknown line {id:?}")))
    };
    let mut inputs = Vec::with_capacity(s.links.len());
    for link in &s.links {
        inputs.push(SankeyLinkInput {
            source: index(&link.source)?,
            target: index(&link.target)?,
            value: link.value,
        });
    }
    let mut doc = Doc::new(ink, width);
    let top = doc.caption(0.0, &flow_caption(s, locale));
    let lay = |w: f64, y: f64, h: f64, gap: f64| {
        sankey_layout(
            s.nodes.len(),
            &inputs,
            &SankeyConfig::new(Rect::new(0.0, y, w, h), FLOW_NODE, gap),
        )
    };
    let beside = lay(width - FLOW_LABELS, top, FLOW_HEIGHT, FLOW_GAP)?;
    let measure = Measure::Amount(s.unit.into());
    let texts: Vec<(&str, String)> = beside
        .nodes
        .iter()
        .map(|n| {
            (
                s.nodes.get(n.index).map_or("", |line| line.label.as_str()),
                format_figure(Figure::new(measure, Some(n.value)), locale.format()),
            )
        })
        .collect();
    let line_width =
        |(name, value): &(&str, String)| text_width(name, FONT) + 4.0 + text_width(value, FONT);
    let edges = column_edges(&beside);
    // The last column has no next column: its lines must end inside the paper.
    let fits = beside.nodes.iter().all(|n| {
        let next = edges
            .get(n.column + 1)
            .copied()
            .unwrap_or(width + FLOW_SPACE);
        let start = n.rect.x + n.rect.width + FLOW_SPACE;
        line_width(&texts[n.index]) + 4.0 <= next - start - FLOW_SPACE
    });
    let block = ROW * 2.0;
    let layout = if fits {
        beside
    } else {
        lay(
            width,
            top + block + 2.0,
            FLOW_HEIGHT - block - 2.0,
            block + FLOW_SPACE,
        )?
    };
    let accent = |i: usize| s.nodes.get(i).and_then(|n| n.tone) == Some(FlowTone::Accent);
    let tone = |i: usize| {
        if accent(i) {
            ink.series(0).to_owned()
        } else {
            ink.muted.clone()
        }
    };
    // A ribbon takes its target's tone, lighter.
    for link in &layout.links {
        let opacity = if accent(link.target) { 0.3 } else { 0.25 };
        doc.path(
            &ribbon(&link.top, &link.bottom),
            &tone(link.target),
            opacity,
        );
    }
    for n in &layout.nodes {
        doc.rect(
            n.rect.x,
            n.rect.y,
            n.rect.width,
            n.rect.height.max(1.0),
            &tone(n.index),
            1.0,
        );
    }
    let (foreground, muted) = (ink.foreground.clone(), ink.muted.clone());
    let last = layout.column_count.saturating_sub(1);
    for n in &layout.nodes {
        let (name, value) = &texts[n.index];
        if fits {
            let x = n.rect.x + n.rect.width + FLOW_SPACE;
            let y =
                (n.rect.y + n.rect.height / 2.0 + FONT * 0.35).clamp(top + FONT, top + FLOW_HEIGHT);
            doc.text(x, y, name, Anchor::Start, &foreground);
            let after = x + text_width(name, FONT) + 4.0;
            doc.text(after, y, value, Anchor::Start, &muted);
        } else {
            let (x, anchor) = if n.column == 0 {
                (n.rect.x, Anchor::Start)
            } else if n.column == last {
                (n.rect.x + n.rect.width, Anchor::End)
            } else {
                (n.rect.x + n.rect.width / 2.0, Anchor::Middle)
            };
            let y = n.rect.y - block - 2.0;
            doc.text(x, y + ROW - 4.0, name, anchor, &foreground);
            doc.text(x, y + ROW * 2.0 - 4.0, value, anchor, &muted);
        }
    }
    Ok(doc.finish(top + FLOW_HEIGHT, label))
}

/// A sector row's height, its change swatch's width and the space after the swatch.
const SECTOR_ROW: f64 = 22.0;
const SWATCH: f64 = 56.0;
const SWATCH_SPACE: f64 = 6.0;

/// A shade's fill and opacity, or none for the scale's neutral step.
fn heat_fill(ink: &Ink, shade: HeatShade) -> Option<(&str, f64)> {
    let color = match shade.side {
        HeatSide::Low => &ink.heat_low,
        HeatSide::High => &ink.heat_high,
    };
    (shade.level > 0).then_some((color.as_str(), shade.alpha()))
}

/// Sectors in rank order, each row its label (`Banks · +12.3亿`), a swatch shaded by its change around zero and the
/// change beside it, then the scale's legend and the reasons for blank figures. The change sits beside its swatch, not
/// on it: an SVG cannot know the page behind a translucent fill, so text on it could not be sure to contrast.
pub(super) fn sector_map(
    s: &SectorMapSnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let sectors = non_empty(&s.sectors, "sectors")?;
    let mut values = Vec::with_capacity(sectors.len());
    for sector in sectors {
        finite(sector.net_inflow, "a net inflow")?;
        values.push(vec![finite(sector.change_percent, "a change")?]);
    }
    let rows = sectors.iter().map(|x| x.name.to_string()).collect();
    let grid = HeatGrid::new(rows, vec![String::new()], values)?;
    // No present change, or every change at zero, leaves the swatches blank, as on screen.
    let scale = HeatScale::diverging(&grid, 0.0, None).ok();
    let words = labels(locale);
    let percent = |v: Option<f64>| format_figure(Figure::new(Measure::Percent, v), locale.format());
    let mut doc = Doc::new(ink, width);
    let mut top = doc.caption(0.0, &sector_caption(s, locale));
    let names = (width * 0.45).min(240.0);
    let (foreground, muted) = (ink.foreground.clone(), ink.muted.clone());
    doc.text(
        names,
        top + FONT,
        words.columns.change,
        Anchor::Start,
        &muted,
    );
    top += ROW;
    for sector in sectors {
        let row_label = sector_label(sector, s.unit, locale);
        doc.clipped_text(0.0, top, names - 8.0, SECTOR_ROW, &row_label, &foreground);
        if let (Some(scale), Some(change)) = (&scale, sector.change_percent)
            && let Some((fill, opacity)) = heat_fill(ink, scale.shade(change))
        {
            doc.rect(names, top + 2.0, SWATCH, SECTOR_ROW - 4.0, fill, opacity);
        }
        doc.text(
            names + SWATCH + SWATCH_SPACE,
            top + SECTOR_ROW / 2.0 + FONT * 0.35,
            &percent(sector.change_percent),
            Anchor::Start,
            &foreground,
        );
        top += SECTOR_ROW;
    }
    if let Some(scale) = &scale {
        top += GAP;
        let shades = scale.legend();
        for (i, shade) in shades.iter().enumerate() {
            let x = i as f64 * 22.0;
            match heat_fill(ink, *shade) {
                Some((fill, opacity)) => doc.rect(x, top, 20.0, 10.0, fill, opacity),
                None => doc.rounded((x, top, 20.0, 10.0), 2.0, None, Some(&ink.border)),
            }
        }
        let end = shades.len() as f64 * 22.0 - 2.0;
        let ends = scale.legend_values();
        let anchors = [Anchor::Start, Anchor::Middle, Anchor::End];
        for (i, (v, anchor)) in ends.iter().zip(anchors).enumerate() {
            let x = end * i as f64 / (ends.len() - 1) as f64;
            doc.text(
                x,
                top + 10.0 + ROW - 4.0,
                &percent(Some(*v)),
                anchor,
                &muted,
            );
        }
        top += 10.0 + ROW;
    }
    for line in sector_reasons(s, locale) {
        top += 2.0;
        doc.text(0.0, Doc::baseline(top), &line, Anchor::Start, &muted);
        top += ROW;
    }
    Ok(doc.finish(top, label))
}
