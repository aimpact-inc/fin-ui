//! Option charts: implied volatility by strike (or at the money by expiry), open interest by strike with the max
//! pain level, and a strategy's profit and loss at expiry and today. Each is the body of its widget: the app's frame
//! holds the title and the date.

use nsh_base::plot::{
    AreaY0, BarBase, Curve, PlotText, PlotTextAlign, Scale, TickFormat, area, bar, grid, line,
    plot, plot_axis, plot_label,
};
use nsh_core::{
    element::{Rows, Style as ElementStyle},
    prelude::*,
};

use super::finance::{
    LegendEntry, TICK, band, caption, cls, dash, key, legend, owned, right_axis, series,
};
use crate::base::{Locale, PriceConvention, direction_class, segmented};
use crate::cards::data::{count_text, percent_text, price_text};
use crate::cards::options::expiry_label;
use crate::cards::options::labels::option_labels;
use crate::cards::options::spec::{
    LegInstrument, OptionChainSnapshot, StrategySnapshot, VolSmileSnapshot,
};
use crate::core::format::{Direction, format_money};
use crate::core::options::{
    Instrument, Leg, OptionKind, max_pain, payoff_at_expiry, probability_of_profit,
    strategy_summary, strategy_value_now,
};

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
    VolSmileProps,
    VolSmileSnapshot,
    "The props of [`VolSmile`]."
);
chart_props!(
    OpenInterestProps,
    OptionChainSnapshot,
    "The props of [`OpenInterest`]."
);
chart_props!(
    StrategyPayoffProps,
    StrategySnapshot,
    "The props of [`StrategyPayoff`]."
);

/// A line through `(x, y)` points in `class`, dashed when asked.
pub(crate) fn xy_line(points: &[(f64, f64)], class: String, dashed: bool) -> AnyElement {
    let rows = Rows::from_columns(
        points.len(),
        [
            (
                SharedString::from("x"),
                points.iter().map(|p| p.0).collect(),
            ),
            (
                SharedString::from("y"),
                points.iter().map(|p| p.1).collect(),
            ),
        ],
    );
    line()
        .data(Some(rows))
        .x(key("x"))
        .y(key("y"))
        .curve(Curve::Linear)
        .app_class(owned(class))
        .inline_style(if dashed {
            dash()
        } else {
            ElementStyle::default()
        })
        .into_element()
}

/// The fill token of a rise or a fall.
pub(crate) fn fill(direction: Direction, convention: PriceConvention) -> String {
    direction_class(Some(direction), convention).replace("text-", "")
}

/// Round ticks over `[lo, hi]`, about `count` of them.
pub(crate) fn ticks(lo: f64, hi: f64, count: f64) -> Vec<f64> {
    let raw = (hi - lo) / count;
    let pow = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .map(|m| m * pow)
        .find(|s| *s >= raw)
        .unwrap_or(10.0 * pow);
    let mut v = (lo / step).ceil() * step;
    let mut out = Vec::new();
    while v <= hi + step * 1e-9 {
        out.push(v);
        v += step;
    }
    out
}

/// Implied volatility at `x` along a curve's known points, linearly between them.
#[must_use]
pub fn iv_at(strikes: &[f64], iv: &[Option<f64>], x: f64) -> Option<f64> {
    let known: Vec<(f64, f64)> = strikes
        .iter()
        .zip(iv)
        .filter_map(|(k, v)| v.map(|v| (*k, v)))
        .collect();
    let i = known.iter().position(|(k, _)| *k >= x)?;
    if i == 0 {
        return (known[0].0 == x).then_some(known[0].1);
    }
    let (k0, v0) = known[i - 1];
    let (k1, v1) = known[i];
    Some(v0 + (v1 - v0) * (x - k0) / (k1 - k0))
}

const BY_STRIKE: usize = 0;

