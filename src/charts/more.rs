//! More finance charts: a bridge (waterfall), a valuation history with its cheap and rich zones, a scatter of
//! securities, net money flow, a session's minutes, and dividends by year. Each is the body of its widget: the app's
//! frame holds the title and the date.

use nsh_base::plot::{
    BarBase, Curve, DotRadius, LinearScale, PlotText, PlotTextAlign, Scale, TickFormat, ValueScale,
    area, bar, dot, grid, line, plot, plot_axis, plot_label,
};
use nsh_core::{
    element::{RowAccessor, Rows},
    prelude::*,
};

use super::finance::{
    LegendEntry, TICK, band, caption, cls, dash, date_axis, gapped_line, key, legend, nan, owned,
    right_axis, series,
};
use crate::base::{Locale, PriceConvention, direction_class};
use crate::cards::data::{currency_text, percent_text, price_text};
use crate::cards::portfolio::{cents, signed_percent, tone};
use crate::cards::research::labels::research_labels;
use crate::cards::research::spec::{
    AxisKind, DividendHistorySnapshot, IntradaySnapshot, MoneyFlowSnapshot, ScatterSnapshot,
    ValuationHistorySnapshot, WaterfallSnapshot,
};
use crate::core::format::{Direction, Figure, Measure, format_figure, format_number};
use crate::core::layout::waterfall_from_deltas;

/// Props of a chart that takes a snapshot, a locale and a price convention.
macro_rules! chart_props {
    ($name:ident, $snapshot:ty, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, PartialEq, Props)]
        pub struct $name {
            /// The data, as the tool returned it.
            pub snapshot: Prop<$snapshot>,
            /// The language the figures are written in (English by default).
            #[prop(default)]
            pub locale: Prop<Locale>,
            /// Which color a rise takes; the locale's by default.
            pub convention: Prop<Option<PriceConvention>>,
            /// What screen readers say of the chart.
            pub accessibility_label: Prop<Option<SharedString>>,
        }
    };
}

chart_props!(
    WaterfallProps,
    WaterfallSnapshot,
    "The props of [`Waterfall`]."
);
chart_props!(
    PeBandProps,
    ValuationHistorySnapshot,
    "The props of [`PeBand`]."
);
chart_props!(ScatterProps, ScatterSnapshot, "The props of [`Scatter`].");
chart_props!(
    MoneyFlowProps,
    MoneyFlowSnapshot,
    "The props of [`MoneyFlow`]."
);
chart_props!(
    IntradayProps,
    IntradaySnapshot,
    "The props of [`Intraday`]."
);
chart_props!(
    DividendHistoryProps,
    DividendHistorySnapshot,
    "The props of [`DividendHistory`]."
);

/// A text drawn by a plot at `x`, `y` of its scales.
fn label_at(content: String, x: f64, y: f64, class: String) -> PlotText {
    PlotText::new(content, x, y)
        .align(PlotTextAlign::Center)
        .class(class)
}

/// A number short and plain, as a bar's label: `9.8`, `−3.3`, `+1.4` with `signed`.
fn short(value: f64, signed: bool, locale: Locale) -> String {
    let sign = if value < 0.0 {
        "−"
    } else if signed && value > 0.0 {
        "+"
    } else {
        ""
    };
    format!(
        "{sign}{}",
        format_number(cents(value.abs()), locale.format())
    )
}

/// The fill of a rise or a fall.
fn fill(direction: Direction, convention: PriceConvention) -> String {
    direction_class(Some(direction), convention).replace("text-", "fill-")
}

