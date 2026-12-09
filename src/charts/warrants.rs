//! Warrant and CBBC charts: one product's return across the underlying's moves, gearing against distance to the call
//! level, issuers' implied volatilities, and the CBBCs called on a day. Each is the body of its widget: the app's frame
//! holds the title and the date.

use nsh_base::plot::{
    AreaY0, Curve, DotRadius, PlotText, PlotTextAlign, Scale, TickFormat, area, dot, grid, line,
    plot, plot_axis, plot_label,
};
use nsh_core::{
    element::{RowAccessor, Rows},
    prelude::*,
};

use super::finance::{TICK, caption, cls, key, owned, right_axis};
use super::options::{ticks, xy_line};
use crate::base::{Locale, PriceConvention};
use crate::cards::data::{percent_text, price_text};
use crate::cards::options::decimals;
use crate::cards::portfolio::{signed_percent, tone};
use crate::cards::warrants::bet_token;
use crate::cards::warrants::labels::warrant_labels;
use crate::cards::warrants::spec::{
    CalledSnapshot, CbbcPayoffSnapshot, GearingSnapshot, IssuerVolSnapshot, WarrantKind,
};
use crate::core::format::{NO_VALUE, format_number};
use crate::core::warrants::{
    DistanceBucket, Horizon, PayoffTerms, RiskPoint, Scenario, distance_buckets,
    implied_settlement_level, is_called_at, max_residual_value, median, points_per_percent,
    scenario, value_at,
};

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
    CbbcPayoffProps,
    CbbcPayoffSnapshot,
    "Props of [`CbbcPayoff`]."
);
chart_props!(
    GearingScatterProps,
    GearingSnapshot,
    "Props of [`GearingScatter`]."
);
chart_props!(IssuerVolProps, IssuerVolSnapshot, "Props of [`IssuerVol`].");
chart_props!(CalledCbbcProps, CalledSnapshot, "Props of [`CalledCbbc`].");

fn terms(s: &CbbcPayoffSnapshot) -> PayoffTerms {
    PayoffTerms {
        kind: s.kind.core(),
        price: s.price,
        strike: s.strike,
        call_level: s.call_level,
        entitlement: s.entitlement,
        underlying_price: s.underlying_price,
    }
}

const MOVES: [f64; 5] = [-5.0, -2.0, 0.0, 2.0, 5.0];