/// Implied volatility by strike, one line per expiry (the nearest solid in the accent, later ones in series colors,
/// the last dashed), with the underlying's price marked; or switched to at-the-money volatility by expiry, the term
/// structure.
#[component]
pub fn VolSmile(props: VolSmileProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let mode = signal(BY_STRIKE);
    let switch = dynamic(move || {
        let w = option_labels(props.locale.get());
        segmented(
            [w.by_strike, w.by_expiry]
                .into_iter()
                .map(SharedString::from)
                .enumerate(),
            mode,
        )
    });
    let body = dynamic(move || {
        let locale = props.locale.get();
        let w = option_labels(locale);
        props.snapshot.with(|s| {
            let pct = move |v: f64| percent_text(Some((v * 10.0).round() / 10.0), locale);
            if mode.get() == BY_STRIKE {
                let all: Vec<f64> = s
                    .curves
                    .iter()
                    .flat_map(|c| c.strikes.iter().copied())
                    .collect();
                let (lo, hi) = all
                    .iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
                        (a.min(*v), b.max(*v))
                    });
                let ivs: Vec<f64> = s
                    .curves
                    .iter()
                    .flat_map(|c| c.iv_percent.iter().flatten().copied())
                    .collect();
                let (vlo, vhi) = ivs
                    .iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
                        (a.min(*v), b.max(*v))
                    });
                let pad = (vhi - vlo) * 0.1;
                let last = s.curves.len().saturating_sub(1);
                let lines: Vec<AnyElement> = s
                    .curves
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        let pts: Vec<(f64, f64)> = c
                            .strikes
                            .iter()
                            .zip(&c.iv_percent)
                            .filter_map(|(k, v)| v.map(|v| (*k, v)))
                            .collect();
                        let color = if i == 0 { "primary" } else { series(i) };
                        xy_line(&pts, format!("stroke-{color} stroke-2"), i == last && i > 0)
                    })
                    .collect();
                let entries = s
                    .curves
                    .iter()
                    .enumerate()
                    .map(|(i, c)| LegendEntry {
                        label: expiry_label(&c.expiry, c.days, locale).to_string(),
                        color: if i == 0 { "primary" } else { series(i) },
                        dashed: i == last && i > 0,
                        delta: None,
                    })
                    .collect();
                let spot = s.spot;
                let marks = vec![
                    PlotText::new((w.spot)(&price_text(Some(spot), locale)), spot, vhi + pad)
                        .align(PlotTextAlign::Left)
                        .class(format!("pl-1 {TICK}")),
                ];
                let tick_values = ticks(lo, hi, 5.0);
                view()
                    .app_class(cls("gap-2"))
                    .child(legend(entries))
                    .child(
                        plot()
                            .x_scale(Some(Scale::Linear {
                                domain: Some([lo, hi]),
                                reverse: false,
                            }))
                            .y_scale(Some(Scale::Linear {
                                domain: Some([vlo - pad, vhi + pad]),
                                reverse: false,
                            }))
                            .interactive(false)
                            .accessibility_label(props.accessibility_label.get())
                            .app_class(cls("mr-14 mb-6 h-48"))
                            .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                            .child(xy_line(
                                &[(spot, vlo - pad), (spot, vhi + pad)],
                                "stroke-muted-foreground stroke-1".to_owned(),
                                true,
                            ))
                            .children(lines)
                            .child(plot_label().texts(marks))
                            .child(right_axis(pct))
                            .child(
                                plot_axis()
                                    .tick_values(Some(tick_values))
                                    .format(Some(TickFormat::from_fn(move |v, _| {
                                        price_text(Some(v), locale).into()
                                    })))
                                    .label_class(owned(format!("pt-2 {TICK}"))),
                            ),
                    )
                    .into_element()
            } else {
                let pts: Vec<(f64, f64)> = s
                    .curves
                    .iter()
                    .filter_map(|c| {
                        iv_at(&c.strikes, &c.iv_percent, s.spot).map(|v| (f64::from(c.days), v))
                    })
                    .collect();
                let (vlo, vhi) = pts
                    .iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| {
                        (a.min(p.1), b.max(p.1))
                    });
                let pad = ((vhi - vlo) * 0.2).max(0.5);
                let dmax = pts.last().map_or(1.0, |p| p.0);
                let names: Vec<(f64, SharedString)> = s
                    .curves
                    .iter()
                    .map(|c| {
                        (
                            f64::from(c.days),
                            c.expiry.get(5..10).unwrap_or(&c.expiry).to_owned().into(),
                        )
                    })
                    .collect();
                let rows = Rows::from_columns(
                    pts.len(),
                    [
                        (SharedString::from("x"), pts.iter().map(|p| p.0).collect()),
                        (SharedString::from("y"), pts.iter().map(|p| p.1).collect()),
                    ],
                );
                let values = pts
                    .iter()
                    .map(|(x, y)| {
                        PlotText::new(pct(*y), *x, *y)
                            .align(PlotTextAlign::Center)
                            .class(format!("-translate-y-full pb-1 {TICK}"))
                    })
                    .collect::<Vec<_>>();
                view()
                    .app_class(cls("gap-2"))
                    .child(caption(w.at_the_money))
                    .child(
                        plot()
                            .data(rows)
                            .x(key("x"))
                            .y(key("y"))
                            .x_scale(Some(Scale::Linear {
                                domain: Some([0.0, dmax * 1.05]),
                                reverse: false,
                            }))
                            .y_scale(Some(Scale::Linear {
                                domain: Some([vlo - pad, vhi + pad]),
                                reverse: false,
                            }))
                            .interactive(false)
                            .accessibility_label(props.accessibility_label.get())
                            .app_class(cls("mr-14 mt-4 mb-6 h-48"))
                            .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                            .child(
                                line()
                                    .curve(Curve::Linear)
                                    .dot(true)
                                    .dot_class(cls("size-2 rounded-full bg-primary"))
                                    .app_class(cls("stroke-primary stroke-2")),
                            )
                            .child(plot_label().texts(values))
                            .child(right_axis(pct))
                            .child(
                                plot_axis()
                                    .tick_values(Some(names.iter().map(|n| n.0).collect()))
                                    .format(Some(TickFormat::from_fn(move |v, _| {
                                        names
                                            .iter()
                                            .find(|n| (n.0 - v).abs() < 0.5)
                                            .map(|n| n.1.clone())
                                            .unwrap_or_default()
                                    })))
                                    .label_class(owned(format!("pt-2 {TICK}"))),
                            ),
                    )
                    .into_element()
            }
        })
    });
    view()
        .app_class(cls("gap-2"))
        .child(view().app_class(cls("flex-row")).child(switch))
        .child(body)
}

