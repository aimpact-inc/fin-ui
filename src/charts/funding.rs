//! `<FundingRate>` and `<FundingDistribution>`: a perpetual's funding over its history, and the current rate against
//! that history's distribution. `<FundingMatrix>`: current funding by asset and venue. Each is the body of its
//! widget: the app's frame holds the title and the date.

use std::f32::consts::{FRAC_PI_2, PI};

use nsh_base::plot::{BarBase, PlotText, PlotTextAlign, Scale, bar, grid, plot, plot_label};
use nsh_core::{SvgPaint, canvas::LineCap, element::Rows, prelude::*};

use super::finance::{band, caption, cls, date_axis, key, owned, right_axis};
use super::heatmap::{HeatLook, HeatScaleKind, heat_view};
use crate::base::{Locale, PriceConvention, direction_class, segmented};
use crate::cards::data::{
    FundingBasis, basis_text, funding_clock_model, funding_distribution_model, funding_matrix_grid,
    funding_rate_model,
};
use crate::cards::labels::{funding, quote_labels};
use crate::cards::spec::{FundingMatrixSnapshot, FundingSnapshot};
use crate::core::format::{Delta, Direction, Measure};
use crate::core::funding::RateBasis;

/// The props of [`FundingRate`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FundingRateProps {
    /// The funding, as the data tool returned it.
    pub snapshot: Prop<FundingSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a positive rate takes (a rise's); the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
    /// The time now as a UTC timestamp (`YYYY-MM-DDTHH:MM:SSZ`), which the countdown to the next settlement counts
    /// from. The component reads no clock: an app ticks this for a live countdown. Without it the settlement time
    /// shows instead.
    pub now: Prop<Option<SharedString>>,
}

/// The props of [`FundingDistribution`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FundingDistributionProps {
    /// The funding, as the data tool returned it; the same snapshot a [`FundingRate`] shows.
    pub snapshot: Prop<FundingSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a positive rate takes (a rise's); the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
    /// How many equal-width bins the history is counted in (20 by default).
    pub bins: Prop<Option<u16>>,
}

/// The props of [`FundingMatrix`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FundingMatrixProps {
    /// Current funding by asset and venue, as the data tool returned it.
    pub snapshot: Prop<FundingMatrixSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

const BASES: [FundingBasis; 2] = [FundingBasis::Interval, FundingBasis::Annualized];
/// The bases a funding matrix compares venues on, in the order of its switch.
const MATRIX_BASES: [RateBasis; 2] = [RateBasis::Annualized, RateBasis::Per8h];
/// The interval [`RateBasis::Per8h`] restates rates on, for its switch label.
const PER_8H_HOURS: u16 = 8;
/// The countdown ring's stroke width, in points.
const RING_STROKE: f32 = 3.0;
/// The angle of the top of the ring (canvas angles run clockwise with y down).
const TOP: f32 = 3.0 * FRAC_PI_2;

/// The color token of a direction under `convention`, without its `text-` prefix: `price-up`.
fn token(direction: Option<Direction>, convention: PriceConvention) -> &'static str {
    direction_class(direction, convention).trim_start_matches("text-")
}

/// A rate in tabular figures, colored by its sign.
fn rate(change: &Delta, convention: PriceConvention, class: &str) -> Text {
    text(change.text.clone()).app_class(owned(format!(
        "tabular-nums text-{} {class}",
        token(change.direction, convention)
    )))
}

/// A figure under its label.
fn labelled(label: &'static str, value: impl IntoElement) -> View {
    view()
        .app_class(cls("gap-0.5"))
        .child(caption(label))
        .child(value)
}

/// The texts of an axis over `n` bands labelled only at its two ends: `first` under the first, `last` under the last.
fn edge_labels(n: usize, [first, last]: &[String; 2]) -> Vec<SharedString> {
    let mut labels = vec![SharedString::default(); n];
    if let Some(label) = labels.first_mut() {
        *label = first.clone().into();
    }
    if n > 1 {
        labels[n - 1] = last.clone().into();
    }
    labels
}

/// A canvas filling its view, painting in the view's text color.
fn layer(class: &'static str, draw: impl Fn(Painter) -> Painter + 'static) -> View {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .app_class(cls(class))
        .child(
            canvas(move || {
                draw(
                    Painter::new()
                        .stroke_style_from_view(SvgPaint::CurrentColor)
                        .line_width(px(RING_STROKE))
                        .line_cap(LineCap::Round),
                )
            })
            .absolute()
            .inset_0(),
        )
}

/// A ring filled clockwise from the top by the share of the interval already passed; the countdown beside it carries
/// the figure, so the ring itself is not announced. Made once: a tick of the app's time only redraws the arc.
fn ring(elapsed: impl Fn() -> f32 + Copy + 'static) -> View {
    let size = signal(Size::<Points>::default());
    let circle = move || {
        let s = size.get();
        let r = s.width.0.min(s.height.0) / 2.0 - RING_STROKE / 2.0;
        (r > 0.0).then(|| (s.width.0 / 2.0, s.height.0 / 2.0, r))
    };
    view()
        .relative()
        .accessible(false)
        .app_class(cls("size-7"))
        .on_layout(move |b: &Bounds<Points>| size.set(b.size))
        .child(layer("text-border", move |p| match circle() {
            Some((cx, cy, r)) => p.begin_path().arc(cx, cy, r, 0.0, 2.0 * PI).stroke(),
            None => p,
        }))
        .child(layer("text-foreground", move |p| match circle() {
            Some((cx, cy, r)) if elapsed() > 0.0 => p
                .begin_path()
                .arc(cx, cy, r, TOP, TOP + elapsed() * 2.0 * PI)
                .stroke(),
            _ => p,
        }))
}

