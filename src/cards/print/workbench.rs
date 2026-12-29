//! A K-line workbench's chart as a picture: the bars of a date range drawn with the reader's settings (chart type,
//! price scale, volume, indicators, the high and low labels) and drawings, laid out by the same
//! [`crate::core::kline::layout()`] and [`crate::core::kline::drawing::geometry`] the screen uses.
//!
//! NSH cannot capture what a canvas paints, so this is the workbench's screenshot: the app saves the SVG, or turns it
//! into a PNG where it needs one.

use super::svg::{Anchor, Doc, FONT, GAP, LegendEntry, ROW, text_width};
use super::{ChartSvgError, ChartSvgOptions, Ink, MAX_WIDTH, MIN_WIDTH};
use crate::base::Locale;
use crate::cards::labels::labels;
use crate::charts::kline::view::KLineSettings;
use crate::charts::kline::{KLineSession, date_label, indicators_from, series_name};
use crate::core::format::Direction as Move;
use crate::core::kline::drawing::{self, Drawing, LabelAlign, Placement, Shape, format_price};
use crate::core::kline::{
    Bar, ChartType, Direction, Frame, LayoutOptions, PaneRatios, Session, Sign, Size, Viewport,
    layout, window_extremes,
};

/// The picture's height when the app names none.
pub const DEFAULT_KLINE_HEIGHT: f64 = 420.0;
/// The shortest picture.
pub const MIN_KLINE_HEIGHT: f64 = 160.0;

/// What a workbench picture shows besides the bars: the reader's settings and drawings, and which sessions.
#[derive(Debug, Clone, Copy)]
pub struct KLinePicture<'a> {
    /// The chart's settings, as the workbench keeps them.
    pub settings: &'a KLineSettings,
    /// The drawings, as the chart shows them.
    pub drawings: &'a [Drawing],
    /// How the bars are keyed in time.
    pub session: KLineSession,
    /// The first session shown: the first bar on or after this date. The first bar when `None`.
    pub from: Option<&'a str>,
    /// The last session shown: the last bar on or before this date. The last bar when `None`.
    pub to: Option<&'a str>,
    /// The chart's height without the legend, in CSS pixels.
    pub height: f64,
}

fn f(v: f32) -> f64 {
    f64::from(v)
}

/// The color of a session's move: flat and close-only sessions take the muted color, as on screen.
fn move_color(ink: &Ink, direction: Option<Direction>) -> &str {
    match direction {
        Some(Direction::Up) => ink.direction(Some(Move::Up)),
        Some(Direction::Down) => ink.direction(Some(Move::Down)),
        _ => &ink.muted,
    }
}

/// The index range `from..=to` names, or why it names none.
fn range(
    bars: &[Bar],
    from: Option<&str>,
    to: Option<&str>,
) -> Result<(usize, usize), ChartSvgError> {
    // ISO dates and UTC timestamps sort as text, as the bars do.
    let start = from.map_or(0, |d| bars.partition_point(|b| b.date.as_str() < d));
    let end = to.map_or(bars.len(), |d| {
        bars.partition_point(|b| b.date.as_str() <= d)
    });
    if start >= end {
        return Err(ChartSvgError::new("no bar falls between from and to"));
    }
    Ok((start, end - 1))
}

