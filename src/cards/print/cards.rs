//! The cards in print: each mirrors its on-screen card in `crate::cards` (the tiles, rows and columns it lays out,
//! the texts it writes and their colors) with the same data helpers and labels. Where the screen offers more on a
//! press, print writes it all: every event, and the reason for a blank figure under it.

use super::svg::{Anchor, Doc, FONT, ROW, Style, text_width, wrap};
use super::{ChartSvgError, Ink, finite, non_empty};
use crate::base::Locale;
use crate::cards::data::{
    axis_text, cell_text, count_text, figure_text, is_base_cell, metric_figure, percent_text,
    period_text, reference_change, security_fields, security_name,
};
use crate::cards::kpi_strip::{rows, tile_width};
use crate::cards::labels::{disclosures, labels};
use crate::cards::spec::{
    ChangeListSnapshot, EventTimelineSnapshot, FigureChipSnapshot, KpiSnapshot, MetricCompareProps,
    MetricCompareSnapshot, MissingReason, SecuritySummarySnapshot, ShareholdingSnapshot,
    ValuationSensitivitySnapshot, missing_reason,
};
use crate::core::format::{
    Comparison, Figure, NO_VALUE, format_change, format_difference, format_figure,
    format_percent_change_in,
};

/// The gap between tiles, list rows and a card's parts: the screen's `gap-2`.
const GAP: f64 = 8.0;
/// A tile's padding across and down: the screen's `px-3 py-2.5`.
const TILE_X: f64 = 12.0;
const TILE_Y: f64 = 10.0;
/// The gap between a tile's lines: the screen's `gap-1`.
const LINE_GAP: f64 = 4.0;
/// The narrowest compared-figure tile: the screen's `min-w-32`.
const MIN_TILE: f64 = 128.0;

/// One line of a tile, cut at the tile's width as the screen's `number_of_lines(1)`.
struct Line {
    text: String,
    style: Style,
    fill: String,
}

impl Line {
    fn new(text: impl Into<String>, style: Style, fill: &str) -> Self {
        Self {
            text: text.into(),
            style,
            fill: fill.to_owned(),
        }
    }
}

/// A tile on the muted surface: its lines top to bottom.
struct Tile(Vec<Line>);

impl Tile {
    fn height(&self) -> f64 {
        let lines: f64 = self.0.iter().map(|l| l.style.line()).sum();
        let gaps = self.0.len().saturating_sub(1) as f64 * LINE_GAP;
        TILE_Y * 2.0 + lines + gaps
    }

    fn draw(&self, doc: &mut Doc<'_>, x: f64, top: f64, width: f64, height: f64) {
        let surface = doc.ink.surface.clone();
        doc.rounded((x, top, width, height), 8.0, Some(&surface), None);
        let mut y = top + TILE_Y;
        for line in &self.0 {
            let h = line.style.line();
            doc.clipped_styled(
                x + TILE_X,
                y,
                width - TILE_X * 2.0,
                h,
                &line.text,
                Anchor::Start,
                &line.fill,
                line.style,
            );
            y += h + LINE_GAP;
        }
    }
}

/// `tiles` in rows of `chunks`, each row's tiles sharing the width equally, as the screen's `flex-1`; returns the
/// height drawn from `top`.
fn tile_rows(doc: &mut Doc<'_>, top: f64, tiles: &[Tile], chunks: &[(usize, usize)]) -> f64 {
    let mut y = top;
    for (index, &(start, end)) in chunks.iter().enumerate() {
        if index > 0 {
            y += GAP;
        }
        let row = &tiles[start..end];
        let count = row.len() as f64;
        let width = (doc.width - GAP * (count - 1.0)) / count;
        let height = row.iter().map(Tile::height).fold(0.0, f64::max);
        for (i, tile) in row.iter().enumerate() {
            tile.draw(doc, i as f64 * (width + GAP), y, width, height);
        }
        y += height;
    }
    y - top
}

/// The reason a blank figure is blank, as a muted line under it.
fn reason_line(ink: &Ink, reason: Option<MissingReason>, locale: Locale) -> Option<Line> {
    reason.map(|r| Line::new(disclosures(locale).missing(r), Style::CHROME, &ink.muted))
}

