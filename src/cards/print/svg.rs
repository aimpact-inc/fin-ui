//! The SVG writer the print charts share: escaped text, finite coordinates, the legend and the value axis.

use std::fmt::Write;

use super::{ChartSvgError, Ink, WebFrame};
use crate::core::layout::{LinearScale, nice_linear_ticks, text_em};

/// Chrome text size: the screen's `text-xs` at print scale.
pub(super) const FONT: f64 = 11.0;
/// A row of chrome text (a caption, a legend row, a heading).
pub(super) const ROW: f64 = 16.0;
/// The gap between the header rows and the plot: the screen's `gap-2`.
pub(super) const GAP: f64 = 8.0;
/// Room under a plot for its dates or names: the screen's `mb-6`.
pub(super) const BELOW: f64 = 22.0;
/// The narrowest value axis: the screen's `mr-14`.
const MIN_AXIS: f64 = 56.0;
/// Space between the plot edge and a value label.
const AXIS_PAD: f64 = 6.0;
/// The benchmark's dash, as the screen's: 4 on, 3 off.
const DASH: &str = "4 3";

/// `text` safe as SVG character data or as a double- or single-quoted attribute value.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// A coordinate to two decimals, never `-0`. Inputs are validated finite before layout.
pub(super) fn n(v: f64) -> String {
    debug_assert!(v.is_finite(), "non-finite coordinate");
    let r = (v * 100.0).round() / 100.0;
    if r == 0.0 || !r.is_finite() {
        "0".to_owned()
    } else {
        format!("{r}")
    }
}

/// [`text_em`]'s estimate of `text`'s width at `size`. Print has no font metrics, so this decides room for labels and
/// legend wrapping only.
pub(super) fn text_width(text: &str, size: f64) -> f64 {
    text_em(text) * size
}

/// Where a text's `x` is.
#[derive(Clone, Copy)]
pub(super) enum Anchor {
    Start,
    Middle,
    End,
}

impl Anchor {
    const fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Middle => "middle",
            Self::End => "end",
        }
    }
}

/// An SVG body being written, in the palette's escaped colors.
pub(super) struct Doc<'a> {
    pub(super) ink: &'a Ink,
    pub(super) width: f64,
    body: String,
}

impl<'a> Doc<'a> {
    pub(super) fn new(ink: &'a Ink, width: f64) -> Self {
        Self {
            ink,
            width,
            body: String::new(),
        }
    }

    pub(super) fn line(&mut self, from: (f64, f64), to: (f64, f64), stroke: &str, width: f64) {
        let _ = write!(
            self.body,
            r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{stroke}" stroke-width="{}"/>"#,
            n(from.0),
            n(from.1),
            n(to.0),
            n(to.1),
            n(width)
        );
    }