/// The start total, each step floating from the running total (rises and falls in the price colors) and the final
/// total, each with its value above; the y axis starts near the lowest point so small steps show.
#[component]
pub fn Waterfall(props: WaterfallProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        props.snapshot.with(|s| {
            let deltas: Vec<f64> = s.steps.iter().map(|x| x.value).collect();
            let Ok(layout) = waterfall_from_deltas(s.start, &deltas) else {
                return view().into_element();
            };
            let n = layout.bars.len();
            let mut names: Vec<SharedString> = vec![s.start_label.clone()];
            names.extend(s.steps.iter().map(|x| x.label.clone()));
            names.push(s.end_label.clone());
            let pick =
                |want: &dyn Fn(usize, f64) -> bool,
                 edge: &dyn Fn(&crate::core::layout::WaterfallBar) -> f64| {
                    layout
                        .bars
                        .iter()
                        .enumerate()
                        .map(|(i, b)| if want(i, b.value) { edge(b) } else { f64::NAN })
                        .collect::<Vec<f64>>()
                };
            let total = |i: usize, _: f64| i == 0 || i == n - 1;
            let up = |i: usize, v: f64| i != 0 && i != n - 1 && v >= 0.0;
            let down = |i: usize, v: f64| i != 0 && i != n - 1 && v < 0.0;
            // Positive totals stand on the floor, so only the totals and the steps' edges set the range; once anything
            // goes below zero, the totals stand on zero and zero is in the range.
            let edges = layout.bars.iter().enumerate().flat_map(|(i, b)| {
                if i == 0 || i == n - 1 {
                    vec![b.end]
                } else {
                    vec![b.top, b.bottom]
                }
            });
            let (lo, hi) = edges.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                (lo.min(v), hi.max(v))
            });
            let (lo, hi, floor, ground) = if lo >= 0.0 {
                let floor = (lo - (hi - lo) * 0.6).max(0.0);
                (lo, hi, floor, floor)
            } else {
                let hi = hi.max(0.0);
                (lo, hi, lo - (hi - lo) * 0.1, 0.0)
            };
            let rows = Rows::from_columns(
                n,
                [
                    (SharedString::from("tTop"), pick(&total, &|b| b.end)),
                    (SharedString::from("uTop"), pick(&up, &|b| b.top)),
                    (SharedString::from("uBottom"), pick(&up, &|b| b.bottom)),
                    (SharedString::from("dTop"), pick(&down, &|b| b.top)),
                    (SharedString::from("dBottom"), pick(&down, &|b| b.bottom)),
                ],
            );
            let texts = layout
                .bars
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    let edge = i == 0 || i == n - 1;
                    let ink = if edge {
                        "text-foreground".to_owned()
                    } else {
                        tone(Some(b.value), convention).to_owned()
                    };
                    label_at(
                        short(if edge { b.end } else { b.value }, !edge, locale),
                        i as f64,
                        b.top,
                        format!(
                            "-translate-y-full pb-0.5 text-xs font-semibold tabular-nums {ink}"
                        ),
                    )
                })
                .collect::<Vec<_>>();
            let base = |k: &'static str| BarBase::Row(RowAccessor::key(k));
            view()
                .app_class(cls("gap-2"))
                .child(
                    plot()
                        .data(rows)
                        .x_scale(Some(band(0.35, 0.1, 0.0, Some(56.0))))
                        .y_scale(Some(Scale::Linear {
                            domain: Some([floor, hi + (hi - lo) * 0.12]),
                            reverse: false,
                        }))
                        .interactive(false)
                        .accessibility_label(props.accessibility_label.get())
                        .app_class(cls("mr-12 mt-4 mb-6 h-48"))
                        .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                        .child(
                            bar()
                                .value(key("tTop"))
                                .base(BarBase::Value(ground))
                                .app_class(cls("fill-muted-foreground")),
                        )
                        .child(
                            bar()
                                .value(key("uTop"))
                                .base(base("uBottom"))
                                .app_class(owned(fill(Direction::Up, convention))),
                        )
                        .child(
                            bar()
                                .value(key("dTop"))
                                .base(base("dBottom"))
                                .app_class(owned(fill(Direction::Down, convention))),
                        )
                        .child(plot_label().texts(texts))
                        .child(right_axis(move |v| short(v, false, locale)))
                        .child(
                            plot_axis()
                                .format(Some(TickFormat::from_fn(move |v, _| {
                                    names.get(v as usize).cloned().unwrap_or_default()
                                })))
                                .label_class(owned(format!("pt-2 {TICK}"))),
                        ),
                )
                .children(s.unit.clone().map(caption))
                .into_element()
        })
    })
}

