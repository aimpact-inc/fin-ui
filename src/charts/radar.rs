//! `<RadarChart axes={…} series={…} />`: several measures of one or more subjects on spokes around a center, such as
//! a portfolio's factor exposures against its benchmark or two companies' scores. Each spoke runs from 0 at the center
//! to its axis's maximum at the outer ring; the layout is [`crate::core::layout::radar_layout`].
//!
//! A series takes a data color (`text-chart-1`, `text-chart-2`, … by default, or `series_classes`): a filled polygon at
//! low opacity, its outline and a dot per value. Never red and green: a score is not a rise or a fall. A legend under
//! the chart names the series. Give the chart a height with `class`.

use nsh_core::{SvgPaint, prelude::*};

use crate::base::Locale;
use crate::core::format::format_number;
use crate::core::layout::{Point, RadarConfig, RadarLayout, radar_axis_maxima, radar_layout};

/// The width of an axis label's box, in points; the plot leaves this much on each side.
const LABEL_WIDTH: f32 = 72.0;
/// A label's line height (`text-xs`), in points.
const LINE: f32 = 16.0;
/// The gap between the outer ring and an axis label, in points.
const LABEL_GAP: f64 = 6.0;
/// A value dot's radius, in points.
const DOT: f32 = 2.5;
/// The grid rings when `rings` is not set.
const DEFAULT_RINGS: u32 = 4;
/// The series colors when `series_classes` is not set, taken in turn.
const DEFAULT_SERIES_CLASSES: [&str; 5] = [
    "text-chart-1",
    "text-chart-2",
    "text-chart-3",
    "text-chart-4",
    "text-chart-5",
];

/// A spoke.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct RadarAxis {
    /// The measure, written beyond the outer ring.
    pub label: SharedString,
    /// The value at the outer ring; the largest value on this axis by default. Values above it are drawn at the ring.
    #[prop(skip_none)]
    pub max: Option<f64>,
}

/// A subject.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct RadarSeries {
    /// Its name, in the legend.
    pub name: SharedString,
    /// One value per axis, in axis order; a value below 0 is drawn at the center.
    pub values: Vec<f64>,
}

/// The props of [`RadarChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadarChartProps {
    /// The spokes, clockwise from 12 o'clock; at least 3.
    #[prop(default)]
    pub axes: Prop<Vec<RadarAxis>>,
    /// The subjects, each with one value per axis.
    #[prop(default)]
    pub series: Prop<Vec<RadarSeries>>,
    /// How many grid rings (4 by default).
    pub rings: Prop<Option<u32>>,
    /// The color class of each series in turn (`text-chart-1` to `text-chart-5` by default); repeated when there are
    /// more series than classes.
    pub series_classes: Prop<Option<Vec<SharedString>>>,
    /// The language the values are written in for screen readers (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// What screen readers say of the chart, as one element; without it they read each series with its values.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The color class of series `i`.
fn series_class(classes: Option<&[SharedString]>, i: usize) -> SharedString {
    match classes {
        Some(c) if !c.is_empty() => c[i % c.len()].clone(),
        _ => SharedString::from(DEFAULT_SERIES_CLASSES[i % DEFAULT_SERIES_CLASSES.len()]),
    }
}

/// A canvas over the plot that draws with the current text color of `class`.
fn layer(
    class: SharedString,
    layout: Memo<Option<RadarLayout>>,
    draw: impl Fn(Painter, &RadarLayout) -> Painter + 'static,
) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .app_class(Some(class))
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

/// A closed path through `points`.
fn polygon(p: Painter, points: &[Point]) -> Painter {
    let Some((first, rest)) = points.split_first() else {
        return p;
    };
    rest.iter()
        .fold(p.move_to(px(first.x as f32), px(first.y as f32)), |p, q| {
            p.line_to(px(q.x as f32), px(q.y as f32))
        })
        .close_path()
}

/// What a screen reader says of one series: its name, then each axis with its value.
fn spoken(series: &RadarSeries, axes: &[RadarAxis], locale: Locale) -> SharedString {
    let values = axes
        .iter()
        .zip(&series.values)
        .map(|(axis, &v)| format!("{} {}", axis.label, format_number(v, locale.format())))
        .collect::<Vec<_>>()
        .join(", ");
    SharedString::from(format!("{}: {values}", series.name))
}

