//! The plot charts in print: each mirrors its on-screen chart in `crate::charts::finance` (heights, colors, which
//! texts it writes) with the same data helpers.

use super::svg::{Anchor, BELOW, Bands, Doc, FONT, GAP, LegendEntry, ROW, extent, value_axis};
use super::{ChartSvgError, Ink, finite, non_empty};
use crate::base::Locale;
use crate::cards::data::{
    RebasedChange, currency_text, metric_figure, percent_text, period_text, price_text, rebased,
    relative_change,
};
use crate::cards::labels::labels;
use crate::cards::spec::{
    FinancialTrendSnapshot, MetricKind, PeerComparisonSnapshot, Period, PriceChartSnapshot,
    RelativeSeriesRole, RelativeTrendSnapshot, StatementChartSnapshot,
};
use crate::charts::finance::{period_color, price_caption, runs};
use crate::core::format::format_figure;
use crate::core::layout::LinearScale;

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
    let (x0, x1) = (names, width - 64.0);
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
            let text = format_figure(
                metric_figure(MetricKind::Amount, Some(s.unit), Some(v)),
                locale.format(),
            );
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