/// A figure's color: the foreground, or muted when it is blank, as the screen's `missing_value`.
fn figure_fill<'a>(ink: &'a Ink, text: &str) -> &'a str {
    if text == NO_VALUE {
        &ink.muted
    } else {
        &ink.foreground
    }
}

/// A rule under a list row: the screen's `border-b border-border`.
fn rule(doc: &mut Doc<'_>, y: f64) {
    let border = doc.ink.border.clone();
    let width = doc.width;
    doc.line((0.0, y), (width, y), &border, 1.0);
}

/// Headline figures in tiles, at most three to a row, fewer where a figure would be cut, each with its change and what it compares with.
pub(super) fn kpi_strip(
    s: &KpiSnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let items = non_empty(&s.items, "items")?;
    let unit = s.unit.unwrap_or_default();
    let words = labels(locale);
    let mut tiles = Vec::with_capacity(items.len());
    for (index, kpi) in items.iter().enumerate() {
        finite(kpi.value, "a figure")?;
        let measure = kpi.kind.measure(unit);
        let figure = format_figure(Figure::new(measure, kpi.value), locale.format());
        let mut lines = vec![
            Line::new(&*kpi.label, Style::CHROME, &ink.muted),
            Line::new(&figure, Style::HEADLINE, figure_fill(ink, &figure)),
        ];
        if figure == NO_VALUE {
            let at = index.to_string();
            let reason = missing_reason(s.missing_reasons.as_ref(), &["items", &at, "value"]);
            lines.extend(reason_line(ink, reason, locale));
        }
        if let Some(change) = &kpi.change {
            finite(change.value, "a change")?;
            let delta = format_change(measure, change.value, change.unit.into(), locale.format());
            lines.push(Line::new(
                &delta.text,
                Style::CHROME_MEDIUM,
                ink.direction(delta.direction),
            ));
            if let Some(vs) = change.vs.as_deref() {
                lines.push(Line::new(
                    (words.compared_with)(vs),
                    Style::CHROME,
                    &ink.muted,
                ));
            }
        }
        tiles.push(Tile(lines));
    }
    let mut doc = Doc::new(ink, width);
    let mut top = 0.0;
    if let Some(currency) = s.currency.as_deref() {
        top += doc.caption(0.0, currency) + GAP;
    }
    let fit = ((width + GAP) / (tile_width(s, locale) + GAP)).max(1.0) as usize;
    let chunks: Vec<(usize, usize)> = rows(tiles.len())
        .into_iter()
        .flat_map(|(start, end)| {
            let starts = (start..end).step_by(fit);
            starts.map(move |at| (at, (at + fit).min(end)))
        })
        .collect();
    top += tile_rows(&mut doc, top, &tiles, &chunks);
    Ok(doc.finish(top, label))
}

