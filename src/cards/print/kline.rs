//! `price_trend` in print: candles, volume and the props' overlay and lower pane, laid out by the same
//! [`crate::core::kline::layout()`] the on-screen K-line uses, over every session that fits.

use super::svg::{Anchor, Doc, FONT, GAP, LegendEntry, ROW, text_width};
use super::{ChartSvgError, Ink, finite, non_empty};
use crate::base::Locale;
use crate::cards::labels::labels;
use crate::cards::spec::{PriceTrendProps, PriceTrendSnapshot};
use crate::charts::finance::{overlay_of, pane_of, price_caption};
use crate::charts::kline::{KLineSession, date_label, indicators_of, series_name};
use crate::core::format::Direction as Move;
use crate::core::kline::{
    Direction, Frame, LayoutOptions, PaneRatios, Session, Size, Viewport, bars_from_columns, layout,
};

/// The K-line's height, the screen's `h-84`.
const HEIGHT: f32 = 336.0;

/// The color of a session's move: flat and close-only sessions take the muted color, as on screen.
fn move_color(ink: &Ink, direction: Option<Direction>) -> &str {
    match direction {
        Some(Direction::Up) => ink.direction(Some(Move::Up)),
        Some(Direction::Down) => ink.direction(Some(Move::Down)),
        _ => &ink.muted,
    }
}

fn f(v: f32) -> f64 {
    f64::from(v)
}

/// Candles, volume and indicators. The props pick the overlay and the lower pane, as they pick the screen's first ones.
pub(super) fn price_trend(
    props: &PriceTrendProps,
    s: &PriceTrendSnapshot,
    locale: Locale,
    ink: &Ink,
    width: f64,
    label: &str,
) -> Result<String, ChartSvgError> {
    let sessions = non_empty(&s.bars, "bars")?;
    let mut columns: [Vec<f64>; 5] = Default::default();
    for b in sessions {
        let nan = |v: Option<f64>| v.unwrap_or(f64::NAN);
        columns[0].push(nan(finite(b.open, "an open")?));
        columns[1].push(nan(finite(b.high, "a high")?));
        columns[2].push(nan(finite(b.low, "a low")?));
        columns[3].push(nan(finite(Some(b.close), "a close")?));
        columns[4].push(b.volume.map_or(f64::NAN, |v| v as f64));
    }
    let dates: Vec<String> = sessions.iter().map(|b| b.date.to_string()).collect();
    let [open, high, low, close, volume] = &columns;
    let bars = bars_from_columns(&dates, open, high, low, close, volume);
    let indicators = indicators_of(
        overlay_of(props.overlay.unwrap_or_default()),
        pane_of(props.indicator.unwrap_or_default()),
        true,
    );
    let options = LayoutOptions {
        show_volume: true,
        // Each lower pane keeps a row clear at its top for its name.
        sub_legend_height: ROW as f32 + 2.0,
        pane_ratios: PaneRatios {
            main: 0.6,
            volume: 0.2,
            indicator: 0.2,
            series: 0.2,
        },
        session: Session::TradingDay,
        ..LayoutOptions::default()
    };
    let size = Size {
        width: width as f32,
        height: HEIGHT,
    };
    let measure = |t: &str| text_width(t, FONT) as f32;
    let frame_for = |plot: f32| {
        layout(
            &bars,
            &Viewport::fit_all(bars.len(), plot),
            &indicators,
            &[],
            size,
            &options,
            &measure,
        )
    };
    // The value axis's width depends on its labels; fit the sessions to the plot left of it.
    let first = frame_for(size.width);
    let frame = frame_for(size.width - first.right_axis_width);

    let mut doc = Doc::new(ink, width);
    let mut top = doc.caption(0.0, &price_caption(&s.currency, s.adjustment_basis, locale));
    let overlays: Vec<LegendEntry> = frame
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
    top += doc.legend(top, &overlays) + GAP;
    draw(&mut doc, &frame, ink, top, locale);
    Ok(doc.finish(top + f(HEIGHT), label))
}

fn draw(doc: &mut Doc<'_>, frame: &Frame, ink: &Ink, top: f64, locale: Locale) {
    let y = |v: f32| top + f(v);
    let right = f(frame.size.width - frame.right_axis_width);
    let (border, muted) = (ink.border.clone(), ink.muted.clone());
    let label_x = right + 4.0;
    for pane in frame.panes() {
        for t in &pane.ticks {
            doc.line((f(pane.rect.x), y(t.y)), (right, y(t.y)), &border, 1.0);
            doc.text(
                label_x,
                y(t.y) + FONT * 0.35,
                &t.label,
                Anchor::Start,
                &muted,
            );
        }
    }
    let words = labels(locale);
    if let Some(volume) = &frame.volume {
        let name_y = Doc::baseline(y(volume.pane.rect.y));
        doc.text(0.0, name_y, words.columns.volume, Anchor::Start, &muted);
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
                crate::core::kline::Sign::Positive => Some(Direction::Up),
                crate::core::kline::Sign::Negative => Some(Direction::Down),
                crate::core::kline::Sign::Zero => None,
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
    for c in &frame.candles {
        let color = move_color(ink, c.direction).to_owned();
        if let Some((high, low)) = c.wick {
            doc.line((f(c.x), y(high)), (f(c.x), y(low)), &color, 1.0);
        }
        // A flat body or a close tick is 1 pt tall, centred on its value.
        let height = c.body.1 - c.body.0;
        let (body_top, body) = if height < 1.0 {
            (c.body.0 - 0.5, 1.0)
        } else {
            (c.body.0, height)
        };
        doc.rect(
            f(c.x - c.width / 2.0),
            y(body_top),
            f(c.width),
            f(body),
            &color,
            1.0,
        );
    }
    // Line `i` of the overlay, the lower pane and the volume average takes series color `i`, as on screen.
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
            let points: Vec<(f64, f64)> = segment.iter().map(|p| (f(p.x), y(p.y))).collect();
            if line.kind.is_dots() {
                doc.dots(&points, ink.series(i), 1.75);
            } else {
                doc.polyline(&points, ink.series(i), 1.25, false);
            }
        }
    }
    let date_y = y(frame.date_axis_rect.y) + 3.0 + FONT;
    for t in &frame.date_ticks {
        let date = frame.date(t.index).unwrap_or("");
        doc.text(
            f(t.x) + 3.0,
            date_y,
            &date_label(date, t.kind, KLineSession::Trading),
            Anchor::Start,
            &muted,
        );
    }
}
