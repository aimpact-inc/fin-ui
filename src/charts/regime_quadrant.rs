//! `<RegimeQuadrant snapshot={…} />`: assets by open-interest change (x) and price change (y) on axes symmetric
//! around zero, each point's area proportional to its open interest. The quadrants are named by their regime; the
//! layout is [`crate::core::signals::quadrant_layout`]. Points take one data color (`chart-3`): a quadrant is a
//! position, not a rise or a fall. Give the chart a height with `class`.

use nsh_core::{SvgPaint, prelude::*};

use crate::base::Locale;
use crate::cards::data::regime_inputs;
use crate::cards::labels::{labels, signals};
use crate::cards::spec::RegimeSnapshot;
use crate::core::format::{Figure, Measure, format_figure};
use crate::core::layout::Rect;
use crate::core::signals::{DeadZone, QuadrantConfig, QuadrantLayout, Regime, quadrant_layout};

/// The width left of the plot for the price-change ticks, in points.
const Y_AXIS: f32 = 48.0;
/// The height under the plot for the open-interest-change ticks, in points.
const X_AXIS: f32 = 20.0;
/// The gap around the plot's other sides, in points.
const PAD: f32 = 8.0;
/// A tick label's box width, in points.
const TICK_WIDTH: f32 = 48.0;
/// A label's line height (`text-xs`), in points.
const LINE: f32 = 16.0;
/// The largest point radius, in points.
const MAX_RADIUS: f64 = 16.0;
/// The least point radius, in points.
const MIN_RADIUS: f64 = 3.0;

/// The props of [`RegimeQuadrant`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RegimeQuadrantProps {
    /// The assets, as the app computed them.
    pub snapshot: Prop<RegimeSnapshot>,
    /// The language the changes are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// A price change at or below this size, in percent, names no regime (0 by default).
    pub price_dead_zone: Prop<Option<f64>>,
    /// An open-interest change at or below this size, in percent, names no regime (0 by default).
    pub open_interest_dead_zone: Prop<Option<f64>>,
    /// What screen readers say of the chart, as one element; without it they read each asset and its regime.
    pub accessibility_label: Prop<Option<SharedString>>,
}

fn percent(value: f64, locale: Locale) -> SharedString {
    format_figure(Figure::new(Measure::Percent, Some(value)), locale.format()).into()
}

fn layer(
    class: &'static str,
    layout: Memo<Option<QuadrantLayout>>,
    draw: impl Fn(Painter, &QuadrantLayout) -> Painter + 'static,
) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .app_class(Some(SharedString::from(class)))
        .child(
            canvas(move || {
                let p = Painter::new()
                    .stroke_style_from_view(SvgPaint::CurrentColor)
                    .fill_style_from_view(SvgPaint::CurrentColor)
                    .line_width(px(1.0));
                layout.with(|l| match l {
                    Some(l) => draw(p, l),
                    None => p,
                })
            })
            .absolute()
            .inset_0(),
        )
}

/// An absolutely placed line of text.
fn placed(content: SharedString, left: f32, top: f32, width: f32, class: &'static str) -> View {
    view()
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width))
        .child(
            text(content)
                .number_of_lines(1)
                .app_class(Some(SharedString::from(class))),
        )
}