/// The workbench's chart over `bars` as a self-contained SVG document.
///
/// # Errors
///
/// No bars, no bar in the range, or a width or height out of range.
pub fn render_kline_svg(
    bars: &[Bar],
    picture: &KLinePicture<'_>,
    options: &ChartSvgOptions,
) -> Result<String, ChartSvgError> {
    let width = options.width;
    if !width.is_finite() || !(MIN_WIDTH..=MAX_WIDTH).contains(&width) {
        return Err(ChartSvgError::new(format!(
            "width must be {MIN_WIDTH} to {MAX_WIDTH}, got {width}"
        )));
    }
    let height = picture.height;
    if !height.is_finite() || !(MIN_KLINE_HEIGHT..=MAX_WIDTH).contains(&height) {
        return Err(ChartSvgError::new(format!(
            "height must be {MIN_KLINE_HEIGHT} to {MAX_WIDTH}, got {height}"
        )));
    }
    if bars.is_empty() {
        return Err(ChartSvgError::new("data holds no bars"));
    }
    let (first, last) = range(bars, picture.from, picture.to)?;
    let settings = picture.settings;
    let specs = KLineSettings::of(&settings.core())
        .indicators
        .unwrap_or_default();
    let indicators = indicators_from(&specs, settings.volume);
    let session = match picture.session {
        KLineSession::Trading => Session::TradingDay,
        KLineSession::Continuous => Session::Continuous,
    };
    let layout_options = LayoutOptions {
        show_volume: settings.volume,
        sub_legend_height: ROW as f32 + 2.0,
        pane_ratios: PaneRatios {
            main: 0.6,
            volume: 0.2,
            indicator: 0.2,
            series: 0.2,
        },
        session,
        chart_type: settings.chart_type.core(),
        price_scale: settings.price_scale.core(),
        ..LayoutOptions::default()
    };
    let size = Size {
        width: width as f32,
        height: height as f32,
    };
    let measure = |t: &str| text_width(t, FONT) as f32;
    let shown = last + 1 - first;
    let frame_for = |plot: f32| {
        layout(
            bars,
            &Viewport::fit_last(last + 1, shown, plot),
            &indicators,
            &[],
            size,
            &layout_options,
            &measure,
        )
    };
    // The value axis's width depends on its labels; fit the sessions to the plot left of it.
    let frame = frame_for(size.width - frame_for(size.width).right_axis_width);

    let ink = Ink::new(options, None);
    let mut doc = Doc::new(&ink, width);
    let legend: Vec<LegendEntry> = frame
        .overlays
        .iter()
        .enumerate()
        .map(|(i, line)| LegendEntry {
            label: series_name(line.kind),
            color: ink.series(i).to_owned(),
            dashed: false,
            delta: None,
        })
        .collect();
    let top = doc.legend(0.0, &legend) + GAP;
    let locale = options.locale;
    draw_panes(&mut doc, &frame, &ink, top, locale);
    draw_price(&mut doc, &frame, &ink, top);
    draw_lines(&mut doc, &frame, &ink, top);
    if settings.extremes {
        draw_extremes(&mut doc, bars, &frame, &ink, top, locale);
    }
    let dates: Vec<&str> = bars.iter().map(|b| b.date.as_str()).collect();
    let viewport = Viewport::fit_last(last + 1, shown, frame.size.width - frame.right_axis_width);
    let geometry = drawing::geometry(
        picture.drawings,
        &Placement {
            dates: &dates,
            session,
            viewport: &viewport,
            pane: frame.main.rect,
            scale: &frame.main.scale,
        },
    );
    let pane = frame.main.rect;
    doc.begin_clip(f(pane.x), top + f(pane.y), f(pane.width), f(pane.height));
    for g in &geometry {
        draw_shapes(&mut doc, &g.shapes, g.color, &ink, top);
    }
    doc.end_clip();
    let date_y = top + f(frame.date_axis_rect.y) + 3.0 + FONT;
    for t in &frame.date_ticks {
        let date = frame.date(t.index).unwrap_or("");
        doc.text(
            f(t.x) + 3.0,
            date_y,
            &date_label(date, t.kind, picture.session),
            Anchor::Start,
            &ink.muted,
        );
    }
    let label = options.label.clone().unwrap_or_else(|| {
        let name = match locale {
            Locale::En => "K-line",
            Locale::ZhHans => "K 线",
            Locale::ZhHant | Locale::ZhHk => "K 線",
        };
        format!("{name} {} – {}", bars[first].date, bars[last].date)
    });
    Ok(doc.finish(top + height, &label))
}

/// The grid, the value labels, the volume bars and the indicator panes' names and histograms.
fn draw_panes(doc: &mut Doc<'_>, frame: &Frame, ink: &Ink, top: f64, locale: Locale) {
    let y = |v: f32| top + f(v);
    let right = f(frame.size.width - frame.right_axis_width);
    let (border, muted) = (ink.border.clone(), ink.muted.clone());
    for pane in frame.panes() {
        for t in &pane.ticks {
            doc.line((f(pane.rect.x), y(t.y)), (right, y(t.y)), &border, 1.0);
            doc.text(
                right + 4.0,
                y(t.y) + FONT * 0.35,
                &t.label,
                Anchor::Start,
                &muted,
            );
        }
    }
    if let Some(volume) = &frame.volume {
        let name_y = Doc::baseline(y(volume.pane.rect.y));
        let name = labels(locale).columns.volume;
        doc.text(0.0, name_y, name, Anchor::Start, &muted);
        for b in &volume.bars {
            let color = move_color(ink, b.direction).to_owned();
            doc.rect(
                f(b.x - b.width / 2.0),
                y(b.top),
                f(b.width),
                f((b.bottom - b.top).max(1.0)),
                &color,
                0.5,
            );
        }
    }
    for pane in &frame.indicators {
        let names: Vec<String> = pane.lines.iter().map(|l| series_name(l.kind)).collect();
        let name_y = Doc::baseline(y(pane.pane.rect.y));
        doc.text(0.0, name_y, &names.join(" "), Anchor::Start, &muted);
        if let Some(zero) = pane.zero_y {
            doc.line(
                (f(pane.pane.rect.x), y(zero)),
                (right, y(zero)),
                &muted,
                1.0,
            );
        }
        for b in &pane.histogram {
            let direction = match b.sign {
                Sign::Positive => Some(Direction::Up),
                Sign::Negative => Some(Direction::Down),
                Sign::Zero => None,
            };
            let color = move_color(ink, direction).to_owned();
            let (t, bottom) = (b.top.min(b.bottom), b.top.max(b.bottom));
            doc.rect(
                f(b.x - b.width / 2.0),
                y(t),
                f(b.width),
                f((bottom - t).max(1.0)),
                &color,
                0.8,
            );
        }
    }
}