/// A product's return per unit across the underlying's price (a CBBC today, a warrant at expiry), the range that calls
/// a CBBC shaded with the most its residual value can return, and what a move of 5% or 2% either way does.
#[component]
pub fn CbbcPayoff(props: CbbcPayoffProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = warrant_labels(locale);
        props.snapshot.with(|s| {
            let t = terms(s);
            let spot = s.underlying_price;
            let level = s.call_level.filter(|_| s.kind.cbbc());
            let reach = level
                .map_or(spot * 0.1, |c| (c - spot).abs() * 1.6)
                .max(spot * 0.06);
            let (lo, hi) = (spot - reach, spot + reach);
            let horizon = if s.kind.cbbc() {
                Horizon::Now
            } else {
                Horizon::Expiry
            };
            let xs: Vec<f64> = (0..=160)
                .map(|i| lo + (hi - lo) * f64::from(i) / 160.0)
                .collect();
            let pnl: Vec<f64> = xs
                .iter()
                .map(|x| {
                    if is_called_at(&t, *x) {
                        f64::NAN
                    } else {
                        value_at(&t, *x, horizon).map_or(f64::NAN, |v| (v / s.price - 1.0) * 100.0)
                    }
                })
                .collect();
            let best = (max_residual_value(&t) / s.price - 1.0) * 100.0;
            let (mut ylo, mut yhi) = pnl
                .iter()
                .filter(|v| v.is_finite())
                .fold((0.0f64, 0.0f64), |(a, b), v| (a.min(*v), b.max(*v)));
            ylo = ylo.min(-100.0);
            if level.is_some() {
                yhi = yhi.max(best);
            }
            let pad = (yhi - ylo) * 0.08;
            let (ylo, yhi) = (ylo - pad, yhi + pad);
            let zone: Vec<f64> = xs
                .iter()
                .map(|x| if is_called_at(&t, *x) { yhi } else { f64::NAN })
                .collect();
            let rows = Rows::from_columns(
                xs.len(),
                [
                    (SharedString::from("x"), xs.clone()),
                    (SharedString::from("p"), pnl),
                    (SharedString::from("zone"), zone),
                ],
            );
            let bull = s.kind.bullish();
            let mut marks = vec![
                PlotText::new((w.spot)(&price_text(Some(spot), locale)), spot, yhi)
                    .align(PlotTextAlign::Left)
                    .class(format!("pl-1 {TICK}")),
            ];
            let mut residual = None;
            if let Some(c) = level {
                let at = if bull { lo } else { c };
                marks.push(
                    PlotText::new(
                        if bull {
                            (w.called_below)(&price_text(Some(c), locale))
                        } else {
                            (w.called_above)(&price_text(Some(c), locale))
                        },
                        at,
                        yhi,
                    )
                    .align(PlotTextAlign::Left)
                    .class("pl-1.5 pt-1 text-xs font-semibold text-warning".to_owned()),
                );
                let (from, to) = if bull { (lo, c) } else { (c, hi) };
                residual = Some(xy_line(
                    &[(from, best), (to, best)],
                    "stroke-warning stroke-2".to_owned(),
                    true,
                ));
            }
            let tiles = MOVES.iter().map(|m| {
                let (head, figure, class, under) = match scenario(&t, *m) {
                    Scenario::Live {
                        underlying,
                        pnl_percent,
                        ..
                    } => (
                        if *m == 0.0 {
                            w.flat.to_owned()
                        } else {
                            (w.if_moves)(*m)
                        },
                        signed_percent(Some(pnl_percent.round()), locale),
                        tone(Some(pnl_percent.round()), convention).to_owned(),
                        price_text(Some((underlying * 100.0).round() / 100.0), locale),
                    ),
                    Scenario::Called { residual_max, .. } => (
                        (w.if_moves)(*m),
                        w.called.to_owned(),
                        "text-warning".to_owned(),
                        (w.at_most)(&decimals(Some(residual_max), 3, locale)),
                    ),
                };
                view()
                    .app_class(cls(
                        "min-w-24 flex-1 basis-0 gap-0.5 rounded-lg bg-muted px-2.5 py-2",
                    ))
                    .child(
                        text(head)
                            .number_of_lines(1)
                            .app_class(cls("text-xs text-muted-foreground")),
                    )
                    .child(text(figure).number_of_lines(1).app_class(owned(format!(
                        "text-base font-semibold tabular-nums {class}"
                    ))))
                    .child(
                        text(under)
                            .number_of_lines(1)
                            .app_class(cls("text-xs tabular-nums text-muted-foreground")),
                    )
            });
            let ratio = format_number((1.0 / s.entitlement).round(), locale.format());
            let mut note = (w.per_unit)(&format!("{ratio} : 1"));
            if let Some(p) = points_per_percent(&t) {
                note.push(' ');
                note.push_str(&(w.points_per_percent)(&decimals(Some(p), 2, locale)));
            }
            let line_class = format!("stroke-{} stroke-2", bet_token(s.kind, convention));
            view()
                .app_class(cls("gap-3"))
                .child(
                    plot()
                        .data(rows)
                        .x(key("x"))
                        .x_scale(Some(Scale::Linear {
                            domain: Some([lo, hi]),
                            reverse: false,
                        }))
                        .y_scale(Some(Scale::Linear {
                            domain: Some([ylo, yhi]),
                            reverse: false,
                        }))
                        .interactive(false)
                        .accessibility_label(props.accessibility_label.get())
                        .app_class(cls("mr-14 mb-6 h-52"))
                        .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                        .child(
                            area()
                                .y0(Some(AreaY0::Value(ylo)))
                                .y1(key("zone"))
                                .curve(Curve::Linear)
                                .hover_dot_class(cls("hidden"))
                                .app_class(cls("fill-warning/10")),
                        )
                        .child(xy_line(
                            &[(lo, 0.0), (hi, 0.0)],
                            "stroke-muted-foreground stroke-1".to_owned(),
                            false,
                        ))
                        .child(xy_line(
                            &[(spot, ylo), (spot, yhi)],
                            "stroke-primary stroke-1".to_owned(),
                            true,
                        ))
                        .children(residual)
                        .child(
                            line()
                                .y(key("p"))
                                .curve(Curve::Linear)
                                .app_class(owned(line_class)),
                        )
                        .child(plot_label().texts(marks))
                        .child(right_axis(move |v| signed_percent(Some(v.round()), locale)))
                        .child(
                            plot_axis()
                                .tick_values(Some(ticks(lo, hi, 5.0)))
                                .format(Some(TickFormat::from_fn(move |v, _| {
                                    price_text(Some(v), locale).into()
                                })))
                                .label_class(owned(format!("pt-2 {TICK}"))),
                        ),
                )
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap gap-2"))
                        .children(tiles.collect::<Vec<_>>()),
                )
                .child(caption(note))
                .into_element()
        })
    })
}