/// The time to the next settlement: a ring and a countdown from the app's `now`, or the settlement's own time. The
/// countdown's text and the ring's arc follow `now` in place; only gaining or losing a `now` rebuilds it.
fn clock(props: FundingRateProps) -> impl IntoElement {
    let state = computed(move || {
        let now = props.now.get();
        props
            .snapshot
            .with(|s| funding_clock_model(s, now.as_deref()))
    });
    let counting = computed(move || state.get().countdown.is_some());
    dynamic(move || {
        let words = quote_labels(props.locale.get());
        if counting.get() {
            view()
                .app_class(cls("flex-row items-center gap-2"))
                .child(ring(move || state.get().elapsed.unwrap_or(0.0)))
                .child(labelled(
                    words.countdown,
                    text(move || state.get().countdown.unwrap_or_default())
                        .app_class(cls("text-sm text-foreground tabular-nums")),
                ))
        } else {
            labelled(
                words.next_funding,
                text(move || state.get().next_funding.unwrap_or_default())
                    .app_class(cls("text-sm text-foreground tabular-nums")),
            )
        }
    })
}

/// The settled rates as bars from the zero line (positive up in the rise color, negative down in the fall color),
/// the current and predicted rates above with the time to the next settlement, and a switch between the rate per
/// interval and its annualized carry.
#[component]
pub fn FundingRate(props: FundingRateProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let selected = signal(0usize);
    let basis = move || BASES[selected.get().min(BASES.len() - 1)];
    let model = computed(move || {
        let locale = props.locale.get();
        props
            .snapshot
            .with(|s| funding_rate_model(s, basis(), locale))
    });
    let rates = dynamic(move || {
        let convention = PriceConvention::resolve(props.convention.get(), props.locale.get());
        let words = funding(props.locale.get());
        let model = model.get();
        view()
            .app_class(cls("flex-row items-end gap-6"))
            .child(labelled(
                words.current,
                rate(&model.current, convention, "text-2xl font-semibold"),
            ))
            .children(
                model
                    .predicted
                    .as_ref()
                    .map(|p| labelled(words.predicted, rate(p, convention, "text-sm font-medium"))),
            )
    });
    let history = dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let words = funding(locale);
        let basis = basis();
        let model = model.get();
        let n = model.values.len();
        let pick = |keep: fn(f64) -> bool| -> Vec<f64> {
            model
                .values
                .iter()
                .map(|&v| if keep(v) { v } else { f64::NAN })
                .collect()
        };
        let (lo, hi) = model
            .values
            .iter()
            .filter(|v| v.is_finite())
            .fold((0.0_f64, 0.0_f64), |(lo, hi), &v| (lo.min(v), hi.max(v)));
        let pad = if hi > lo { (hi - lo) * 0.08 } else { 1.0 };
        let rows = Rows::from_columns(
            n,
            [
                (SharedString::from("up"), pick(|v| v > 0.0)),
                (SharedString::from("down"), pick(|v| v < 0.0)),
            ],
        );
        let fill =
            |direction: Direction| owned(format!("fill-{}", token(Some(direction), convention)));
        view()
            .app_class(cls("gap-3"))
            .child(segmented(
                model
                    .bases
                    .iter()
                    .cloned()
                    .map(SharedString::from)
                    .enumerate(),
                selected,
            ))
            .children((n > 0).then(|| {
                plot()
                    .data(rows)
                    .x_scale(Some(band(0.25, 0.0, 0.0, None)))
                    .y_scale(Some(Scale::Linear {
                        domain: Some([lo - pad, hi + pad]),
                        reverse: false,
                    }))
                    .interactive(false)
                    .accessibility_label(Some(SharedString::from(words.history)))
                    .app_class(cls("mr-16 mb-6 h-40"))
                    .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                    .child(
                        bar()
                            .value(key("up"))
                            .base(BarBase::Value(0.0))
                            .app_class(fill(Direction::Up)),
                    )
                    .child(
                        bar()
                            .value(key("down"))
                            .base(BarBase::Value(0.0))
                            .app_class(fill(Direction::Down)),
                    )
                    .child(right_axis(move |v| basis_text(v, basis, locale)))
                    .child(date_axis(edge_labels(n, &model.span)))
            }))
    });
    view()
        .app_class(cls("gap-3"))
        .child(
            view()
                .app_class(cls(
                    "flex-row flex-wrap items-end justify-between gap-x-6 gap-y-3",
                ))
                .child(rates)
                .child(clock(props)),
        )
        .child(history)
}