/// The sessions as the chart type draws them.
fn draw_price(doc: &mut Doc<'_>, frame: &Frame, ink: &Ink, top: f64) {
    let y = |v: f32| top + f(v);
    if frame.chart_type.is_line() {
        let Some(points) = &frame.close_line else {
            return;
        };
        let line: Vec<(f64, f64)> = points.iter().map(|p| (f(p.x), y(p.y))).collect();
        let color = ink.series(0).to_owned();
        if let (ChartType::Area, Some(first), Some(last)) =
            (frame.chart_type, line.first(), line.last())
        {
            let bottom = y(frame.main.rect.bottom());
            let mut d = format!("M{} {}", super::svg::n(first.0), super::svg::n(bottom));
            for (x, py) in &line {
                d.push_str(&format!("L{} {}", super::svg::n(*x), super::svg::n(*py)));
            }
            d.push_str(&format!(
                "L{} {}Z",
                super::svg::n(last.0),
                super::svg::n(bottom)
            ));
            doc.path(&d, &color, 0.15);
        }
        doc.polyline(&line, &color, 1.5, false);
        return;
    }
    for c in &frame.candles {
        let color = move_color(ink, c.direction).to_owned();
        let (body_top, body_bottom) = c.body;
        let left = f(c.x - c.width / 2.0);
        match frame.chart_type {
            ChartType::Ohlc => {
                let half = f(c.width / 2.0);
                let Some((high, low)) = c.wick else {
                    doc.line(
                        (f(c.x) - half, y(body_top)),
                        (f(c.x) + half, y(body_top)),
                        &color,
                        1.0,
                    );
                    continue;
                };
                let (open, close) = match c.direction {
                    Some(Direction::Up) => (body_bottom, body_top),
                    _ => (body_top, body_bottom),
                };
                doc.line((f(c.x), y(high)), (f(c.x), y(low)), &color, 1.0);
                doc.line((f(c.x) - half, y(open)), (f(c.x), y(open)), &color, 1.0);
                doc.line((f(c.x), y(close)), (f(c.x) + half, y(close)), &color, 1.0);
            }
            ChartType::HollowCandle
                if c.direction == Some(Direction::Up) && body_bottom - body_top >= 1.0 =>
            {
                if let Some((high, low)) = c.wick {
                    doc.line((f(c.x), y(high)), (f(c.x), y(body_top)), &color, 1.0);
                    doc.line((f(c.x), y(body_bottom)), (f(c.x), y(low)), &color, 1.0);
                }
                doc.outline(
                    left,
                    y(body_top),
                    f(c.width),
                    f(body_bottom - body_top),
                    &color,
                );
            }
            _ => {
                if let Some((high, low)) = c.wick {
                    doc.line((f(c.x), y(high)), (f(c.x), y(low)), &color, 1.0);
                }
                // A flat body or a close tick is 1 pt tall, centred on its value.
                let height = body_bottom - body_top;
                let (t, h) = if height < 1.0 {
                    (body_top - 0.5, 1.0)
                } else {
                    (body_top, height)
                };
                doc.rect(left, y(t), f(c.width), f(h), &color, 1.0);
            }
        }
    }
}

/// The radius of a dot series' dots (`SAR`), as on screen.
const DOT_RADIUS: f64 = 1.75;