/// Measures on spokes around a center, one polygon per subject.
#[component]
pub fn RadarChart(props: RadarChartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let size = signal(Size::<Points>::default());
    let layout = computed(move || {
        let s = size.get();
        let (w, h) = (f64::from(s.width.0), f64::from(s.height.0));
        let radius = ((w - 2.0 * f64::from(LABEL_WIDTH)).min(h - 2.0 * f64::from(LINE + 4.0))
            / 2.0)
            .max(0.0);
        let rings = props.rings.get().unwrap_or(DEFAULT_RINGS).max(1) as usize;
        let values: Vec<Vec<f64>> = props
            .series
            .with(|s| s.iter().map(|s| s.values.clone()).collect());
        let maxima = props
            .axes
            .with(|a| radar_axis_maxima(&a.iter().map(|a| a.max).collect::<Vec<_>>(), &values));
        radar_layout(
            &maxima,
            &values,
            &RadarConfig::new(Point::new(w / 2.0, h / 2.0), radius, rings),
        )
        .ok()
    });
    let count = move || props.series.with(Vec::len);

    let plot = view()
        .relative()
        .flex_1()
        .overflow_hidden()
        .on_layout(move |b: &Bounds<Points>| size.set(b.size))
        // The rings and spokes.
        .child(layer(SharedString::from("text-border"), layout, |p, l| {
            let p = l
                .rings
                .iter()
                .fold(p.begin_path(), |p, ring| polygon(p, ring));
            l.spokes
                .iter()
                .fold(p, |p, s| {
                    p.move_to(px(l.center.x as f32), px(l.center.y as f32))
                        .line_to(px(s.end.x as f32), px(s.end.y as f32))
                })
                .stroke()
        }))
        // The series, each in its color.
        .child(dynamic(move || {
            let classes = props.series_classes.get();
            let layers = (0..count())
                .map(|i| {
                    let class = series_class(classes.as_deref(), i);
                    view()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::None)
                        .child(layer(
                            SharedString::from(format!("{class} opacity-20")),
                            layout,
                            move |p, l| match l.series.get(i) {
                                Some(points) => polygon(p.begin_path(), points).fill(),
                                None => p,
                            },
                        ))
                        .child(layer(class, layout, move |p, l| {
                            let Some(points) = l.series.get(i) else {
                                return p;
                            };
                            let p = polygon(p.line_width(px(2.0)).begin_path(), points).stroke();
                            points.iter().fold(p, |p, q| {
                                p.begin_path()
                                    .arc(q.x as f32, q.y as f32, DOT, 0.0, std::f32::consts::TAU)
                                    .fill()
                            })
                        }))
                })
                .collect::<Vec<_>>();
            view().absolute().inset_0().children(layers)
        }))
        // The axis labels beyond the outer ring.
        .child(dynamic(move || {
            layout.with(|l| {
                let l = l.as_ref()?;
                let labels = props.axes.with(|axes| {
                    axes.iter()
                        .zip(&l.spokes)
                        .map(|(axis, spoke)| {
                            let a = spoke.label_anchor(LABEL_GAP);
                            let (cos, sin) = (spoke.angle.cos(), spoke.angle.sin());
                            let (left, align) = if cos > 0.3 {
                                (a.x as f32, "text-left")
                            } else if cos < -0.3 {
                                (a.x as f32 - LABEL_WIDTH, "text-right")
                            } else {
                                (a.x as f32 - LABEL_WIDTH / 2.0, "text-center")
                            };
                            let top = if sin < -0.3 {
                                a.y as f32 - LINE
                            } else if sin > 0.3 {
                                a.y as f32
                            } else {
                                a.y as f32 - LINE / 2.0
                            };
                            view()
                                .absolute()
                                .left(px(left))
                                .top(px(top))
                                .w(px(LABEL_WIDTH))
                                .child(text(axis.label.clone()).number_of_lines(1).app_class(Some(
                                    SharedString::from(format!(
                                        "{align} text-xs text-muted-foreground"
                                    )),
                                )))
                        })
                        .collect::<Vec<_>>()
                });
                Some(
                    view()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::None)
                        .children(labels),
                )
            })
        }));

    // The legend: each series' name in its color, read with its values unless the chart has one label.
    let legend = dynamic(move || {
        let classes = props.series_classes.get();
        let locale = props.locale.get();
        let labelled = props.accessibility_label.with(Option::is_some);
        let entries = props.series.with(|series| {
            props.axes.with(|axes| {
                series
                    .iter()
                    .enumerate()
                    .map(|(i, s)| {
                        let entry = view()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(view().w(px(8.0)).h(px(8.0)).rounded_full().app_class(Some(
                                SharedString::from(format!(
                                    "{} bg-current",
                                    series_class(classes.as_deref(), i)
                                )),
                            )))
                            .child(
                                text(s.name.clone())
                                    .app_class(Some(SharedString::from("text-xs text-foreground"))),
                            );
                        if labelled {
                            entry
                        } else {
                            entry.accessible(true).label(spoken(s, axes, locale))
                        }
                    })
                    .collect::<Vec<_>>()
            })
        });
        view()
            .flex_row()
            .flex_wrap()
            .justify_center()
            .gap(px(12.0))
            .children(entries)
    });

    view()
        .flex_col()
        .gap(px(8.0))
        // Given a label, the chart is one element; otherwise each series is read with its values.
        .accessible(move || props.accessibility_label.with(Option::is_some))
        .label(move || props.accessibility_label.get().unwrap_or_default())
        .child(plot)
        .child(legend)
}