/// The tiles of the metrics the props pick: the current figure, the previous one and the change between them.
pub(super) fn metric_compare(
    p: &MetricCompareProps,
    s: &MetricCompareSnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let words = labels(locale);
    let picked: Vec<_> = p
        .metrics
        .iter()
        .filter_map(|id| s.metrics.iter().find(|m| &m.id == id))
        .collect();
    non_empty(&picked, "the picked metrics")?;
    let period = s.previous.as_ref().map_or_else(
        || words.columns.previous.to_owned(),
        |p| period_text(p, locale),
    );
    let mut tiles = Vec::with_capacity(picked.len());
    for metric in picked {
        let values = s.values.0.get(&*metric.id);
        let current = finite(values.and_then(|v| v.current), "a current figure")?;
        let before = finite(values.and_then(|v| v.previous), "a previous figure")?;
        let measure = metric_figure(metric.kind, Some(s.unit), None).measure;
        let change = format_difference(Comparison::new(measure, current, before), locale.format());
        let figure = format_figure(
            metric_figure(metric.kind, Some(s.unit), current),
            locale.format(),
        );
        let earlier = format_figure(
            metric_figure(metric.kind, Some(s.unit), before),
            locale.format(),
        );
        let reason = |text: &str, member: &str| {
            (text == NO_VALUE)
                .then(|| {
                    missing_reason(s.missing_reasons.as_ref(), &["values", &metric.id, member])
                })
                .flatten()
        };
        let mut lines = vec![
            Line::new(&*metric.label, Style::CHROME, &ink.muted),
            Line::new(&figure, Style::FIGURE, figure_fill(ink, &figure)),
        ];
        lines.extend(reason_line(ink, reason(&figure, "current"), locale));
        lines.push(Line::new(
            (words.labelled)(&period, &earlier),
            Style::CHROME,
            &ink.muted,
        ));
        lines.extend(reason_line(ink, reason(&earlier, "previous"), locale));
        lines.push(Line::new(
            &change.text,
            Style::CHROME,
            ink.direction(change.direction),
        ));
        tiles.push(Tile(lines));
    }
    let heading = [
        Some(words.reports.get(s.report_kind).to_owned()),
        Some(period_text(&s.current, locale)),
        s.previous.as_ref().map(|p| period_text(p, locale)),
        Some(s.currency.to_string()),
    ]
    .into_iter()
    .flatten()
    .filter(|t| !t.is_empty())
    .collect::<Vec<_>>()
    .join(" · ");
    // The screen wraps tiles no narrower than `min-w-32`; each row's tiles then share its width.
    let per_row = (((width + GAP) / (MIN_TILE + GAP)).floor() as usize).clamp(1, tiles.len());
    let chunks: Vec<(usize, usize)> = (0..tiles.len())
        .step_by(per_row)
        .map(|start| (start, (start + per_row).min(tiles.len())))
        .collect();
    let mut doc = Doc::new(ink, width);
    let mut top = doc.caption(0.0, &heading) + GAP;
    top += tile_rows(&mut doc, top, &tiles, &chunks);
    Ok(doc.finish(top, label))
}

/// The columns right of a holder's name: the screen's `w-16` bar, `w-16` percent and `w-20` shares, `gap-3` apart.
const BAR: f64 = 64.0;
const PERCENT: f64 = 64.0;
const SHARES: f64 = 80.0;
const COLUMN_GAP: f64 = 12.0;

/// The largest holders under the totals: each name with its filing date, a bar of its percent, the percent and the
/// shares; the other holders last, in the muted color.
pub(super) fn shareholding(
    s: &ShareholdingSnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let words = labels(locale);
    let mut summary = vec![(words.labelled)(
        words.total_holders,
        &count_text(Some(s.total_holders as f64), locale),
    )];
    if let Some(issued) = s.issued_shares {
        summary.push((words.labelled)(
            words.issued_shares,
            &count_text(Some(issued as f64), locale),
        ));
    }
    if let Some(free) = finite(s.free_float_percent, "the free float")? {
        summary.push((words.labelled)(
            words.free_float,
            &percent_text(Some(free), locale),
        ));
    }
    struct Holding {
        name: String,
        note: Option<String>,
        percent: f64,
        shares: Option<u64>,
        fill: String,
    }
    let mut holdings = Vec::with_capacity(s.holders.len() + 1);
    for h in &s.holders {
        holdings.push(Holding {
            name: h.name.to_string(),
            note: h.as_of.as_deref().map(words.cell_as_of),
            percent: finite(Some(h.held_percent), "a holding")?.unwrap_or_default(),
            shares: Some(h.held_shares),
            fill: ink.series(2).to_owned(),
        });
    }
    if let Some(percent) = finite(s.other_percent, "the other holders' percent")? {
        holdings.push(Holding {
            name: words.other_holders.into(),
            note: None,
            percent,
            shares: None,
            fill: ink.muted.clone(),
        });
    }
    let mut doc = Doc::new(ink, width);
    let mut top = doc.caption(0.0, &summary.join(" · ")) + GAP;
    let shares_x = width - SHARES;
    let percent_x = shares_x - COLUMN_GAP - PERCENT;
    let bar_x = percent_x - COLUMN_GAP - BAR;
    let name_width = (bar_x - COLUMN_GAP).max(0.0);
    let (foreground, muted, surface) = (
        ink.foreground.clone(),
        ink.muted.clone(),
        ink.surface.clone(),
    );
    for (index, h) in holdings.iter().enumerate() {
        if index > 0 {
            top += LINE_GAP;
        }
        let name_h = Style::BODY.line();
        let content = name_h + h.note.as_ref().map_or(0.0, |_| Style::CHROME.line());
        doc.clipped_styled(
            0.0,
            top,
            name_width,
            name_h,
            &h.name,
            Anchor::Start,
            &foreground,
            Style::BODY,
        );
        if let Some(note) = &h.note {
            doc.clipped_styled(
                0.0,
                top + name_h,
                name_width,
                Style::CHROME.line(),
                note,
                Anchor::Start,
                &muted,
                Style::CHROME,
            );
        }
        let middle = top + content / 2.0;
        doc.rounded((bar_x, middle - 3.0, BAR, 6.0), 3.0, Some(&surface), None);
        let filled = BAR * h.percent.clamp(0.0, 100.0) / 100.0;
        if filled > 0.0 {
            doc.rounded((bar_x, middle - 3.0, filled, 6.0), 3.0, Some(&h.fill), None);
        }
        doc.styled_text(
            percent_x + PERCENT,
            middle + Style::BODY.size * 0.35,
            &percent_text(Some(h.percent), locale),
            Anchor::End,
            &foreground,
            Style::BODY,
        );
        if let Some(shares) = h.shares {
            doc.text(
                width,
                middle + FONT * 0.35,
                &count_text(Some(shares as f64), locale),
                Anchor::End,
                &muted,
            );
        }
        top += content + LINE_GAP;
        rule(&mut doc, top);
    }
    // Totals alone when the tool listed no holders, as the screen.
    let height = if holdings.is_empty() {
        top - GAP
    } else {
        top + 1.0
    };
    Ok(doc.finish(height, label))
}