/// Assets by open-interest change and price change.
#[component]
pub fn RegimeQuadrant(props: RegimeQuadrantProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let size = signal(Size::<Points>::default());
    let layout = computed(move || {
        let s = size.get();
        let rect = Rect::new(
            f64::from(Y_AXIS),
            f64::from(PAD),
            f64::from(s.width.0 - Y_AXIS - PAD),
            f64::from(s.height.0 - X_AXIS - PAD),
        );
        let dead_zone = DeadZone::new(
            props.price_dead_zone.get().unwrap_or(0.0),
            props.open_interest_dead_zone.get().unwrap_or(0.0),
        )
        .ok()?;
        let config = QuadrantConfig {
            rect,
            max_radius: MAX_RADIUS,
            min_radius: MIN_RADIUS,
            target_ticks: 5,
            dead_zone,
        };
        props
            .snapshot
            .with(|snapshot| quadrant_layout(&regime_inputs(snapshot), &config).ok())
    });

    view()
        .relative()
        .overflow_hidden()
        // Given a label, the chart is one element; otherwise each asset code is read with its regime.
        .accessible(move || props.accessibility_label.with(Option::is_some))
        .label(move || props.accessibility_label.get().unwrap_or_default())
        .on_layout(move |b: &Bounds<Points>| size.set(b.size))
        // The zero axes.
        .child(layer("text-border", layout, |p, l| {
            let o = l.origin();
            let (left, right) = (l.x_at(-l.x_extent), l.x_at(l.x_extent));
            let (top, bottom) = (l.y_at(l.y_extent), l.y_at(-l.y_extent));
            p.begin_path()
                .move_to(px(left as f32), px(o.y as f32))
                .line_to(px(right as f32), px(o.y as f32))
                .move_to(px(o.x as f32), px(top as f32))
                .line_to(px(o.x as f32), px(bottom as f32))
                .stroke()
        }))
        // The assets.
        .child(layer("text-chart-3 opacity-60", layout, |p, l| {
            l.points.iter().fold(p, |p, point| {
                p.begin_path()
                    .arc(
                        point.center.x as f32,
                        point.center.y as f32,
                        point.radius as f32,
                        0.0,
                        std::f32::consts::TAU,
                    )
                    .fill()
            })
        }))
        .child(dynamic(move || {
            let locale = props.locale.get();
            let words = signals(locale);
            layout.with(|l| {
                let Some(l) = l else { return None };
                let (left, right) = (l.x_at(-l.x_extent) as f32, l.x_at(l.x_extent) as f32);
                let (top, bottom) = (l.y_at(l.y_extent) as f32, l.y_at(-l.y_extent) as f32);
                let half = (right - left) / 2.0 - 4.0;
                let corner = |regime: Regime, right_side: bool, top_side: bool| {
                    let x = if right_side {
                        right - half - 4.0
                    } else {
                        left + 4.0
                    };
                    let y = if top_side {
                        top + 2.0
                    } else {
                        bottom - LINE - 2.0
                    };
                    placed(
                        words.regime(regime).into(),
                        x,
                        y,
                        half,
                        if right_side {
                            "text-right text-xs text-muted-foreground"
                        } else {
                            "text-xs text-muted-foreground"
                        },
                    )
                };
                let y_ticks = l.y_ticks.iter().map(|&t| {
                    placed(
                        percent(t, locale),
                        0.0,
                        l.y_at(t) as f32 - LINE / 2.0,
                        Y_AXIS - 6.0,
                        "text-right text-xs text-muted-foreground tabular-nums",
                    )
                });
                let x_ticks = l.x_ticks.iter().map(|&t| {
                    placed(
                        percent(t, locale),
                        l.x_at(t) as f32 - TICK_WIDTH / 2.0,
                        bottom + 2.0,
                        TICK_WIDTH,
                        "text-center text-xs text-muted-foreground tabular-nums",
                    )
                });
                let codes = props.snapshot.with(|s| {
                    s.assets
                        .iter()
                        .zip(&l.points)
                        .map(|(asset, point)| {
                            let code = placed(
                                asset.code.clone(),
                                (point.center.x + point.radius) as f32 + 2.0,
                                point.center.y as f32 - LINE / 2.0,
                                TICK_WIDTH,
                                "text-xs font-medium text-foreground",
                            );
                            // Screen readers hear the regime the position shows.
                            match point.regime {
                                Some(regime) => code.accessible(true).label(SharedString::from(
                                    (labels(locale).labelled)(&asset.code, words.regime(regime)),
                                )),
                                None => code,
                            }
                        })
                        .collect::<Vec<_>>()
                });
                Some(
                    view()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::None)
                        .child(corner(Regime::LongBuildUp, true, true))
                        .child(corner(Regime::ShortCovering, false, true))
                        .child(corner(Regime::ShortBuildUp, true, false))
                        .child(corner(Regime::LongLiquidation, false, false))
                        .children(y_ticks.collect::<Vec<_>>())
                        .children(x_ticks.collect::<Vec<_>>())
                        .children(codes),
                )
            })
        }))
}
