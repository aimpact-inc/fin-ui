//! `<PerformanceChart>`: a derivatives account's value or PNL by day, its maximum drawdown shaded.

use nsh_base::plot::{AreaY0, Curve, Scale, area, dot, grid, line, plot};
use nsh_core::{element::Rows, prelude::*};

use super::finance::{date_axis, key, right_axis};
use crate::base::{Locale, PriceConvention, direction_class, segmented};
use crate::cards::data::{amount_text, drawdown_text, performance_model};
use crate::cards::labels::derivatives;
use crate::cards::spec::{PerformanceMetric, PerformancePeriod, PerformanceSnapshot};
use crate::core::format::Direction;

/// The props of [`PerformanceChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PerformanceChartProps {
    /// The daily points, as the data tool returned them.
    pub snapshot: Prop<PerformanceSnapshot>,
    /// The curve shown first (account value by default).
    pub metric: Prop<Option<PerformanceMetric>>,
    /// The period shown first (every point by default).
    pub period: Prop<Option<PerformancePeriod>>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default. The drawdown takes a fall's.
    pub convention: Prop<Option<PriceConvention>>,
    /// What screen readers say of the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

const METRICS: [PerformanceMetric; 2] = [PerformanceMetric::AccountValue, PerformanceMetric::Pnl];
const PERIODS: [PerformancePeriod; 4] = [
    PerformancePeriod::Week,
    PerformancePeriod::Month,
    PerformancePeriod::Quarter,
    PerformancePeriod::All,
];

fn cls(classes: &'static str) -> Option<SharedString> {
    Some(SharedString::from(classes))
}

fn owned(classes: String) -> Option<SharedString> {
    Some(SharedString::from(classes))
}

/// The curve over the period, the days from the account value's peak to its trough shaded between the peak's
/// level and the curve. The props pick the first curve and period; two switches above let the reader change them.
#[component]
pub fn PerformanceChart(props: PerformanceChartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let metric = signal(
        METRICS
            .iter()
            .position(|m| *m == props.metric.get().unwrap_or_default())
            .unwrap_or(0),
    );
    let period = signal(
        PERIODS
            .iter()
            .position(|p| *p == props.period.get().unwrap_or_default())
            .unwrap_or(PERIODS.len() - 1),
    );
    view()
        .app_class(cls("gap-2"))
        .child(dynamic(move || {
            let words = derivatives(props.locale.get());
            view()
                .app_class(cls(
                    "flex-row flex-wrap items-center justify-end gap-x-3 gap-y-1",
                ))
                .child(segmented(
                    [words.account_value, words.pnl]
                        .into_iter()
                        .map(SharedString::from)
                        .enumerate(),
                    metric,
                ))
                .child(segmented(
                    PERIODS
                        .iter()
                        .map(|&p| SharedString::from(words.period(p)))
                        .enumerate(),
                    period,
                ))
        }))
        .child(dynamic(move || {
            let locale = props.locale.get();
            let words = derivatives(locale);
            let convention = PriceConvention::resolve(props.convention.get(), locale);
            let fall =
                direction_class(Some(Direction::Down), convention).trim_start_matches("text-");
            props.snapshot.with(|s| {
                let model = performance_model(s, METRICS[metric.get()], PERIODS[period.get()]);
                let last = model.dates.len().saturating_sub(1);
                let rows = Rows::from_columns(
                    model.values.len(),
                    [
                        (
                            SharedString::from("i"),
                            (0..model.values.len()).map(|i| i as f64).collect(),
                        ),
                        (SharedString::from("v"), model.values.clone()),
                    ],
                );
                let band = model.drawdown.map(|d| {
                    let span = d.peak..=d.trough;
                    let top = model.values[d.peak];
                    area()
                        .data(Some(Rows::from_columns(
                            span.clone().count(),
                            [
                                (
                                    SharedString::from("i"),
                                    span.clone().map(|i| i as f64).collect(),
                                ),
                                (
                                    SharedString::from("top"),
                                    span.clone().map(|_| top).collect(),
                                ),
                                (
                                    SharedString::from("bottom"),
                                    span.map(|i| model.values[i]).collect(),
                                ),
                            ],
                        )))
                        .x(key("i"))
                        .y1(key("top"))
                        .y0(Some(AreaY0::Row("bottom".into())))
                        .curve(Curve::Linear)
                        .hover_dot_class(cls("hidden"))
                        .app_class(owned(format!("fill-{fall}/15")))
                });
                let legend = model.drawdown.map(|d| {
                    view()
                        .app_class(cls("flex-row items-center gap-1"))
                        .child(view().app_class(owned(format!("size-2.5 rounded-sm bg-{fall}/15"))))
                        .child(
                            text(words.max_drawdown)
                                .app_class(cls("text-xs text-muted-foreground")),
                        )
                        .child(
                            text(drawdown_text(d.value, locale))
                                .app_class(owned(format!("text-xs tabular-nums text-{fall}"))),
                        )
                });
                let decimals = s.settle_decimals;
                view()
                    .app_class(cls("gap-2"))
                    .child(
                        view()
                            .app_class(cls("flex-row flex-wrap items-center gap-x-3 gap-y-1"))
                            .child(
                                text(s.settle_asset.clone())
                                    .app_class(cls("text-xs text-muted-foreground")),
                            )
                            .children(legend),
                    )
                    .child(
                        plot()
                            .data(rows)
                            .x(key("i"))
                            .y(key("v"))
                            .x_scale(Some(Scale::Linear {
                                // One point has no line to draw: center it and mark it with a dot.
                                domain: Some(if last == 0 {
                                    [-1.0, 1.0]
                                } else {
                                    [0.0, last as f64]
                                }),
                                reverse: false,
                            }))
                            .interactive(false)
                            .accessibility_label(props.accessibility_label.get())
                            .app_class(cls("mr-14 mb-6 h-48"))
                            .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                            .children(band)
                            .child(
                                line()
                                    .curve(Curve::Linear)
                                    .app_class(cls("stroke-chart-1 stroke-2")),
                            )
                            .children(
                                (last == 0)
                                    .then(|| dot().value(key("v")).app_class(cls("fill-chart-1"))),
                            )
                            .child(right_axis(move |v| amount_text(Some(v), decimals, locale)))
                            .child(date_axis(model.dates)),
                    )
            })
        }))
}