/// A bucket's name: `<1%`, `1–2%`, `≥10%`.
fn bucket_name(b: &DistanceBucket) -> String {
    let n = |v: f64| format_number(v, crate::core::format::Locale::En);
    match b.label_to {
        Some(to) if b.label_from == 0.0 => format!("<{}%", n(to)),
        Some(to) => format!("{}–{}%", n(b.label_from), n(to)),
        None => format!("≥{}%", n(b.label_from)),
    }
}

/// The share of the x axis the scatter shows: distances past this sit on its edge.
const FAR: f64 = 15.0;

/// Each CBBC as a dot: distance to its call level across, effective gearing up, size by today's turnover, bulls and
/// bears in their colors; the 2% nearest the call level shaded. Beside it, the CBBCs bucketed by distance with counts,
/// median gearing and share of turnover.
#[component]
pub fn GearingScatter(props: GearingScatterProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = warrant_labels(locale);
        props.snapshot.with(|s| {
            let n = s.points.len();
            let largest = s.points.iter().map(|p| p.turnover).fold(0.0, f64::max);
            let xs: Vec<f64> = s
                .points
                .iter()
                .map(|p| p.distance_percent.min(FAR))
                .collect();
            let yhi = s.points.iter().map(|p| p.gearing.abs()).fold(1.0, f64::max) * 1.1;
            let only = |bull: bool| -> Vec<f64> {
                s.points
                    .iter()
                    .map(|p| {
                        if p.kind.bullish() == bull {
                            p.gearing.abs()
                        } else {
                            f64::NAN
                        }
                    })
                    .collect()
            };
            let radius: Vec<f64> = s
                .points
                .iter()
                .map(|p| {
                    if largest > 0.0 {
                        2.5 + 6.0 * (p.turnover / largest).sqrt()
                    } else {
                        3.0
                    }
                })
                .collect();
            let rows = Rows::from_columns(
                n,
                [
                    (SharedString::from("x"), xs),
                    (SharedString::from("bull"), only(true)),
                    (SharedString::from("bear"), only(false)),
                    (SharedString::from("r"), radius),
                ],
            );
            let zone = Rows::from_columns(
                2,
                [
                    (SharedString::from("x"), vec![0.0, 2.0]),
                    (SharedString::from("y"), vec![yhi, yhi]),
                ],
            );
            let up = bet_token(WarrantKind::BullCbbc, convention);
            let down = bet_token(WarrantKind::BearCbbc, convention);
            let swatch = |token: &str, label: &'static str| {
                view()
                    .app_class(cls("flex-row items-center gap-1"))
                    .child(
                        view().app_class(owned(format!("h-2.5 w-2.5 rounded-full bg-{token}/60"))),
                    )
                    .child(text(label).app_class(cls("text-xs text-muted-foreground")))
            };
            let points: Vec<RiskPoint> = s
                .points
                .iter()
                .map(|p| RiskPoint {
                    bull: p.kind.bullish(),
                    distance_percent: p.distance_percent,
                    gearing: p.gearing.abs(),
                    turnover: p.turnover,
                })
                .collect();
            let buckets = distance_buckets(&points);
            let cell = |content: String, grow: f32, class: String| {
                text(content)
                    .number_of_lines(1)
                    .flex_grow(grow)
                    .basis(px(0.0))
                    .app_class(owned(format!("text-right text-sm tabular-nums {class}")))
            };
            let head = |label: &'static str, grow: f32| {
                text(label)
                    .number_of_lines(1)
                    .flex_grow(grow)
                    .basis(px(0.0))
                    .app_class(cls("text-right text-xs font-medium text-muted-foreground"))
            };
            let table = view()
                .app_class(cls("gap-0"))
                .child(
                    view()
                        .app_class(cls("flex-row gap-2 border-b border-border pb-1.5"))
                        .child(head(w.distance, 1.2))
                        .child(head(w.bull, 0.8))
                        .child(head(w.bear, 0.8))
                        .child(head(w.median_gearing, 1.2))
                        .child(head(w.turnover_share, 1.1)),
                )
                .children(
                    buckets
                        .iter()
                        .map(|b| {
                            view()
                                .app_class(cls("flex-row gap-2 border-b border-border py-1.5"))
                                .child(cell(bucket_name(b), 1.2, "text-foreground".to_owned()))
                                .child(cell(b.bull_count.to_string(), 0.8, format!("text-{up}")))
                                .child(cell(b.bear_count.to_string(), 0.8, format!("text-{down}")))
                                .child(cell(
                                    b.median_gearing.map_or_else(
                                        || NO_VALUE.to_owned(),
                                        |g| decimals(Some(g), 1, locale),
                                    ),
                                    1.2,
                                    "text-foreground".to_owned(),
                                ))
                                .child(cell(
                                    b.turnover_share_percent.map_or_else(
                                        || NO_VALUE.to_owned(),
                                        |v| percent_text(Some(v.round()), locale),
                                    ),
                                    1.1,
                                    "font-semibold text-foreground".to_owned(),
                                ))
                        })
                        .collect::<Vec<_>>(),
                );
            let hottest = buckets
                .iter()
                .filter_map(|b| b.turnover_share_percent.map(|v| (b, v)))
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(b, v)| (w.hottest)(&bucket_name(b), &percent_text(Some(v.round()), locale)));
            view()
                .app_class(cls("flex-row flex-wrap items-start gap-5"))
                .child(
                    view()
                        .app_class(cls("min-w-80 flex-1 gap-2"))
                        .child(
                            view()
                                .app_class(cls("flex-row flex-wrap items-center gap-3"))
                                .child(swatch(&up, w.bull))
                                .child(swatch(&down, w.bear))
                                .child(
                                    text(w.bigger_dot)
                                        .app_class(cls("text-xs text-muted-foreground")),
                                ),
                        )
                        .child(
                            plot()
                                .data(rows)
                                .x(key("x"))
                                .x_scale(Some(Scale::Linear {
                                    domain: Some([0.0, FAR]),
                                    reverse: false,
                                }))
                                .y_scale(Some(Scale::Linear {
                                    domain: Some([0.0, yhi]),
                                    reverse: false,
                                }))
                                .interactive(false)
                                .accessibility_label(props.accessibility_label.get())
                                .app_class(cls("mr-10 mb-6 h-64"))
                                .child(grid().ticks(Some(5)).app_class(cls("stroke-border")))
                                .child(
                                    area()
                                        .data(Some(zone))
                                        .x(key("x"))
                                        .y0(Some(AreaY0::Value(0.0)))
                                        .y1(key("y"))
                                        .curve(Curve::Linear)
                                        .hover_dot_class(cls("hidden"))
                                        .app_class(cls("fill-warning/10")),
                                )
                                .child(
                                    dot()
                                        .value(key("bull"))
                                        .r(DotRadius::Row(RowAccessor::key("r")))
                                        .app_class(owned(format!("fill-{up}/50"))),
                                )
                                .child(
                                    dot()
                                        .value(key("bear"))
                                        .r(DotRadius::Row(RowAccessor::key("r")))
                                        .app_class(owned(format!("fill-{down}/50"))),
                                )
                                .child(plot_label().texts(vec![
                                        PlotText::new(w.danger_zone.to_owned(), 2.0, yhi)
                                            .align(PlotTextAlign::Left)
                                            .class(
                                                "pl-1.5 pt-1 text-xs font-semibold text-warning"
                                                    .to_owned(),
                                            ),
                                    ]))
                                .child(right_axis(move |v| decimals(Some(v), 0, locale)))
                                .child(
                                    plot_axis()
                                        .tick_values(Some(vec![0.0, 2.0, 5.0, 10.0, FAR]))
                                        .format(Some(TickFormat::from_fn(move |v, _| {
                                            if v >= FAR {
                                                format!("≥{v}%")
                                            } else {
                                                format!("{v}%")
                                            }
                                            .into()
                                        })))
                                        .label_class(owned(format!("pt-2 {TICK}"))),
                                ),
                        )
                        .child(caption(format!("{} → · {} ↑", w.distance, w.gearing_axis))),
                )
                .child(
                    view()
                        .app_class(cls("w-80 gap-3"))
                        .child(table)
                        .children(hottest.map(caption)),
                )
                .into_element()
        })
    })
}