/// The sparkline's slot, the screen's `w-20 h-6`, and the change's column, its `w-24`.
const SPARK_W: f64 = 80.0;
const SPARK_H: f64 = 24.0;
const CHANGE_W: f64 = 96.0;

/// Movers by code and name, each with a sparkline of its path, its percent change and its note.
pub(super) fn change_list(
    s: &ChangeListSnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let items = non_empty(&s.items, "items")?;
    let mut doc = Doc::new(ink, width);
    let (foreground, muted) = (ink.foreground.clone(), ink.muted.clone());
    let change_x = width - CHANGE_W;
    let spark_x = change_x - COLUMN_GAP - SPARK_W;
    let name_width = (spark_x - COLUMN_GAP).max(0.0);
    let mut top = 0.0;
    for (index, entry) in items.iter().enumerate() {
        if index > 0 {
            top += GAP;
        }
        finite(entry.change_percent, "a change")?;
        for v in &entry.series {
            finite(Some(*v), "a level")?;
        }
        let head = (Style::BODY_MEDIUM.line() + Style::CHROME.line()).max(SPARK_H);
        let (code_h, name_h) = (Style::BODY_MEDIUM.line(), Style::CHROME.line());
        let names_top = top + (head - code_h - name_h) / 2.0;
        doc.clipped_styled(
            0.0,
            names_top,
            name_width,
            code_h,
            &entry.code,
            Anchor::Start,
            &foreground,
            Style::BODY_MEDIUM,
        );
        doc.clipped_styled(
            0.0,
            names_top + code_h,
            name_width,
            name_h,
            &entry.name,
            Anchor::Start,
            &muted,
            Style::CHROME,
        );
        if entry.series.len() > 1 {
            let low = entry.series.iter().copied().fold(f64::INFINITY, f64::min);
            let high = entry
                .series
                .iter()
                .copied()
                .fold(f64::NEG_INFINITY, f64::max);
            let span = high - low;
            let spark_top = top + (head - SPARK_H) / 2.0;
            let last = (entry.series.len() - 1) as f64;
            let points: Vec<(f64, f64)> = entry
                .series
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let y = if span == 0.0 {
                        SPARK_H / 2.0
                    } else {
                        SPARK_H - 1.0 - (v - low) / span * (SPARK_H - 2.0)
                    };
                    (spark_x + i as f64 / last * SPARK_W, spark_top + y)
                })
                .collect();
            doc.polyline(&points, ink.series(0), 1.5, false);
        }
        let change = format_percent_change_in(entry.change_percent, locale.format());
        doc.styled_text(
            width,
            top + head / 2.0 + Style::BODY.size * 0.35,
            &change.text,
            Anchor::End,
            ink.direction(change.direction),
            Style::BODY,
        );
        top += head;
        for line in wrap(&entry.note, width, FONT)
            .iter()
            .filter(|l| !l.is_empty())
        {
            top += 2.0;
            doc.text(
                0.0,
                Style::CHROME.baseline(top),
                line,
                Anchor::Start,
                &muted,
            );
            top += Style::CHROME.line();
        }
        top += GAP;
        rule(&mut doc, top);
    }
    Ok(doc.finish(top + 1.0, label))
}