const OPEN_INTEREST: usize = 0;

/// Open interest (or today's volume) by strike for one expiry: calls up in a rise's color, puts down in a fall's,
/// the max pain strike marked and named.
#[component]
pub fn OpenInterest(props: OpenInterestProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let expiry = signal(0usize);
    let metric = signal(OPEN_INTEREST);
    let switches = dynamic(move || {
        let locale = props.locale.get();
        let w = option_labels(locale);
        props.snapshot.with(|s| {
            (!s.expiries.is_empty()).then(|| {
                view()
                    .app_class(cls("flex-row flex-wrap items-center gap-3"))
                    .child(segmented(
                        s.expiries
                            .iter()
                            .enumerate()
                            .map(|(i, e)| (i, expiry_label(&e.date, e.days, locale))),
                        expiry,
                    ))
                    .child(view().app_class(cls("flex-1")))
                    .child(segmented(
                        [w.open_interest, w.volume]
                            .into_iter()
                            .map(SharedString::from)
                            .enumerate(),
                        metric,
                    ))
            })
        })
    });
    let chart = dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = option_labels(locale);
        props.snapshot.with(|s| {
            let at = expiry.get().min(s.expiries.len().saturating_sub(1));
            let Some(chosen) = s.expiries.get(at) else {
                return view().into_element();
            };
            let pick = |q: Option<&crate::cards::options::spec::OptionQuote>| {
                q.and_then(|q| {
                    if metric.get() == OPEN_INTEREST {
                        q.open_interest
                    } else {
                        q.volume
                    }
                })
                .unwrap_or(0.0)
            };
            let strikes: Vec<f64> = chosen.rows.iter().map(|r| r.strike).collect();
            let calls: Vec<f64> = chosen.rows.iter().map(|r| pick(r.call.as_ref())).collect();
            let puts: Vec<f64> = chosen.rows.iter().map(|r| pick(r.put.as_ref())).collect();
            let call_oi: Vec<f64> = chosen
                .rows
                .iter()
                .map(|r| r.call.as_ref().and_then(|q| q.open_interest).unwrap_or(0.0))
                .collect();
            let put_oi: Vec<f64> = chosen
                .rows
                .iter()
                .map(|r| r.put.as_ref().and_then(|q| q.open_interest).unwrap_or(0.0))
                .collect();
            let pain = max_pain(&strikes, &call_oi, &put_oi);
            let n = strikes.len();
            let top = calls.iter().chain(&puts).copied().fold(0.0, f64::max) * 1.15;
            let rows = Rows::from_columns(
                n,
                [
                    (SharedString::from("c"), calls.clone()),
                    (SharedString::from("p"), puts.iter().map(|v| -v).collect()),
                ],
            );
            let up = fill(Direction::Up, convention);
            let down = fill(Direction::Down, convention);
            let marks: Vec<PlotText> = pain
                .and_then(|p| strikes.iter().position(|k| *k == p))
                .map(|i| {
                    PlotText::new("▼".to_owned(), i as f64, top)
                        .align(PlotTextAlign::Center)
                        .class("text-xs text-primary".to_owned())
                })
                .into_iter()
                .collect();
            let names = strikes.clone();
            let every = (n / 6).max(1);
            view()
                .app_class(cls("gap-2"))
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap items-center gap-x-3 gap-y-1"))
                        .child(swatch(&up, w.calls))
                        .child(swatch(&down, w.puts))
                        .children(pain.map(|p| {
                            text((w.max_pain)(&price_text(Some(p), locale)))
                                .app_class(cls("text-xs font-semibold text-primary"))
                        })),
                )
                .child(
                    plot()
                        .data(rows)
                        .x_scale(Some(band(0.3, 0.1, 0.0, None)))
                        .y_scale(Some(Scale::Linear {
                            domain: Some([-top, top]),
                            reverse: false,
                        }))
                        .interactive(false)
                        .accessibility_label(props.accessibility_label.get())
                        .app_class(cls("mr-14 mb-6 h-48"))
                        .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                        .child(
                            bar()
                                .value(key("c"))
                                .base(BarBase::Value(0.0))
                                .app_class(owned(format!("fill-{up}"))),
                        )
                        .child(
                            bar()
                                .value(key("p"))
                                .base(BarBase::Value(0.0))
                                .app_class(owned(format!("fill-{down}"))),
                        )
                        .child(plot_label().texts(marks))
                        .child(right_axis(move |v| count_text(Some(v.abs()), locale)))
                        .child(
                            plot_axis()
                                .tick_values(Some(
                                    (0..n).step_by(every).map(|i| i as f64).collect(),
                                ))
                                .format(Some(TickFormat::from_fn(move |v, _| {
                                    names
                                        .get(v as usize)
                                        .map(|k| price_text(Some(*k), locale).into())
                                        .unwrap_or_default()
                                })))
                                .label_class(owned(format!("pt-2 {TICK}"))),
                        ),
                )
                .into_element()
        })
    });
    view().app_class(cls("gap-2")).child(switches).child(chart)
}