/// Each issuer's implied volatilities on the underlying as a line from lowest to highest with the median as a dot,
/// cheapest first, against the underlying's historical volatility.
#[component]
pub fn IssuerVol(props: IssuerVolProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let w = warrant_labels(locale);
        props.snapshot.with(|s| {
            let mut issuers: Vec<_> = s.issuers.iter().collect();
            issuers.sort_by(|a, b| a.median_percent.total_cmp(&b.median_percent));
            let n = issuers.len();
            let lo = issuers
                .iter()
                .map(|i| i.low_percent)
                .chain(s.historical_vol_percent)
                .fold(f64::INFINITY, f64::min);
            let hi = issuers
                .iter()
                .map(|i| i.high_percent)
                .chain(s.historical_vol_percent)
                .fold(f64::NEG_INFINITY, f64::max);
            if !lo.is_finite() {
                return view().into_element();
            }
            let pad = ((hi - lo) * 0.08).max(0.5);
            let (lo, hi) = (lo - pad, hi + pad);
            let ys: Vec<f64> = (0..n).map(|i| i as f64).collect();
            let rows = Rows::from_columns(
                n,
                [
                    (
                        SharedString::from("x"),
                        issuers.iter().map(|i| i.median_percent).collect(),
                    ),
                    (SharedString::from("y"), ys),
                ],
            );
            let pct = |v: f64| percent_text(Some(v), locale);
            let mut marks: Vec<PlotText> = issuers
                .iter()
                .enumerate()
                .flat_map(|(i, v)| {
                    [
                        PlotText::new(v.issuer.to_string(), lo, i as f64)
                            .align(PlotTextAlign::Right)
                            .class("-translate-y-1/2 pr-3 text-sm text-foreground".to_owned()),
                        PlotText::new(
                            (w.issuer_row)(v.count, &pct(v.median_percent)),
                            hi,
                            i as f64,
                        )
                        .align(PlotTextAlign::Left)
                        .class(format!("-translate-y-1/2 pl-3 {TICK}")),
                    ]
                })
                .collect();
            let top = -0.8;
            let mut hv_line = None;
            if let Some(hv) = s.historical_vol_percent {
                marks.push(
                    PlotText::new((w.historical_vol)(&pct(hv)), hv, top)
                        .align(PlotTextAlign::Left)
                        .class("-translate-y-1/2 pl-1 text-xs text-foreground".to_owned()),
                );
                hv_line = Some(xy_line(
                    &[(hv, top), (hv, n as f64 - 0.4)],
                    "stroke-foreground stroke-1".to_owned(),
                    true,
                ));
            }
            let ranges = issuers.iter().enumerate().map(|(i, v)| {
                xy_line(
                    &[(v.low_percent, i as f64), (v.high_percent, i as f64)],
                    "stroke-muted-foreground stroke-2".to_owned(),
                    false,
                )
            });
            let height = 40 + 30 * n;
            view()
                .app_class(cls("gap-2"))
                .child(
                    plot()
                        .data(rows)
                        .x(key("x"))
                        .y(key("y"))
                        .x_scale(Some(Scale::Linear {
                            domain: Some([lo, hi]),
                            reverse: false,
                        }))
                        .y_scale(Some(Scale::Linear {
                            domain: Some([top - 0.4, n as f64 - 0.4]),
                            reverse: true,
                        }))
                        .interactive(false)
                        .accessibility_label(props.accessibility_label.get())
                        .app_class(owned(format!("ml-14 mr-24 mb-6 h-[{height}px]")))
                        .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                        .children(ranges.collect::<Vec<_>>())
                        .children(hv_line)
                        .child(
                            dot()
                                .value(key("y"))
                                .r(DotRadius::Points(Points(5.0)))
                                .app_class(cls("fill-primary stroke-card stroke-2")),
                        )
                        .child(plot_label().texts(marks))
                        .child(
                            plot_axis()
                                .ticks(Some(4))
                                .format(Some(TickFormat::from_fn(move |v, _| {
                                    percent_text(Some(v.round()), locale).into()
                                })))
                                .label_class(owned(format!("pt-2 {TICK}"))),
                        ),
                )
                .child(caption(w.iv_note))
                .into_element()
        })
    })
}