/// The history's rates counted in equal-width bins (positive bins faded in the rise color, negative in the fall
/// color), the bin of the current rate in full color under a caret, and the rate with its percentile rank and z-score
/// in the history above.
#[component]
pub fn FundingDistribution(
    props: FundingDistributionProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let words = funding(locale);
        let bins = usize::from(props.bins.get().unwrap_or(20).max(1));
        props.snapshot.with(|s| {
            let model = funding_distribution_model(s, bins, locale);
            let n = model.bins.len();
            let at = model.current_bin;
            let count = |keep: &dyn Fn(usize, f64) -> bool| -> Vec<f64> {
                model
                    .bins
                    .iter()
                    .enumerate()
                    .map(|(i, b)| {
                        if keep(i, (b.lower + b.upper) / 2.0) {
                            b.count as f64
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
                        SharedString::from("pos"),
                        count(&|i, mid| Some(i) != at && mid >= 0.0),
                    ),
                    (
                        SharedString::from("neg"),
                        count(&|i, mid| Some(i) != at && mid < 0.0),
                    ),
                    (SharedString::from("now"), count(&|i, _| Some(i) == at)),
                ],
            );
            let peak = model.bins.iter().map(|b| b.count).max().unwrap_or(0) as f64;
            let ends = model
                .range
                .as_ref()
                .map(|range| edge_labels(n, range))
                .unwrap_or_default();
            let marker = at.map(|i| {
                // A caret in the current rate's color: the figure itself is in the header, and a text this wide would
                // run over the next bars or out of the plot at an edge bin.
                PlotText::new("▼", i as f64, model.bins[i].count as f64)
                    .align(PlotTextAlign::Center)
                    .class(format!(
                        "-translate-y-full pb-0.5 text-[10px] text-{}",
                        token(model.current.direction, convention)
                    ))
            });
            let fill = |direction: Direction, faded: bool| {
                owned(format!(
                    "fill-{}{}",
                    token(Some(direction), convention),
                    if faded { "/35" } else { "" }
                ))
            };
            let now_fill = owned(format!(
                "fill-{}",
                token(model.current.direction, convention)
            ));
            view()
                .app_class(cls("gap-3"))
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap items-baseline gap-x-3 gap-y-1"))
                        .child(rate(&model.current, convention, "text-lg font-semibold"))
                        .children(
                            model.percentile.clone().map(|p| {
                                text(p).app_class(cls("text-sm font-medium text-foreground"))
                            }),
                        )
                        .children(model.z_score.clone().map(|z| {
                            text(z).app_class(cls("text-sm text-muted-foreground tabular-nums"))
                        })),
                )
                .children((n > 0).then(|| {
                    plot()
                        .data(rows)
                        .x_scale(Some(band(0.15, 0.0, 0.0, None)))
                        .y_scale(Some(Scale::Linear {
                            domain: Some([0.0, peak * 1.15]),
                            reverse: false,
                        }))
                        .interactive(false)
                        .accessibility_label(Some(SharedString::from(words.distribution)))
                        .app_class(cls("mt-4 mb-6 h-36"))
                        .child(
                            bar()
                                .value(key("pos"))
                                .base(BarBase::Value(0.0))
                                .app_class(fill(Direction::Up, true)),
                        )
                        .child(
                            bar()
                                .value(key("neg"))
                                .base(BarBase::Value(0.0))
                                .app_class(fill(Direction::Down, true)),
                        )
                        .child(
                            bar()
                                .value(key("now"))
                                .base(BarBase::Value(0.0))
                                .app_class(now_fill),
                        )
                        .child(plot_label().texts(marker.into_iter().collect::<Vec<_>>()))
                        .child(date_axis(ends))
                }))
        })
    })
}

/// Current funding as a heatmap of assets by venue: every rate restated on one basis (annualized, or per 8 hours) so
/// venues settling on different intervals compare, shaded away from zero, each asset's highest venue ringed solid and
/// lowest dashed, and the gap between them, the cross-venue spread, in percentage points at the end of the row.
#[component]
pub fn FundingMatrix(props: FundingMatrixProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let selected = signal(0usize);
    let basis = move || MATRIX_BASES[selected.get().min(MATRIX_BASES.len() - 1)];
    let switch = dynamic(move || {
        let words = funding(props.locale.get());
        segmented(
            [
                SharedString::from(words.annualized),
                SharedString::from((words.interval)(PER_8H_HOURS)),
            ]
            .into_iter()
            .enumerate(),
            selected,
        )
    });
    let matrix = dynamic(move || {
        let basis = basis();
        let locale = props.locale.get();
        let Ok(grid) = props.snapshot.with(|s| funding_matrix_grid(s, basis)) else {
            return view();
        };
        heat_view(
            &grid,
            HeatLook {
                measure: Measure::Rate {
                    places: basis.places(),
                },
                scale: HeatScaleKind::Diverging,
                center: 0.0,
                extent: None,
                extremes: true,
                spread_label: Some(funding(locale).spread.into()),
                locale,
                summary: None,
            },
        )
    });
    view().app_class(cls("gap-3")).child(switch).child(matrix)
}