fn swatch(token: &str, label: &'static str) -> View {
    view()
        .app_class(cls("flex-row items-center gap-1"))
        .child(view().app_class(owned(format!("size-2.5 rounded-sm bg-{token}"))))
        .child(text(label).app_class(cls("text-xs text-muted-foreground")))
}

/// The core's legs of a strategy snapshot.
#[must_use]
pub fn strategy_legs(s: &StrategySnapshot) -> Vec<Leg> {
    s.legs
        .iter()
        .map(|l| Leg {
            instrument: match (l.instrument, l.strike) {
                (LegInstrument::Call, Some(strike)) => Instrument::Option {
                    kind: OptionKind::Call,
                    strike,
                },
                (LegInstrument::Put, Some(strike)) => Instrument::Option {
                    kind: OptionKind::Put,
                    strike,
                },
                _ => Instrument::Underlying,
            },
            // The core counts every leg in contracts of `multiplier`; an underlying leg comes in shares.
            quantity: match l.instrument {
                LegInstrument::Underlying => l.quantity / s.multiplier,
                _ => l.quantity,
            },
            price: l.price,
            vol: Some(l.iv_percent.unwrap_or(s.vol_percent) / 100.0),
        })
        .collect()
}

/// A strategy's profit and loss at expiry (solid) and if closed today (dashed) across the underlying's price, gains
/// and losses shaded in a rise's and a fall's color, the breakevens and today's price marked; beside it the legs, the
/// maximum profit and loss, and the chance of a profit at expiry.
#[component]
pub fn StrategyPayoff(props: StrategyPayoffProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = option_labels(locale);
        props.snapshot.with(|s| {
            let legs = strategy_legs(s);
            let m = s.multiplier;
            let years = f64::from(s.days) / 365.0;
            let rate = s.rate_percent / 100.0;
            let summary = strategy_summary(&legs, m);
            let strikes: Vec<f64> = s.legs.iter().filter_map(|l| l.strike).collect();
            let lo = strikes.iter().copied().fold(s.spot, f64::min) * 0.88;
            let hi = strikes.iter().copied().fold(s.spot, f64::max) * 1.12;
            let xs: Vec<f64> = (0..=160)
                .map(|i| lo + (hi - lo) * f64::from(i) / 160.0)
                .collect();
            let expiry: Vec<f64> = xs.iter().map(|x| payoff_at_expiry(&legs, m, *x)).collect();
            let today: Vec<Option<f64>> = xs
                .iter()
                .map(|x| strategy_value_now(&legs, m, *x, years, rate))
                .collect();
            let (ylo, yhi) = expiry
                .iter()
                .chain(today.iter().flatten())
                .fold((0.0f64, 0.0f64), |(a, b), v| (a.min(*v), b.max(*v)));
            let pad = (yhi - ylo) * 0.12;
            let rows = Rows::from_columns(
                xs.len(),
                [
                    (SharedString::from("x"), xs.clone()),
                    (SharedString::from("e"), expiry.clone()),
                    (
                        SharedString::from("gain"),
                        expiry.iter().map(|v| v.max(0.0)).collect(),
                    ),
                    (
                        SharedString::from("loss"),
                        expiry.iter().map(|v| v.min(0.0)).collect(),
                    ),
                    (
                        SharedString::from("t"),
                        today.iter().map(|v| v.unwrap_or(f64::NAN)).collect(),
                    ),
                ],
            );
            let up = fill(Direction::Up, convention);
            let down = fill(Direction::Down, convention);
            let money = move |v: f64| format_money(Some(v), true, locale.format());
            let mut marks: Vec<PlotText> = summary
                .breakevens
                .iter()
                .map(|b| {
                    PlotText::new("●".to_owned(), *b, 0.0)
                        .align(PlotTextAlign::Center)
                        .class("-translate-y-1/2 text-xs text-foreground".to_owned())
                })
                .collect();
            marks.push(
                PlotText::new(
                    (w.spot)(&price_text(Some(s.spot), locale)),
                    s.spot,
                    yhi + pad,
                )
                .align(PlotTextAlign::Left)
                .class(format!("pl-1 {TICK}")),
            );
            let chance =
                probability_of_profit(&legs, m, s.spot, years, s.vol_percent / 100.0, rate);
            let tile = |label: &'static str, value: String, class: &'static str| {
                view()
                    .app_class(cls("flex-1 gap-0.5 rounded-lg bg-muted px-3 py-2"))
                    .child(text(label).app_class(cls("text-xs text-muted-foreground")))
                    .child(text(value).number_of_lines(1).app_class(owned(format!(
                        "text-base font-semibold tabular-nums {class}"
                    ))))
            };
            let up_text = direction_class(Some(Direction::Up), convention);
            let down_text = direction_class(Some(Direction::Down), convention);
            let profit = summary
                .max_profit
                .map_or_else(|| w.unbounded.to_owned(), money);
            let loss = summary
                .max_loss
                .map_or_else(|| w.unbounded.to_owned(), |v| money(-v));
            let breakevens = summary
                .breakevens
                .iter()
                .map(|b| price_text(Some(*b), locale))
                .collect::<Vec<_>>()
                .join(" / ");
            let leg_rows = s.legs.iter().map(|l| {
                let bought = l.quantity > 0.0;
                let what = match l.instrument {
                    LegInstrument::Call => w.call,
                    LegInstrument::Put => w.put,
                    LegInstrument::Underlying => w.underlying,
                };
                let count = count_text(Some(l.quantity.abs()), locale);
                view()
                    .app_class(cls(
                        "flex-row items-center gap-2 border-b border-border py-1.5",
                    ))
                    .child(
                        view()
                            .app_class(owned(format!(
                                "rounded-md px-1.5 py-0.5 bg-{}/15",
                                if bought { &up } else { &down }
                            )))
                            .child(text(if bought { w.buy } else { w.sell }).app_class(owned(
                                format!(
                                    "text-xs font-semibold {}",
                                    if bought { up_text } else { down_text }
                                ),
                            ))),
                    )
                    .child(text(what).app_class(cls("w-10 text-sm text-foreground")))
                    .child(
                        text(
                            l.strike
                                .map(|k| price_text(Some(k), locale))
                                .unwrap_or_default(),
                        )
                        .app_class(cls(
                            "flex-1 text-right text-sm tabular-nums text-foreground",
                        )),
                    )
                    .child(text(price_text(Some(l.price), locale)).app_class(cls(
                        "flex-1 text-right text-sm tabular-nums text-foreground",
                    )))
                    .child(
                        text(match l.instrument {
                            LegInstrument::Underlying => (w.shares)(&count),
                            _ => (w.contracts)(&count),
                        })
                        .app_class(cls(
                            "flex-1 text-right text-sm tabular-nums text-muted-foreground",
                        )),
                    )
            });
            let profit_class = if summary.max_profit.is_some_and(|v| v <= 0.0) {
                "text-foreground"
            } else {
                up_text
            };
            let side = view()
                .app_class(cls("w-72 gap-3"))
                .child(
                    view()
                        .child(
                            view()
                                .app_class(cls("flex-row gap-2 border-b border-border pb-1.5"))
                                .child(text(w.leg).app_class(cls(
                                    "flex-1 text-xs font-medium text-muted-foreground",
                                )))
                                .child(text(w.price).app_class(cls(
                                    "flex-1 text-right text-xs font-medium text-muted-foreground",
                                )))
                                .child(text(w.quantity).app_class(cls(
                                    "flex-1 text-right text-xs font-medium text-muted-foreground",
                                ))),
                        )
                        .children(leg_rows.collect::<Vec<_>>()),
                )
                .child(
                    view()
                        .app_class(cls("flex-row gap-2"))
                        .child(tile(w.max_profit, profit, profit_class))
                        .child(tile(w.max_loss, loss, down_text)),
                )
                .child(
                    view()
                        .app_class(cls("flex-row gap-2"))
                        .child(tile(w.breakeven, breakevens, "text-foreground"))
                        .children(chance.map(|p| {
                            tile(
                                w.chance_of_profit,
                                percent_text(Some((p * 100.0).round()), locale),
                                "text-foreground",
                            )
                        })),
                )
                .child(caption((w.per_contract)(&count_text(Some(m), locale))));
            let entries = vec![
                LegendEntry {
                    label: w.at_expiry.to_owned(),
                    color: "foreground",
                    dashed: false,
                    delta: None,
                },
                LegendEntry {
                    label: w.close_today.to_owned(),
                    color: "muted-foreground",
                    dashed: true,
                    delta: None,
                },
            ];
            view()
                .app_class(cls("flex-row flex-wrap items-start gap-5"))
                .child(
                    view()
                        .app_class(cls("min-w-80 flex-1 gap-2"))
                        .child(legend(entries))
                        .child(
                            plot()
                                .data(rows)
                                .x(key("x"))
                                .x_scale(Some(Scale::Linear {
                                    domain: Some([lo, hi]),
                                    reverse: false,
                                }))
                                .y_scale(Some(Scale::Linear {
                                    domain: Some([ylo - pad, yhi + pad]),
                                    reverse: false,
                                }))
                                .interactive(false)
                                .accessibility_label(props.accessibility_label.get())
                                .app_class(cls("mr-16 mb-6 h-56"))
                                .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                                .child(
                                    area()
                                        .y0(Some(AreaY0::Value(0.0)))
                                        .y1(key("gain"))
                                        .curve(Curve::Linear)
                                        .hover_dot_class(cls("hidden"))
                                        .app_class(owned(format!("fill-{up}/15"))),
                                )
                                .child(
                                    area()
                                        .y0(Some(AreaY0::Value(0.0)))
                                        .y1(key("loss"))
                                        .curve(Curve::Linear)
                                        .hover_dot_class(cls("hidden"))
                                        .app_class(owned(format!("fill-{down}/15"))),
                                )
                                .child(xy_line(
                                    &[(s.spot, ylo - pad), (s.spot, yhi + pad)],
                                    "stroke-primary stroke-1".to_owned(),
                                    true,
                                ))
                                .child(
                                    line()
                                        .y(key("t"))
                                        .curve(Curve::Linear)
                                        .app_class(cls("stroke-muted-foreground stroke-2"))
                                        .inline_style(dash()),
                                )
                                .child(
                                    line()
                                        .y(key("e"))
                                        .curve(Curve::Linear)
                                        .app_class(cls("stroke-foreground stroke-2")),
                                )
                                .child(plot_label().texts(marks))
                                .child(right_axis(money))
                                .child(
                                    plot_axis()
                                        .tick_values(Some(ticks(lo, hi, 5.0)))
                                        .format(Some(TickFormat::from_fn(move |v, _| {
                                            price_text(Some(v), locale).into()
                                        })))
                                        .label_class(owned(format!("pt-2 {TICK}"))),
                                ),
                        ),
                )
                .child(side)
                .into_element()
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::options::spec::StrategyLeg;

    #[test]
    fn a_covered_call_in_shares_has_a_capped_profit() {
        let s = StrategySnapshot {
            multiplier: 100.0,
            legs: vec![
                StrategyLeg {
                    instrument: LegInstrument::Underlying,
                    quantity: 100.0,
                    price: 100.0,
                    ..StrategyLeg::default()
                },
                StrategyLeg {
                    instrument: LegInstrument::Call,
                    strike: Some(110.0),
                    quantity: -1.0,
                    price: 2.0,
                    ..StrategyLeg::default()
                },
            ],
            ..StrategySnapshot::default()
        };
        let summary = strategy_summary(&strategy_legs(&s), s.multiplier);
        assert_eq!(summary.max_profit, Some(1200.0));
        assert_eq!(summary.breakevens, vec![98.0]);
    }

    #[test]
    fn iv_interpolates_between_known_strikes() {
        let k = [100.0, 110.0, 120.0];
        let v = [Some(30.0), None, Some(26.0)];
        assert_eq!(iv_at(&k, &v, 110.0), Some(28.0));
        assert_eq!(iv_at(&k, &v, 100.0), Some(30.0));
        assert_eq!(iv_at(&k, &v, 90.0), None);
        assert_eq!(iv_at(&k, &v, 130.0), None);
    }

    #[test]
    fn ticks_are_round() {
        assert_eq!(
            ticks(110.0, 150.0, 4.0),
            vec![110.0, 120.0, 130.0, 140.0, 150.0]
        );
    }
}