/// The share of `values` (missing left out) above `now`, in percent: how often the multiple was richer.
#[must_use]
pub fn cheaper_than(values: &[Option<f64>], now: f64) -> Option<f64> {
    let known: Vec<f64> = values.iter().flatten().copied().collect();
    (!known.is_empty()).then(|| {
        (known.iter().filter(|v| **v > now).count() as f64 / known.len() as f64 * 100.0).round()
    })
}

/// The value at quantile `q` (0–1) of the known values, by linear interpolation.
#[must_use]
pub fn quantile(values: &[Option<f64>], q: f64) -> Option<f64> {
    let mut known: Vec<f64> = values.iter().flatten().copied().collect();
    if known.is_empty() {
        return None;
    }
    known.sort_by(f64::total_cmp);
    let at = q.clamp(0.0, 1.0) * (known.len() - 1) as f64;
    let (i, f) = (at.floor() as usize, at.fract());
    Some(known[i] + (known.get(i + 1).copied().unwrap_or(known[i]) - known[i]) * f)
}

/// The multiple over time on zones of its own history (below the 20th percentile cheap, above the 80th rich), its
/// latest value marked, and a sentence on how often it was richer than now.
#[component]
pub fn PeBand(props: PeBandProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let w = research_labels(locale);
        let l = locale.format();
        props.snapshot.with(|s| {
            let ratio = move |v: f64| format_figure(Figure::new(Measure::Ratio, Some(cents(v))), l);
            let (Some(p20), Some(p80)) = (quantile(&s.values, 0.2), quantile(&s.values, 0.8))
            else {
                return view().into_element();
            };
            // The latest known value and where it sits; trailing gaps are not observations.
            let latest = s
                .values
                .iter()
                .enumerate()
                .rev()
                .find_map(|(i, v)| v.map(|v| (i, v)));
            let now = latest.map(|(_, v)| v);
            let n = s.dates.len();
            let low = s
                .values
                .iter()
                .flatten()
                .copied()
                .fold(f64::INFINITY, f64::min);
            let high = s
                .values
                .iter()
                .flatten()
                .copied()
                .fold(f64::NEG_INFINITY, f64::max);
            let pad = (high - low) * 0.15;
            let (bottom, top) = (low - pad, high + pad);
            let rows = Rows::from_columns(
                n,
                [
                    (SharedString::from("i"), (0..n).map(|i| i as f64).collect()),
                    (SharedString::from("bottom"), vec![bottom; n]),
                    (SharedString::from("p20"), vec![p20; n]),
                    (SharedString::from("p80"), vec![p80; n]),
                    (SharedString::from("top"), vec![top; n]),
                ],
            );
            let zone = |from: &'static str, to: &'static str, class: &'static str| {
                area()
                    .x(key("i"))
                    .y0(Some(nsh_base::plot::AreaY0::Row(RowAccessor::key(from))))
                    .y1(key(to))
                    .curve(Curve::Linear)
                    .app_class(cls(class))
            };
            let zones = [
                (w.rich, (p80 + top) / 2.0),
                (w.fair, (p20 + p80) / 2.0),
                (w.cheap, (bottom + p20) / 2.0),
            ]
            .into_iter()
            .map(|(name, y)| {
                PlotText::new(name, 0.0, y).class(format!("pl-1 -translate-y-1/2 {TICK}"))
            })
            .collect::<Vec<_>>();
            let sentence = now.and_then(|v| {
                cheaper_than(&s.values, v).map(|share| {
                    (w.cheaper_than)(
                        &format!("{} {}", s.metric, ratio(v)),
                        &percent_text(Some(share), locale),
                    )
                })
            });
            let last = n.saturating_sub(1);
            view()
                .app_class(cls("gap-2"))
                .child(
                    plot()
                        .data(rows)
                        .x(key("i"))
                        .x_scale(Some(Scale::Linear {
                            domain: Some([0.0, last as f64]),
                            reverse: false,
                        }))
                        .y_scale(Some(Scale::Linear {
                            domain: Some([bottom, top]),
                            reverse: false,
                        }))
                        .interactive(false)
                        .accessibility_label(props.accessibility_label.get())
                        .app_class(cls("mr-14 mb-6 h-44"))
                        .child(zone("p80", "top", "fill-chart-1/20"))
                        .child(zone("p20", "p80", "fill-muted/60"))
                        .child(zone("bottom", "p20", "fill-chart-2/15"))
                        .children(gapped_line(&s.values, 5, false))
                        .children(latest.map(|(at, v)| {
                            plot_label().texts(vec![
                                PlotText::new("●", at as f64, v)
                                    .align(PlotTextAlign::Center)
                                    .class("-translate-y-1/2 text-xs text-primary"),
                            ])
                        }))
                        .child(plot_label().texts(zones))
                        .child(right_axis(ratio))
                        .child(date_axis(s.dates.clone())),
                )
                .children(sentence.map(caption))
                .into_element()
        })
    })
}