/// Every corporate event as the tool ordered them: its date and kind, its title, its terms and its link written out.
pub(super) fn event_timeline(
    s: &EventTimelineSnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let events = non_empty(&s.events, "events")?;
    let words = labels(locale);
    let mut doc = Doc::new(ink, width);
    let (foreground, muted, surface) = (
        ink.foreground.clone(),
        ink.muted.clone(),
        ink.surface.clone(),
    );
    let mut top = 0.0;
    for (index, event) in events.iter().enumerate() {
        if index > 0 {
            top += GAP;
        }
        // The date, then the kind in a neutral badge: the screen's `px-2 py-0.5 rounded-md`.
        let row = Style::CHROME.line() + 4.0;
        let baseline = top + row / 2.0 + FONT * 0.35;
        doc.styled_text(
            0.0,
            baseline,
            &event.date,
            Anchor::Start,
            &muted,
            Style::CHROME,
        );
        let kind = words.events.get(event.r#type);
        let badge_x = text_width(&event.date, FONT) + 8.0;
        let badge_w = text_width(kind, FONT) + 16.0;
        doc.rounded((badge_x, top, badge_w, row), 6.0, Some(&surface), None);
        doc.styled_text(
            badge_x + 8.0,
            baseline,
            kind,
            Anchor::Start,
            &foreground,
            Style::CHROME_MEDIUM,
        );
        top += row;
        let paragraph = |doc: &mut Doc<'_>, top: &mut f64, text: &str, style: Style, fill: &str| {
            for line in wrap(text, width, style.size) {
                *top += LINE_GAP / 2.0;
                doc.styled_text(0.0, style.baseline(*top), &line, Anchor::Start, fill, style);
                *top += style.line();
            }
        };
        paragraph(
            &mut doc,
            &mut top,
            &event.title,
            Style::BODY_MEDIUM,
            &foreground,
        );
        if let Some(terms) = event.terms.as_deref() {
            paragraph(&mut doc, &mut top, terms, Style::CHROME, &muted);
        }
        if let Some(link) = &event.link {
            paragraph(&mut doc, &mut top, &link.label, Style::CHROME, &foreground);
            let h = Style::CHROME.line();
            doc.clipped_styled(
                0.0,
                top,
                width,
                h,
                &link.url,
                Anchor::Start,
                &muted,
                Style::CHROME,
            );
            top += h;
        }
        top += GAP;
        rule(&mut doc, top);
    }
    Ok(doc.finish(top + 1.0, label))
}

/// The row assumption's column, the screen's `w-20`; a grid row's height, its `py-0.5` around a `text-xs` line.
const AXIS_W: f64 = 80.0;
const CELL_H: f64 = 20.0;