/// Line `i` of the overlay, the indicator panes and the volume average takes series color `i`, as on screen.
fn draw_lines(doc: &mut Doc<'_>, frame: &Frame, ink: &Ink, top: f64) {
    let lines = frame
        .overlays
        .iter()
        .enumerate()
        .chain(
            frame
                .indicators
                .iter()
                .flat_map(|p| p.lines.iter().enumerate()),
        )
        .chain(
            frame
                .volume
                .iter()
                .flat_map(|v| v.overlays.iter().enumerate()),
        );
    for (i, line) in lines {
        for segment in &line.segments {
            let points: Vec<(f64, f64)> = segment.iter().map(|p| (f(p.x), top + f(p.y))).collect();
            if line.kind.is_dots() {
                doc.dots(&points, ink.series(i), DOT_RADIUS);
            } else {
                doc.polyline(&points, ink.series(i), 1.25, false);
            }
        }
    }
}

/// The highest high and lowest low on screen, labeled beside their wicks' tips.
fn draw_extremes(
    doc: &mut Doc<'_>,
    bars: &[Bar],
    frame: &Frame,
    ink: &Ink,
    top: f64,
    locale: Locale,
) {
    let Some(extremes) = window_extremes(bars, frame.visible.clone()) else {
        return;
    };
    let [high_word, low_word] = match locale {
        Locale::En => ["High", "Low"],
        _ => ["最高", "最低"],
    };
    let right = frame.size.width - frame.right_axis_width;
    let place = |(index, price): (usize, f64), word: &str, above: bool| {
        let candle = frame.candles.iter().find(|c| c.index == index)?;
        let tip = frame.main.scale.value_to_y(price);
        let text = format!("{word} {}", format_price(price));
        let width = text_width(&text, FONT) as f32;
        let (x, anchor) = if candle.x + 6.0 + width <= right {
            (candle.x + 6.0, Anchor::Start)
        } else {
            (candle.x - 6.0, Anchor::End)
        };
        let baseline = if above {
            tip - 3.0
        } else {
            tip + FONT as f32 + 3.0
        };
        Some((f(x), top + f(baseline), text, anchor))
    };
    let labels = [
        place(extremes.high, high_word, true),
        place(extremes.low, low_word, false),
    ];
    for (x, y, text, anchor) in labels.into_iter().flatten() {
        doc.text(x, y, &text, anchor, &ink.foreground);
    }
}