fn axis_text(kind: AxisKind, v: f64, locale: Locale) -> String {
    let l = locale.format();
    match kind {
        AxisKind::Percent => percent_text(Some(cents(v)), locale),
        AxisKind::Ratio => format_figure(Figure::new(Measure::Ratio, Some(cents(v))), l),
        AxisKind::Number => format_number(cents(v), l),
    }
}

/// Securities placed by two figures, each a dot sized by its weight with its name beside it, the subject in the
/// accent; the axes' names below and beside.
#[component]
pub fn Scatter(props: ScatterProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        props.snapshot.with(|s| {
            let n = s.points.len();
            let largest = s.points.iter().filter_map(|p| p.size).fold(0.0, f64::max);
            let radius: Vec<f64> = s
                .points
                .iter()
                .map(|p| match p.size {
                    Some(size) if largest > 0.0 => 5.0 + 9.0 * (size / largest).sqrt(),
                    _ => 7.0,
                })
                .collect();
            let column = |f: &dyn Fn(usize) -> f64| (0..n).map(f).collect::<Vec<f64>>();
            let extent = |f: &dyn Fn(&crate::cards::research::spec::ScatterPoint) -> f64| {
                let (lo, hi) = s
                    .points
                    .iter()
                    .map(f)
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
                        (a.min(v), b.max(v))
                    });
                let pad = ((hi - lo) * 0.12).max(1e-9);
                [lo - pad, hi + pad]
            };
            let (xd, yd) = (extent(&|p| p.x), extent(&|p| p.y));
            let texts = s
                .points
                .iter()
                .zip(&radius)
                .map(|(p, r)| {
                    // A name past three quarters of the width goes left of its dot, so it stays inside.
                    let left = p.x > xd[0] + (xd[1] - xd[0]) * 0.75;
                    let gap = (r / 4.0).ceil() as u32 + 1;
                    let ink = if p.highlight {
                        "font-semibold text-foreground"
                    } else {
                        "text-muted-foreground"
                    };
                    PlotText::new(p.label.clone(), p.x, p.y)
                        .align(if left {
                            PlotTextAlign::Right
                        } else {
                            PlotTextAlign::Left
                        })
                        .class(format!(
                            "{}-{gap} -translate-y-1/2 text-xs {ink}",
                            if left { "pr" } else { "pl" }
                        ))
                })
                .collect::<Vec<_>>();
            let (xk, yk) = (s.x.kind, s.y.kind);
            let only = |hl: bool| {
                column(&|i| {
                    if s.points[i].highlight == hl {
                        s.points[i].y
                    } else {
                        f64::NAN
                    }
                })
            };
            let rows = Rows::from_columns(
                n,
                [
                    (SharedString::from("x"), column(&|i| s.points[i].x)),
                    (SharedString::from("y"), column(&|i| s.points[i].y)),
                    (SharedString::from("peer"), only(false)),
                    (SharedString::from("subject"), only(true)),
                    (SharedString::from("r"), radius.clone()),
                ],
            );
            view()
                .app_class(cls("gap-2"))
                .child(
                    plot()
                        .data(rows)
                        .x(key("x"))
                        .y(key("y"))
                        .x_scale(Some(Scale::Linear {
                            domain: Some(xd),
                            reverse: false,
                        }))
                        .y_scale(Some(Scale::Linear {
                            domain: Some(yd),
                            reverse: false,
                        }))
                        .interactive(false)
                        .accessibility_label(props.accessibility_label.get())
                        .app_class(cls("mr-12 mb-6 h-56"))
                        .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                        .child(
                            dot()
                                .value(key("peer"))
                                .r(DotRadius::Row(RowAccessor::key("r")))
                                .app_class(cls("fill-chart-3/50")),
                        )
                        .child(
                            dot()
                                .value(key("subject"))
                                .r(DotRadius::Row(RowAccessor::key("r")))
                                .app_class(cls("fill-primary")),
                        )
                        .child(plot_label().texts(texts))
                        .child(right_axis(move |v| axis_text(yk, v, locale)))
                        .child(
                            plot_axis()
                                .ticks(Some(4))
                                .format(Some(TickFormat::from_fn(move |v, _| {
                                    axis_text(xk, v, locale).into()
                                })))
                                .label_class(owned(format!("pt-2 {TICK}"))),
                        ),
                )
                .child(caption(format!("{} → · {} ↑", s.x.label, s.y.label)))
                .into_element()
        })
    })
}