/// The two-way grid: the row assumption down, the column assumption across, each cell above or below the reference in
/// the convention's color and the base case boxed and bold.
pub(super) fn valuation_sensitivity(
    s: &ValuationSensitivitySnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let columns = non_empty(&s.columns.values, "columns")?;
    let row_values = non_empty(&s.rows.values, "rows")?;
    for v in columns.iter().chain(row_values) {
        finite(Some(*v), "an assumption")?;
    }
    for row in &s.values {
        for v in row {
            finite(*v, "a valuation")?;
        }
    }
    let words = labels(locale);
    let title = [
        Some(s.metric.label.to_string()),
        s.currency.as_ref().map(ToString::to_string),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let heading = match &s.reference {
        Some(r) => format!(
            "{title} · {}",
            (words.labelled)(&r.label, &cell_text(s, Some(r.value), locale))
        ),
        None => title,
    };
    let mut doc = Doc::new(ink, width);
    let (foreground, muted, surface) = (
        ink.foreground.clone(),
        ink.muted.clone(),
        ink.surface.clone(),
    );
    let mut top = doc.caption(0.0, &heading) + GAP;
    let h = Style::CHROME.line();
    doc.clipped_styled(
        0.0,
        top,
        AXIS_W,
        h,
        &s.rows.label,
        Anchor::Start,
        &muted,
        Style::CHROME,
    );
    doc.clipped_styled(
        AXIS_W + 4.0,
        top,
        width - AXIS_W - 4.0,
        h,
        &s.columns.label,
        Anchor::Middle,
        &muted,
        Style::CHROME,
    );
    top += h + GAP;
    // Equal cells right of the row axis, `gap-1` apart; each cell's text sits `px-1` inside it.
    let count = columns.len() as f64;
    let cell_w = (width - AXIS_W - 4.0 * count) / count;
    let cell_x = |column: usize| AXIS_W + 4.0 + column as f64 * (cell_w + 4.0);
    for (column, value) in columns.iter().enumerate() {
        doc.clipped_styled(
            cell_x(column),
            top,
            cell_w - 4.0,
            h,
            &axis_text(&s.columns, *value, locale),
            Anchor::End,
            &muted,
            Style::CHROME_MEDIUM,
        );
    }
    top += h + 4.0;
    rule(&mut doc, top);
    top += 2.0;
    let mut reasons: Vec<MissingReason> = Vec::new();
    for (row, row_value) in row_values.iter().enumerate() {
        doc.clipped_styled(
            0.0,
            top,
            AXIS_W,
            CELL_H,
            &axis_text(&s.rows, *row_value, locale),
            Anchor::Start,
            &muted,
            Style::CHROME_MEDIUM,
        );
        for column in 0..columns.len() {
            let value = s
                .values
                .get(row)
                .and_then(|r| r.get(column))
                .copied()
                .flatten();
            let shown = cell_text(s, value, locale);
            let base = is_base_cell(s, row, column);
            if base {
                doc.rounded(
                    (cell_x(column), top, cell_w, CELL_H),
                    2.0,
                    Some(&surface),
                    Some(&foreground),
                );
            }
            let fill = reference_change(value, s.reference.as_ref())
                .and_then(|c| c.direction)
                .map_or(figure_fill(ink, &shown), |d| ink.direction(Some(d)));
            let style = if base {
                Style {
                    size: FONT,
                    weight: 600,
                }
            } else {
                Style::CHROME
            };
            doc.clipped_styled(
                cell_x(column),
                top,
                cell_w - 4.0,
                CELL_H,
                &shown,
                Anchor::End,
                fill,
                style,
            );
            if shown == NO_VALUE {
                let (r, c) = (row.to_string(), column.to_string());
                if let Some(reason) =
                    missing_reason(s.missing_reasons.as_ref(), &["values", &r, &c])
                    && !reasons.contains(&reason)
                {
                    reasons.push(reason);
                }
            }
        }
        top += CELL_H + 2.0;
    }
    // Paper has no cue to press: the reasons for the blank cells follow the grid.
    for reason in reasons {
        top += 2.0;
        let line = (words.labelled)(locale.no_value(), disclosures(locale).missing(reason));
        doc.text(0.0, Doc::baseline(top), &line, Anchor::Start, &muted);
        top += ROW;
    }
    Ok(doc.finish(top, label))
}

/// A figure chip's padding across and down, with one row between: the screen's `h-9 px-3`.
const CHIP_X: f64 = 12.0;
const CHIP_Y: f64 = 10.0;
/// `text-sm font-semibold`: the chip's figure.
const CHIP_VALUE: Style = Style {
    size: 13.0,
    weight: 600,
};
/// The least room the label keeps beside the figure before it takes a row of its own.
const CHIP_LABEL: f64 = 48.0;

/// One figure in its outlined chip: what it is of, its value, its move and its time, on one row when the paper is
/// wide enough. The value, the move and the date are never cut, since a cut figure reads as another number: they
/// wrap whole onto a next row. The label takes the room they leave, cut at its edge as the screen's `shrink`, or a row
/// of its own above them when that room is too narrow to read.
pub(super) fn figure_chip(
    s: &FigureChipSnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    finite(Some(s.value), "the figure")?;
    if let Some(change) = &s.change {
        finite(Some(change.value), "a change")?;
    }
    let figure = figure_text(s, locale);
    let mut parts = vec![Line::new(&figure.value, CHIP_VALUE, &ink.foreground)];
    if let Some(delta) = &figure.change {
        let fill = ink.direction(delta.direction);
        parts.push(Line::new(&delta.text, Style::CHROME_MEDIUM, fill));
    }
    parts.push(Line::new(&figure.as_of, Style::CHROME, &ink.muted));
    let inner = width - CHIP_X * 2.0;
    let wide = |part: &Line| text_width(&part.text, part.style.size);
    // Rows of whole parts, each part where the last row still has room for it.
    let mut lines: Vec<(f64, Vec<Line>)> = Vec::new();
    for part in parts {
        let w = wide(&part);
        match lines.last_mut() {
            Some((used, row)) if *used + GAP + w <= inner => {
                *used += GAP + w;
                row.push(part);
            }
            _ => lines.push((w, vec![part])),
        }
    }
    let name = Line::new(&*s.label, Style::BODY, &ink.muted);
    let room = inner - lines[0].0 - GAP;
    let beside = room >= CHIP_LABEL.min(wide(&name));
    let name_width = if beside {
        wide(&name).min(room)
    } else {
        wide(&name).min(inner)
    };
    let (lead, first) = if beside {
        (name_width + GAP, 0)
    } else {
        (0.0, 1)
    };
    let across = lines
        .iter()
        .skip(1)
        .map(|l| l.0)
        .fold(lines[0].0 + lead, f64::max);
    let across = if beside {
        across
    } else {
        across.max(name_width)
    };
    let (chip, height) = (
        across + CHIP_X * 2.0,
        CHIP_Y * 2.0 + (lines.len() + first) as f64 * ROW,
    );
    let mut doc = Doc::new(ink, width);
    let border = ink.border.clone();
    doc.rounded(
        (0.5, 0.5, chip - 1.0, height - 1.0),
        8.0,
        None,
        Some(&border),
    );
    let draw = |doc: &mut Doc, x: f64, row: usize, w: f64, part: &Line| {
        let top = CHIP_Y + row as f64 * ROW;
        doc.clipped_styled(
            x,
            top,
            w,
            ROW,
            &part.text,
            Anchor::Start,
            &part.fill,
            part.style,
        );
    };
    draw(&mut doc, CHIP_X, 0, name_width, &name);
    for (i, (_, row)) in lines.iter().enumerate() {
        let mut x = CHIP_X + if i == 0 { lead } else { 0.0 };
        for part in row {
            // `text_width` only estimates a glyph run, so a box of exactly that width can cut a figure's last glyph:
            // each figure's box runs to the row's edge instead, and only the label is cut.
            draw(&mut doc, x, i + first, CHIP_X + inner - x, part);
            x += wide(part) + GAP;
        }
    }
    Ok(doc.finish(height, label))
}

/// A security's profile: its name in the reader's language, wrapped and never cut, over tiles of its symbol, exchange,
/// market and currency, four to a row where each keeps the screen's `min-w-32`, else two.
pub(super) fn security_summary(
    s: &SecuritySummarySnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let mut doc = Doc::new(ink, width);
    let foreground = ink.foreground.clone();
    let mut top = 0.0;
    for line in wrap(security_name(&s.names, locale), width, Style::FIGURE.size) {
        doc.styled_text(
            0.0,
            Style::FIGURE.baseline(top),
            &line,
            Anchor::Start,
            &foreground,
            Style::FIGURE,
        );
        top += Style::FIGURE.line();
    }
    let tiles: Vec<Tile> = security_fields(s, locale)
        .into_iter()
        .map(|(name, value)| {
            Tile(vec![
                Line::new(name, Style::CHROME, &ink.muted),
                Line::new(value, Style::BODY_MEDIUM, &ink.foreground),
            ])
        })
        .collect();
    let chunks = if width >= MIN_TILE * 4.0 + GAP * 3.0 {
        vec![(0, 4)]
    } else {
        vec![(0, 2), (2, 4)]
    };
    top += GAP;
    top += tile_rows(&mut doc, top, &tiles, &chunks);
    Ok(doc.finish(top, label))
}