/// One drawing's shapes in its color, `slot`'s; a planned trade's gain and loss in a rise's and a fall's.
fn draw_shapes(doc: &mut Doc<'_>, shapes: &[Shape], slot: usize, ink: &Ink, top: f64) {
    let color = ink.series(slot);
    let at = |p: &crate::core::kline::Point| (f(p.x), top + f(p.y));
    for shape in shapes {
        match shape {
            Shape::Line { from, to, dashed } => {
                doc.polyline(&[at(from), at(to)], color, 1.25, *dashed);
            }
            Shape::Fill { points } | Shape::Zone { points, .. } => {
                let Some((first, rest)) = points.split_first() else {
                    continue;
                };
                let fill = match shape {
                    Shape::Zone { gain: true, .. } => ink.direction(Some(Move::Up)),
                    Shape::Zone { gain: false, .. } => ink.direction(Some(Move::Down)),
                    _ => color,
                };
                let (x0, y0) = at(first);
                let mut d = format!("M{} {}", super::svg::n(x0), super::svg::n(y0));
                for p in rest {
                    let (x, y) = at(p);
                    d.push_str(&format!("L{} {}", super::svg::n(x), super::svg::n(y)));
                }
                d.push('Z');
                doc.path(&d, fill, 0.1);
            }
            Shape::Label { at: p, text, align } => {
                let (x, y) = at(p);
                let (anchor, baseline) = match align {
                    LabelAlign::Left => (Anchor::Start, y - 4.0),
                    LabelAlign::Right => (Anchor::End, y - 4.0),
                    LabelAlign::Center => (Anchor::Middle, y + FONT * 0.35),
                };
                doc.text(x, baseline, text, anchor, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charts::kline::{KLineChartType, KLineIndicatorSpec, KLineStudy};
    use crate::core::kline::drawing::{Anchor as Point2, DrawingKind, Source};

    fn bars(n: usize) -> Vec<Bar> {
        (0..n)
            .map(|i| {
                let c = 100.0 + (i as f64 * 0.7).sin() * 5.0 + i as f64 * 0.1;
                Bar {
                    date: format!("2026-{:02}-{:02}", 1 + i / 28, 1 + i % 28),
                    open: Some(c - 0.5),
                    high: Some(c + 1.5),
                    low: Some(c - 1.5),
                    close: c,
                    volume: Some(1000.0 + i as f64),
                }
            })
            .collect()
    }

    fn picture<'a>(settings: &'a KLineSettings, drawings: &'a [Drawing]) -> KLinePicture<'a> {
        KLinePicture {
            settings,
            drawings,
            session: KLineSession::Trading,
            from: None,
            to: None,
            height: DEFAULT_KLINE_HEIGHT,
        }
    }

    #[test]
    fn draws_candles_volume_and_the_moving_averages_by_default() {
        let settings = KLineSettings::default();
        let svg = render_kline_svg(
            &bars(60),
            &picture(&settings, &[]),
            &ChartSvgOptions::new(Locale::En),
        )
        .unwrap();
        assert!(svg.starts_with("<svg"));
        assert!(svg.contains("MA5"));
        assert!(svg.contains("Volume"));
        assert!(svg.contains("High "));
        assert!(svg.contains("K-line 2026-01-01"));
    }

    #[test]
    fn a_range_picks_the_sessions_and_names_them() {
        let settings = KLineSettings::default();
        let mut p = picture(&settings, &[]);
        p.from = Some("2026-01-10");
        p.to = Some("2026-01-20");
        let svg = render_kline_svg(&bars(60), &p, &ChartSvgOptions::new(Locale::ZhHans)).unwrap();
        assert!(svg.contains("K 线 2026-01-10 – 2026-01-20"));
        p.from = Some("2027-01-01");
        p.to = None;
        let error = render_kline_svg(&bars(60), &p, &ChartSvgOptions::new(Locale::En)).unwrap_err();
        assert!(error.to_string().contains("no bar"));
    }

    #[test]
    fn follows_the_chart_type_volume_and_indicators() {
        let settings = KLineSettings {
            chart_type: KLineChartType::Area,
            volume: false,
            extremes: false,
            indicators: Some(vec![KLineIndicatorSpec {
                name: KLineStudy::Macd,
                params: None,
            }]),
            ..KLineSettings::default()
        };
        let svg = render_kline_svg(
            &bars(60),
            &picture(&settings, &[]),
            &ChartSvgOptions::new(Locale::En),
        )
        .unwrap();
        assert!(svg.contains(r#"fill-opacity="0.15""#), "area fill");
        assert!(!svg.contains("Volume"));
        assert!(!svg.contains("High "));
        assert!(svg.contains("DIF DEA"));
    }

    #[test]
    fn draws_the_drawings_clipped_to_the_price_pane() {
        let settings = KLineSettings::default();
        let drawing = Drawing {
            id: "d1".into(),
            kind: DrawingKind::HorizontalLine,
            points: vec![Point2 {
                date: "2026-01-15".into(),
                price: 101.0,
            }],
            text: Some("support".into()),
            color: 2,
            locked: false,
            source: Source::Agent,
        };
        let drawings = [drawing];
        let svg = render_kline_svg(
            &bars(60),
            &picture(&settings, &drawings),
            &ChartSvgOptions::new(Locale::En),
        )
        .unwrap();
        assert!(svg.contains(r#"overflow="hidden""#));
        assert!(svg.contains("support"));
    }

    #[test]
    fn a_planned_trade_tints_its_gain_and_loss_by_the_convention() {
        let settings = KLineSettings::default();
        let at = |price| Point2 {
            date: "2026-01-15".into(),
            price,
        };
        let drawings = [Drawing {
            id: "d1".into(),
            kind: DrawingKind::RiskReward,
            points: vec![at(100.0), at(104.0), at(98.0)],
            ..Drawing::default()
        }];
        let options = ChartSvgOptions::new(Locale::En);
        let svg = render_kline_svg(&bars(60), &picture(&settings, &drawings), &options).unwrap();
        assert!(svg.contains("R/R 2.00"));
        for color in [&options.palette.price_up, &options.palette.price_down] {
            assert!(svg.contains(&format!(r#"fill="{color}" fill-opacity="0.1""#)));
        }
    }

    #[test]
    fn rejects_a_bad_size() {
        let settings = KLineSettings::default();
        let mut p = picture(&settings, &[]);
        p.height = 10.0;
        assert!(render_kline_svg(&bars(10), &p, &ChartSvgOptions::new(Locale::En)).is_err());
        assert!(
            render_kline_svg(
                &[],
                &picture(&settings, &[]),
                &ChartSvgOptions::new(Locale::En)
            )
            .is_err()
        );
    }
}