/// The day's net flow large, the period's total, a bar per day (inflow and outflow in the price colors) and the
/// running total as a line on its own scale.
#[component]
pub fn MoneyFlow(props: MoneyFlowProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = research_labels(locale);
        props.snapshot.with(|s| {
            let n = s.net.len();
            let mut running = 0.0;
            let cumulative: Vec<f64> = s
                .net
                .iter()
                .map(|v| {
                    running += v;
                    running
                })
                .collect();
            let rows = Rows::from_columns(
                n,
                [
                    (SharedString::from("i"), (0..n).map(|i| i as f64).collect()),
                    (
                        SharedString::from("in"),
                        s.net
                            .iter()
                            .map(|v| if *v >= 0.0 { *v } else { f64::NAN })
                            .collect(),
                    ),
                    (
                        SharedString::from("out"),
                        s.net
                            .iter()
                            .map(|v| if *v < 0.0 { *v } else { f64::NAN })
                            .collect(),
                    ),
                    (SharedString::from("sum"), cumulative.clone()),
                ],
            );
            let signed_amount = |v: f64| {
                let t = currency_text(Some(v.abs()), locale);
                format!(
                    "{}{t}",
                    if v > 0.0 {
                        "+"
                    } else if v < 0.0 {
                        "−"
                    } else {
                        ""
                    }
                )
            };
            let today = s.net.last().copied();
            let total = cumulative.last().copied();
            let dates = s.dates.clone();
            view()
                .app_class(cls("gap-2"))
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap items-baseline gap-2"))
                        .child(caption(w.today_net))
                        .children(today.map(|v| {
                            text(signed_amount(v)).app_class(owned(format!(
                                "text-2xl font-semibold tabular-nums {}",
                                tone(Some(v), convention)
                            )))
                        }))
                        .child(caption(format!("{} {}", s.currency, (w.total)(n))))
                        .children(total.map(|v| {
                            text(signed_amount(v)).app_class(owned(format!(
                                "text-xs tabular-nums {}",
                                tone(Some(v), convention)
                            )))
                        })),
                )
                .child(
                    plot()
                        .data(rows)
                        .x_scale(Some(band(0.3, 0.05, 0.0, None)))
                        .y2_scale(Some(LinearScale::default()))
                        .interactive(false)
                        .accessibility_label(props.accessibility_label.get())
                        .app_class(cls("mr-12 mb-6 h-40"))
                        .child(grid().y(Some(vec![0.0])).app_class(cls("stroke-border")))
                        .child(
                            bar()
                                .value(key("in"))
                                .app_class(owned(fill(Direction::Up, convention))),
                        )
                        .child(
                            bar()
                                .value(key("out"))
                                .app_class(owned(fill(Direction::Down, convention))),
                        )
                        .child(
                            line()
                                .y(key("sum"))
                                .scale(ValueScale::Y2)
                                .curve(Curve::Linear)
                                .app_class(cls("stroke-primary stroke-2")),
                        )
                        .child(right_axis(move |v| currency_text(Some(v), locale)))
                        .child(date_axis(dates)),
                )
                .child(legend(vec![LegendEntry {
                    label: w.cumulative.into(),
                    color: series(0),
                    dashed: false,
                    delta: None,
                }]))
                .child(caption(w.bars_daily))
                .into_element()
        })
    })
}