    pub(super) fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, fill: &str, opacity: f64) {
        let _ = write!(
            self.body,
            r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{fill}""#,
            n(x),
            n(y),
            n(w.max(0.0)),
            n(h.max(0.0))
        );
        if opacity < 1.0 {
            let _ = write!(self.body, r#" fill-opacity="{}""#, n(opacity));
        }
        self.body.push_str("/>");
    }

    /// A shape filled along the path data `d`, at `opacity`.
    pub(super) fn path(&mut self, d: &str, fill: &str, opacity: f64) {
        let _ = write!(self.body, r#"<path d="{d}" fill="{fill}""#);
        if opacity < 1.0 {
            let _ = write!(self.body, r#" fill-opacity="{}""#, n(opacity));
        }
        self.body.push_str("/>");
    }

    /// A filled dot of radius `r` at each of `points`, as one path.
    pub(super) fn dots(&mut self, points: &[(f64, f64)], fill: &str, r: f64) {
        if points.is_empty() {
            return;
        }
        let mut d = String::new();
        for &(x, y) in points {
            let _ = write!(
                d,
                "M{} {}a{r} {r} 0 1 0 {d2} 0a{r} {r} 0 1 0 -{d2} 0",
                n(x - r),
                n(y),
                r = n(r),
                d2 = n(2.0 * r)
            );
        }
        self.path(&d, fill, 1.0);
    }

    /// A rectangle outlined in `stroke`, 1 pt wide, inside its bounds.
    pub(super) fn outline(&mut self, x: f64, y: f64, w: f64, h: f64, stroke: &str) {
        let _ = write!(
            self.body,
            r#"<rect x="{}" y="{}" width="{}" height="{}" fill="none" stroke="{stroke}" stroke-width="1"/>"#,
            n(x + 0.5),
            n(y + 0.5),
            n((w - 1.0).max(0.0)),
            n((h - 1.0).max(0.0))
        );
    }

    /// Starts a viewport that cuts what follows at the rectangle's edges, its coordinates kept as they are. A nested
    /// viewport needs no `id`, so several charts can share a page. [`Self::end_clip`] closes it.
    pub(super) fn begin_clip(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let (x, y, w, h) = (n(x), n(y), n(w.max(0.0)), n(h.max(0.0)));
        let _ = write!(
            self.body,
            r#"<svg x="{x}" y="{y}" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}" overflow="hidden">"#
        );
    }

    /// Closes [`Self::begin_clip`].
    pub(super) fn end_clip(&mut self) {
        self.body.push_str("</svg>");
    }

    /// A polyline through `points`; one point is a dot, as the screen's gapped line draws it.
    pub(super) fn polyline(
        &mut self,
        points: &[(f64, f64)],
        stroke: &str,
        width: f64,
        dashed: bool,
    ) {
        match points {
            [] => {}
            [(x, y)] => {
                let _ = write!(
                    self.body,
                    r#"<circle cx="{}" cy="{}" r="{}" fill="{stroke}"/>"#,
                    n(*x),
                    n(*y),
                    n(width * 1.5)
                );
            }
            _ => {
                let d: Vec<String> = points
                    .iter()
                    .enumerate()
                    .map(|(i, (x, y))| {
                        format!("{}{} {}", if i == 0 { 'M' } else { 'L' }, n(*x), n(*y))
                    })
                    .collect();
                let _ = write!(
                    self.body,
                    r#"<path d="{}" fill="none" stroke="{stroke}" stroke-width="{}" stroke-linejoin="round""#,
                    d.join(""),
                    n(width)
                );
                if dashed {
                    let _ = write!(self.body, r#" stroke-dasharray="{DASH}""#);
                }
                self.body.push_str("/>");
            }
        }
    }

    /// `content` at `(x, y)` (its baseline), escaped; blank text writes nothing.
    pub(super) fn text(&mut self, x: f64, y: f64, content: &str, anchor: Anchor, fill: &str) {
        self.text_weighted(x, y, content, anchor, fill, false);
    }

    pub(super) fn text_weighted(
        &mut self,
        x: f64,
        y: f64,
        content: &str,
        anchor: Anchor,
        fill: &str,
        medium: bool,
    ) {
        if content.is_empty() {
            return;
        }
        let _ = write!(
            self.body,
            r#"<text x="{}" y="{}" text-anchor="{}" fill="{fill}""#,
            n(x),
            n(y),
            anchor.name()
        );
        if medium {
            self.body.push_str(r#" font-weight="500""#);
        }
        let _ = write!(self.body, ">{}</text>", escape(content));
    }

    /// `content` at `(x, y)` in `style`'s size and weight; blank text writes nothing.
    pub(super) fn styled_text(
        &mut self,
        x: f64,
        y: f64,
        content: &str,
        anchor: Anchor,
        fill: &str,
        style: Style,
    ) {
        if content.is_empty() {
            return;
        }
        let _ = write!(
            self.body,
            r#"<text x="{}" y="{}" text-anchor="{}" fill="{fill}""#,
            n(x),
            n(y),
            anchor.name()
        );
        if style.size != FONT {
            let _ = write!(self.body, r#" font-size="{}""#, n(style.size));
        }
        if style.weight != 400 {
            let _ = write!(self.body, r#" font-weight="{}""#, style.weight);
        }
        let _ = write!(self.body, ">{}</text>", escape(content));
    }

    /// `content` cut at `width`: a nested viewport clips it, so no `id` can collide when several charts share a page.
    pub(super) fn clipped_text(
        &mut self,
        x: f64,
        top: f64,
        width: f64,
        height: f64,
        content: &str,
        fill: &str,
    ) {
        self.clipped_styled(
            x,
            top,
            width,
            height,
            content,
            Anchor::Start,
            fill,
            Style::CHROME,
        );
    }

    /// `content` in `style`, vertically centred in a `width` × `height` box at `(x, top)` and cut at its edges.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn clipped_styled(
        &mut self,
        x: f64,
        top: f64,
        width: f64,
        height: f64,
        content: &str,
        anchor: Anchor,
        fill: &str,
        style: Style,
    ) {
        if content.is_empty() || width <= 0.0 {
            return;
        }
        let _ = write!(
            self.body,
            r#"<svg x="{}" y="{}" width="{}" height="{}">"#,
            n(x),
            n(top),
            n(width),
            n(height)
        );
        let at = match anchor {
            Anchor::Start => 0.0,
            Anchor::Middle => width / 2.0,
            Anchor::End => width,
        };
        self.styled_text(
            at,
            height / 2.0 + style.size * 0.35,
            content,
            anchor,
            fill,
            style,
        );
        self.body.push_str("</svg>");
    }

    /// A rectangle with corners of radius `radius`, filled with `fill` and, when given, outlined in `stroke`.
    pub(super) fn rounded(
        &mut self,
        (x, y, w, h): (f64, f64, f64, f64),
        radius: f64,
        fill: Option<&str>,
        stroke: Option<&str>,
    ) {
        let _ = write!(
            self.body,
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}""#,
            n(x),
            n(y),
            n(w.max(0.0)),
            n(h.max(0.0)),
            n(radius),
            fill.unwrap_or("none")
        );
        if let Some(stroke) = stroke {
            let _ = write!(self.body, r#" stroke="{stroke}" stroke-width="1""#);
        }
        self.body.push_str("/>");
    }

    /// A text row's baseline for a row whose top is `top`.
    pub(super) const fn baseline(top: f64) -> f64 {
        top + ROW / 2.0 + FONT * 0.35
    }

    /// The legend from `top`, wrapped at the document width; returns its height.
    pub(super) fn legend(&mut self, top: f64, entries: &[LegendEntry]) -> f64 {
        const SWATCH: f64 = 12.0;
        let mut x = 0.0;
        let mut row = 0.0;
        for e in entries {
            let delta_w = e
                .delta
                .as_ref()
                .map_or(0.0, |(t, _)| 4.0 + text_width(t, FONT));
            let w = SWATCH + 4.0 + text_width(&e.label, FONT) + delta_w;
            if x > 0.0 && x + w > self.width {
                x = 0.0;
                row += ROW;
            }
            let mid = top + row + ROW / 2.0;
            let swatch: Vec<(f64, f64)> = vec![(x, mid), (x + SWATCH, mid)];
            self.polyline(&swatch, &e.color, 2.0, e.dashed);
            let baseline = Self::baseline(top + row);
            let label_x = x + SWATCH + 4.0;
            // The change follows its name in the same text, so the reader's font spaces them, not the estimate.
            let _ = write!(
                self.body,
                r#"<text x="{}" y="{}" fill="{}">{}"#,
                n(label_x),
                n(baseline),
                self.ink.muted,
                escape(&e.label)
            );
            if let Some((t, color)) = &e.delta {
                let _ = write!(
                    self.body,
                    r#"<tspan dx="4" fill="{color}">{}</tspan>"#,
                    escape(t)
                );
            }
            self.body.push_str("</text>");
            x += w + 12.0;
        }
        if entries.is_empty() { 0.0 } else { row + ROW }
    }

    /// A muted caption row at `top`; returns its height.
    pub(super) fn caption(&mut self, top: f64, content: &str) -> f64 {
        let muted = self.ink.muted.clone();
        self.text(0.0, Self::baseline(top), content, Anchor::Start, &muted);
        ROW
    }

    /// Grid lines across `[x0, x1]` at each tick, and each tick's label right of the plot.
    pub(super) fn value_axis(
        &mut self,
        axis: &ValueAxis,
        scale: &LinearScale,
        x0: f64,
        x1: f64,
    ) -> Result<(), ChartSvgError> {
        let (border, muted) = (self.ink.border.clone(), self.ink.muted.clone());
        for (tick, label) in axis.ticks.iter().zip(&axis.labels) {
            let y = scale.map(*tick)?;
            self.line((x0, y), (x1, y), &border, 1.0);
            self.text(x1 + AXIS_PAD, y + FONT * 0.35, label, Anchor::Start, &muted);
        }
        Ok(())
    }

    /// A horizontal zero line, when zero lies in the scale's domain.
    pub(super) fn zero_line(
        &mut self,
        scale: &LinearScale,
        x0: f64,
        x1: f64,
    ) -> Result<(), ChartSvgError> {
        let (lo, hi) = scale.domain();
        if lo.min(hi) <= 0.0 && lo.max(hi) >= 0.0 {
            let y = scale.map(0.0)?;
            let muted = self.ink.muted.clone();
            self.line((x0, y), (x1, y), &muted, 1.0);
        }
        Ok(())
    }

    /// The first date under the plot's left edge and the last under its right edge, as the screen's date axis.
    pub(super) fn date_axis(&mut self, first: &str, last: Option<&str>, x0: f64, x1: f64, y: f64) {
        let muted = self.ink.muted.clone();
        let baseline = y + 14.0;
        self.text(x0, baseline, first, Anchor::Start, &muted);
        if let Some(last) = last {
            self.text(x1, baseline, last, Anchor::End, &muted);
        }
    }

    /// The finished, self-contained document: the body drawn down to `height`, then the snapshot's source line when
    /// it names one. A web-sourced view's mark stands over the body and its pages under it.
    pub(super) fn finish(mut self, mut height: f64, label: &str) -> String {
        if let Some(frame) = &self.ink.web {
            height = self.web_frame(frame, height);
        }
        if let Some(source) = self.ink.source.as_deref() {
            let (top, width, muted) = (height + GAP, self.width, self.ink.muted.clone());
            self.clipped_text(0.0, top, width, ROW, source, &muted);
            height = top + ROW;
        }
        let (w, h) = (n(self.width), n(height));
        let label = escape(label);
        let mut out = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" aria-label="{label}" font-family="{}" font-size="{}" style="font-variant-numeric:tabular-nums">"#,
            self.ink.font_family,
            n(FONT)
        );
        if !label.is_empty() {
            let _ = write!(out, "<title>{label}</title>");
        }
        if let Some(bg) = &self.ink.background {
            let _ = write!(out, r#"<rect width="{w}" height="{h}" fill="{bg}"/>"#);
        }
        out.push_str(&self.body);
        out.push_str("</svg>");
        out
    }

    /// Puts `frame` around the body drawn down to `height`; returns the new height.
    fn web_frame(&mut self, frame: &WebFrame, height: f64) -> f64 {
        const PAD: f64 = 6.0;
        let (foreground, muted) = (self.ink.foreground.clone(), self.ink.muted.clone());
        let drawing = std::mem::take(&mut self.body);
        let (style, row) = (Style::CHROME_MEDIUM, ROW + 4.0);
        // The box is the mark's estimated width with room to spare: print has no font metrics.
        let mark = (text_width(frame.mark, style.size) * 1.08 + PAD * 2.0).min(self.width);
        self.rounded((0.5, 0.5, mark, row), 6.0, None, Some(&foreground));
        let at = row / 2.0 + style.size * 0.35 + 0.5;
        self.styled_text(PAD, at, frame.mark, Anchor::Start, &foreground, style);
        let beside = mark + GAP;
        let fits = text_width(&frame.facts, FONT) <= self.width - beside;
        let mut top = row + 1.0;
        if fits {
            self.styled_text(
                beside,
                at,
                &frame.facts,
                Anchor::Start,
                &muted,
                Style::CHROME,
            );
        } else {
            top += self.paragraph(top + GAP / 2.0, &frame.facts, &muted) + GAP / 2.0;
        }
        top += GAP;
        let _ = write!(
            self.body,
            r#"<g transform="translate(0 {})">{drawing}</g>"#,
            n(top)
        );
        top += height + GAP;
        for note in &frame.notes {
            top += self.paragraph(top, note, &muted);
        }
        top
    }

    /// `content` in chrome style from `top`, wrapped at the document width; returns its height.
    fn paragraph(&mut self, top: f64, content: &str, fill: &str) -> f64 {
        let lines = wrap(content, self.width, FONT);
        for (i, line) in lines.iter().enumerate() {
            let y = Self::baseline(top + i as f64 * ROW);
            self.text(0.0, y, line, Anchor::Start, fill);
        }
        lines.len() as f64 * ROW
    }
}

/// A text's size and weight, as the screen's `text-*` and `font-*` classes at print scale.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Style {
    pub(super) size: f64,
    pub(super) weight: u16,
}

impl Style {
    /// `text-xs`: chrome, captions and notes.
    pub(super) const CHROME: Self = Self {
        size: FONT,
        weight: 400,
    };
    /// `text-xs font-medium`.
    pub(super) const CHROME_MEDIUM: Self = Self {
        size: FONT,
        weight: 500,
    };
    /// `text-sm`: a list's names and figures.
    pub(super) const BODY: Self = Self {
        size: 13.0,
        weight: 400,
    };
    /// `text-sm font-medium`: a list's titles and codes.
    pub(super) const BODY_MEDIUM: Self = Self {
        size: 13.0,
        weight: 500,
    };
    /// `text-lg font-semibold`: a compared figure.
    pub(super) const FIGURE: Self = Self {
        size: 18.0,
        weight: 600,
    };
    /// `text-xl font-semibold`: a headline figure.
    pub(super) const HEADLINE: Self = Self {
        size: 20.0,
        weight: 600,
    };

    /// The height of one line of this text: the screen's line heights for these sizes.
    pub(super) fn line(self) -> f64 {
        (self.size * 1.45).round()
    }

    /// `y` of the baseline of a line whose top is `top`.
    pub(super) fn baseline(self, top: f64) -> f64 {
        top + self.line() / 2.0 + self.size * 0.35
    }
}

/// `text` broken into lines no wider than `width` at `size`: after a space where one fits, otherwise between any two
/// characters (CJK has no spaces). Print has no font metrics, so the widths are [`text_width`]'s estimate.
pub(super) fn wrap(text: &str, width: f64, size: f64) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        // The byte index in `line` just after its last space, where it can break.
        let mut space: Option<usize> = None;
        for c in paragraph.chars() {
            line.push(c);
            if c == ' ' {
                space = Some(line.len());
                continue;
            }
            if text_width(&line, size) <= width || line.chars().count() == 1 {
                continue;
            }
            let rest = match space {
                Some(at) if at < line.len() => line.split_off(at),
                _ => line.pop().map(String::from).unwrap_or_default(),
            };
            lines.push(line.trim_end().to_owned());
            line = rest;
            space = None;
        }
        lines.push(line.trim_end().to_owned());
    }
    lines
}

/// A series by name, so none depends on its color alone; a dashed one is a benchmark.
pub(super) struct LegendEntry {
    pub(super) label: String,
    pub(super) color: String,
    pub(super) dashed: bool,
    /// Its change since the first date, in its direction's color.
    pub(super) delta: Option<(String, String)>,
}

/// A value axis's ticks and their labels, and the room the labels take right of the plot.
pub(super) struct ValueAxis {
    pub(super) domain: (f64, f64),
    pub(super) ticks: Vec<f64>,
    pub(super) labels: Vec<String>,
    pub(super) width: f64,
}

/// Tick target for every value axis, as the screen's `ticks(Some(4))`.
const TICKS: usize = 4;

/// The domain of `values` (with zero when `zero`), widened when it is one value so a flat series still draws.
pub(super) fn extent(values: impl IntoIterator<Item = f64>, zero: bool) -> (f64, f64) {
    let (mut lo, mut hi) = if zero {
        (0.0, 0.0)
    } else {
        (f64::INFINITY, f64::NEG_INFINITY)
    };
    for v in values {
        lo = lo.min(v);
        hi = hi.max(v);
    }
    if lo > hi {
        return (-1.0, 1.0);
    }
    if lo == hi {
        let pad = lo.abs() * 0.05;
        return if pad > 0.0 {
            (lo - pad, hi + pad)
        } else {
            (lo - 1.0, hi + 1.0)
        };
    }
    (lo, hi)
}

/// `domain` widened to fin-ui's core nice bounds and its ticks (Heckbert's loose labels), each labelled by `label`.
pub(super) fn value_axis(
    domain: (f64, f64),
    label: impl Fn(f64) -> String,
) -> Result<ValueAxis, ChartSvgError> {
    let nice = nice_linear_ticks(domain.0, domain.1, TICKS)?;
    let labels: Vec<String> = nice.ticks.iter().map(|t| label(*t)).collect();
    let widest = labels
        .iter()
        .map(|l| text_width(l, FONT))
        .fold(0.0, f64::max);
    Ok(ValueAxis {
        domain: (nice.min, nice.max),
        ticks: nice.ticks,
        labels,
        width: (widest + AXIS_PAD + 4.0).max(MIN_AXIS),
    })
}

/// A band layout of `count` columns over `[x0, x1]`, d3's `scaleBand` with the screen's paddings.
pub(super) struct Bands {
    x0: f64,
    step: f64,
    pub(super) band: f64,
    offset: f64,
}

impl Bands {
    pub(super) fn new(
        count: usize,
        x0: f64,
        x1: f64,
        inner: f64,
        outer: f64,
        max: Option<f64>,
    ) -> Self {
        let count = count.max(1) as f64;
        let step = (x1 - x0) / (count - inner + 2.0 * outer).max(1.0);
        let full = step * (1.0 - inner);
        let band = max.map_or(full, |m| full.min(m));
        Self {
            x0,
            step,
            band,
            offset: outer * step + (full - band) / 2.0,
        }
    }

    /// The left edge of column `index`'s band.
    pub(super) fn left(&self, index: usize) -> f64 {
        self.x0 + self.offset + index as f64 * self.step
    }
}