/// The settlement levels implied by the called CBBCs that paid a residual value, and their median.
fn implied_settlement(s: &CalledSnapshot) -> Option<f64> {
    let levels: Vec<f64> = s
        .items
        .iter()
        .filter_map(|i| {
            implied_settlement_level(i.kind.core(), i.strike, i.entitlement, i.residual_value?)
        })
        .collect();
    median(&levels)
}

/// The CBBCs called on a day as dots at their call levels, stacked where they share one: filled when a residual value
/// was paid, hollow when not; the settlement level those values imply drawn as a line; and the paid values listed.
#[component]
pub fn CalledCbbc(props: CalledCbbcProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = warrant_labels(locale);
        props.snapshot.with(|s| {
            let mut items: Vec<_> = s.items.iter().collect();
            items.sort_by(|a, b| a.call_level.total_cmp(&b.call_level));
            let n = items.len();
            let mut stack: Vec<(f64, usize)> = Vec::new();
            let heights: Vec<f64> = items
                .iter()
                .map(|i| {
                    let k = match stack.iter_mut().find(|(l, _)| *l == i.call_level) {
                        Some(entry) => {
                            entry.1 += 1;
                            entry.1
                        }
                        None => {
                            stack.push((i.call_level, 0));
                            0
                        }
                    };
                    k as f64
                })
                .collect();
            let tallest = heights.iter().copied().fold(0.0, f64::max);
            let settlement = implied_settlement(s);
            let (lo, hi) = items
                .iter()
                .map(|i| i.call_level)
                .chain(settlement)
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
                    (a.min(v), b.max(v))
                });
            if !lo.is_finite() {
                return view().into_element();
            }
            let pad = ((hi - lo) * 0.08).max(hi * 0.001);
            let (lo, hi) = (lo - pad, hi + pad);
            let mask = |bull: bool, paid: bool| -> Vec<f64> {
                items
                    .iter()
                    .zip(&heights)
                    .map(|(i, h)| {
                        if i.kind.bullish() == bull
                            && i.residual_value.is_some_and(|v| v > 0.0) == paid
                        {
                            *h
                        } else {
                            f64::NAN
                        }
                    })
                    .collect()
            };
            let rows = Rows::from_columns(
                n,
                [
                    (
                        SharedString::from("x"),
                        items.iter().map(|i| i.call_level).collect(),
                    ),
                    (SharedString::from("bull_paid"), mask(true, true)),
                    (SharedString::from("bull_none"), mask(true, false)),
                    (SharedString::from("bear_paid"), mask(false, true)),
                    (SharedString::from("bear_none"), mask(false, false)),
                ],
            );
            let up = bet_token(WarrantKind::BullCbbc, convention);
            let down = bet_token(WarrantKind::BearCbbc, convention);
            let series = |name: &'static str, class: String| {
                dot()
                    .value(key(name))
                    .r(DotRadius::Points(Points(5.0)))
                    .app_class(owned(class))
            };
            let top = tallest + 1.6;
            let mut marks = Vec::new();
            let mut settle_line = None;
            if let Some(v) = settlement {
                marks.push(
                    PlotText::new((w.settlement)(&price_text(Some(v.round()), locale)), v, top)
                        .align(PlotTextAlign::Left)
                        .class("pl-1.5 pt-0.5 text-xs font-semibold text-foreground".to_owned()),
                );
                settle_line = Some(xy_line(
                    &[(v, -0.6), (v, top)],
                    "stroke-primary stroke-2".to_owned(),
                    false,
                ));
            }
            let bulls = items.iter().filter(|i| i.kind.bullish()).count();
            let paid: Vec<_> = items
                .iter()
                .filter(|i| i.residual_value.is_some())
                .collect();
            let row = |a: String, b: String, c: String, header: bool| {
                let class = if header {
                    "text-xs font-medium text-muted-foreground"
                } else {
                    "text-sm tabular-nums text-foreground"
                };
                view()
                    .app_class(cls(if header {
                        "flex-row gap-3 border-b border-border pb-1.5"
                    } else {
                        "flex-row gap-3 border-b border-border py-1.5"
                    }))
                    .child(text(a).flex_grow(1.0).basis(px(0.0)).app_class(cls(class)))
                    .child(
                        text(b)
                            .flex_grow(1.0)
                            .basis(px(0.0))
                            .app_class(owned(format!("text-right {class}"))),
                    )
                    .child(
                        text(c)
                            .flex_grow(1.0)
                            .basis(px(0.0))
                            .app_class(owned(format!("text-right {class}"))),
                    )
            };
            view()
                .app_class(cls("gap-3"))
                .child(caption(format!(
                    "{} · {}",
                    s.date,
                    (w.called_count)(bulls, n - bulls)
                )))
                .child(
                    plot()
                        .data(rows)
                        .x(key("x"))
                        .x_scale(Some(Scale::Linear {
                            domain: Some([lo, hi]),
                            reverse: false,
                        }))
                        .y_scale(Some(Scale::Linear {
                            domain: Some([-0.6, top]),
                            reverse: false,
                        }))
                        .interactive(false)
                        .accessibility_label(props.accessibility_label.get())
                        .app_class(owned(format!(
                            "mx-2 mb-6 h-[{}px]",
                            60 + 16 * (tallest as usize + 1)
                        )))
                        .children(settle_line)
                        .child(series(
                            "bull_paid",
                            format!("fill-{up} stroke-{up} stroke-2"),
                        ))
                        .child(series(
                            "bull_none",
                            format!("fill-card stroke-{up} stroke-2"),
                        ))
                        .child(series(
                            "bear_paid",
                            format!("fill-{down} stroke-{down} stroke-2"),
                        ))
                        .child(series(
                            "bear_none",
                            format!("fill-card stroke-{down} stroke-2"),
                        ))
                        .child(plot_label().texts(marks))
                        .child(
                            plot_axis()
                                .tick_values(Some(ticks(lo, hi, 4.0)))
                                .format(Some(TickFormat::from_fn(move |v, _| {
                                    price_text(Some(v), locale).into()
                                })))
                                .label_class(owned(format!("pt-2 {TICK}"))),
                        ),
                )
                .child(
                    view()
                        .child(row(
                            w.code.to_owned(),
                            w.call_level.to_owned(),
                            w.residual.to_owned(),
                            true,
                        ))
                        .children(
                            paid.iter()
                                .map(|i| {
                                    row(
                                        i.code.to_string(),
                                        price_text(Some(i.call_level), locale),
                                        decimals(i.residual_value, 4, locale),
                                        false,
                                    )
                                })
                                .collect::<Vec<_>>(),
                        ),
                )
                .child(caption(w.filled_note))
                .into_element()
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buckets_are_named_by_their_edges() {
        let b = |from: f64, to: Option<f64>| DistanceBucket {
            label_from: from,
            label_to: to,
            bull_count: 0,
            bear_count: 0,
            bull_turnover: 0.0,
            bear_turnover: 0.0,
            median_gearing: None,
            turnover_share_percent: None,
        };
        assert_eq!(bucket_name(&b(0.0, Some(1.0))), "<1%");
        assert_eq!(bucket_name(&b(3.0, Some(5.0))), "3–5%");
        assert_eq!(bucket_name(&b(10.0, None)), "≥10%");
    }
}