/// The session's price line over a faint fill, the average price, the previous close dashed, and the volume below.
#[component]
pub fn Intraday(props: IntradayProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = research_labels(locale);
        props.snapshot.with(|s| {
            let n = s.times.len();
            let last = s.prices.iter().rev().flatten().next().copied();
            let change = last.map(|p| cents((p / s.previous_close - 1.0) * 100.0));
            let ink = tone(change, convention);
            let color = ink.trim_start_matches("text-");
            let rows = Rows::from_columns(
                n,
                [
                    (SharedString::from("i"), (0..n).map(|i| i as f64).collect()),
                    (SharedString::from("p"), nan(s.prices.iter().copied())),
                    (SharedString::from("base"), vec![s.previous_close; n]),
                    (
                        SharedString::from("avg"),
                        nan(s.averages.clone().unwrap_or_default()),
                    ),
                ],
            );
            let ticks: Vec<f64> = s
                .ticks
                .clone()
                .unwrap_or_default()
                .iter()
                .filter_map(|t| s.times.iter().position(|x| x == t).map(|i| i as f64))
                .collect();
            let times = s.times.clone();
            let seen = s
                .prices
                .iter()
                .chain(s.averages.iter().flatten())
                .flatten()
                .copied()
                .chain([s.previous_close]);
            let (lo, hi) = seen.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
                (a.min(v), b.max(v))
            });
            let pad = (hi - lo) * 0.08;
            let time_axis = move || {
                plot_axis()
                    .tick_values(Some(ticks.clone()))
                    .format(Some(TickFormat::from_fn(move |v, _| {
                        times.get(v as usize).cloned().unwrap_or_default()
                    })))
                    .label_class(owned(format!("pt-2 {TICK}")))
            };
            // The time axis sits under the lowest plot: the volume bars, or the price when there are none.
            let alone = s.volumes.is_none();
            let price_plot = plot()
                .data(rows)
                .x(key("i"))
                .x_scale(Some(Scale::Linear {
                    domain: Some([0.0, n.saturating_sub(1) as f64]),
                    reverse: false,
                }))
                .y_scale(Some(Scale::Linear {
                    domain: Some([lo - pad, hi + pad]),
                    reverse: false,
                }))
                .interactive(false)
                .accessibility_label(props.accessibility_label.get())
                .app_class(cls(if alone {
                    "mr-14 mb-6 h-40"
                } else {
                    "mr-14 h-40"
                }))
                .child(
                    area()
                        .y0(Some(nsh_base::plot::AreaY0::Row(RowAccessor::key("base"))))
                        .y1(key("p"))
                        .curve(Curve::Linear)
                        .app_class(owned(format!("fill-{color}/10"))),
                )
                .child(
                    line()
                        .y(key("base"))
                        .curve(Curve::Linear)
                        .app_class(cls("stroke-muted-foreground stroke-1"))
                        .inline_style(dash()),
                )
                .child(
                    line()
                        .y(key("avg"))
                        .curve(Curve::Linear)
                        .app_class(cls("stroke-chart-4 stroke-2")),
                )
                .child(
                    line()
                        .y(key("p"))
                        .curve(Curve::Linear)
                        .app_class(owned(format!("stroke-{color} stroke-2"))),
                )
                .child(right_axis(move |v| price_text(Some(cents(v)), locale)))
                .children(alone.then(time_axis.clone()));
            let volume = s.volumes.clone().map(|v| {
                let rows = Rows::from_columns(n, [(SharedString::from("v"), nan(v))]);
                plot()
                    .data(rows)
                    .x_scale(Some(band(0.2, 0.0, 0.0, None)))
                    .interactive(false)
                    .app_class(cls("mr-14 mb-6 h-12"))
                    .child(
                        bar()
                            .value(key("v"))
                            .app_class(cls("fill-muted-foreground/40")),
                    )
                    .child(time_axis())
            });
            view()
                .app_class(cls("gap-1"))
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap items-center gap-3"))
                        .children(last.map(|p| {
                            text(format!(
                                "{} {}",
                                price_text(Some(p), locale),
                                signed_percent(change, locale)
                            ))
                            .app_class(owned(format!("text-sm font-semibold tabular-nums {ink}")))
                        }))
                        .child(legend(vec![LegendEntry {
                            label: w.average.into(),
                            color: series(3),
                            dashed: false,
                            delta: None,
                        }]))
                        .child(caption(w.previous_close_dashed)),
                )
                .child(price_plot)
                .children(volume)
                .into_element()
        })
    })
}

/// The years of consecutive payments ending with the latest.
#[must_use]
pub fn streak(values: &[f64]) -> usize {
    values.iter().rev().take_while(|v| **v > 0.0).count()
}

/// A bar per year with its dividend above, the latest year in the accent, and a sentence on the yield and the
/// streak of payments.
#[component]
pub fn DividendHistory(props: DividendHistoryProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let w = research_labels(locale);
        props.snapshot.with(|s| {
            let n = s.years.len();
            let values: Vec<f64> = s.years.iter().map(|y| y.value).collect();
            let rows = Rows::from_columns(
                n,
                [
                    (
                        SharedString::from("old"),
                        values
                            .iter()
                            .enumerate()
                            .map(|(i, v)| if i + 1 < n { *v } else { f64::NAN })
                            .collect(),
                    ),
                    (
                        SharedString::from("new"),
                        values
                            .iter()
                            .enumerate()
                            .map(|(i, v)| if i + 1 == n { *v } else { f64::NAN })
                            .collect(),
                    ),
                ],
            );
            let texts = values
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    label_at(
                        price_text(Some(*v), locale),
                        i as f64,
                        *v,
                        format!(
                            "-translate-y-full pb-0.5 text-xs tabular-nums {}",
                            if i + 1 == n {
                                "font-semibold text-foreground"
                            } else {
                                "text-muted-foreground"
                            }
                        ),
                    )
                })
                .collect::<Vec<_>>();
            let names: Vec<SharedString> = s.years.iter().map(|y| y.label.clone()).collect();
            let mut sentence = (w.per_share)(&s.currency);
            if let Some(y) = s.yield_percent {
                sentence.push_str(&(w.yield_now)(&percent_text(Some(y), locale)));
            }
            let run = streak(&values);
            if run > 1 {
                sentence.push_str(&(w.streak)(run));
            }
            let top = values.iter().copied().fold(0.0, f64::max);
            view()
                .app_class(cls("gap-2"))
                .child(
                    plot()
                        .data(rows)
                        .x_scale(Some(band(0.4, 0.1, 0.0, Some(40.0))))
                        .y_scale(Some(Scale::Linear {
                            domain: Some([0.0, top * 1.15]),
                            reverse: false,
                        }))
                        .interactive(false)
                        .accessibility_label(props.accessibility_label.get())
                        .app_class(cls("mt-4 mb-6 h-40"))
                        .child(bar().value(key("old")).app_class(cls("fill-chart-1/30")))
                        .child(bar().value(key("new")).app_class(cls("fill-chart-1")))
                        .child(plot_label().texts(texts))
                        .child(
                            plot_axis()
                                .format(Some(TickFormat::from_fn(move |v, _| {
                                    names.get(v as usize).cloned().unwrap_or_default()
                                })))
                                .label_class(owned(format!("pt-2 {TICK}"))),
                        ),
                )
                .child(caption(sentence))
                .into_element()
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_multiple_is_placed_in_its_history() {
        let v = [
            Some(12.0),
            None,
            Some(15.0),
            Some(18.0),
            Some(24.0),
            Some(30.0),
        ];
        assert_eq!(cheaper_than(&v, 18.0), Some(40.0));
        assert_eq!(quantile(&v, 0.5), Some(18.0));
        assert_eq!(quantile(&v, 0.25), Some(15.0));
        assert_eq!(quantile(&[], 0.5), None);
    }

    #[test]
    fn a_streak_counts_back_from_the_latest_year() {
        assert_eq!(streak(&[1.0, 0.0, 1.2, 1.3]), 2);
        assert_eq!(streak(&[]), 0);
    }

    #[test]
    fn short_labels_carry_a_sign_when_asked() {
        assert_eq!(short(9.8, true, Locale::En), "+9.8");
        assert_eq!(short(-3.3, true, Locale::En), "−3.3");
        assert_eq!(short(53.9, false, Locale::En), "53.9");
    }
}
