//! The finance widget charts, on NSH's own plot (`nsh_base::plot`): a close-price line, series rebased to their first
//! date, revenue and net income per period, statement lines across, and one bar chart per metric across peers. Each
//! is the body of its widget: the app's frame holds the title and the date.

use std::rc::Rc;

use nsh_base::plot::{
    AxisPlacement, BandScale, Curve, Scale, TickFormat, bar, grid, line, plot, plot_axis,
};
use nsh_core::{
    PropertyValue, StyleKey,
    element::{RowAccessor, RowText, Rows, Style as ElementStyle},
    geometry::Percentage,
    prelude::*,
};

use crate::base::{Locale, PriceConvention, direction_class};
use crate::cards::common::delta_text;
use crate::cards::data::{
    RebasedChange, currency_text, metric_figure, percent_text, period_text, price_text, rebased,
    relative_change,
};
use crate::cards::labels::{disclosures, labels};
use crate::cards::spec::AdjustmentBasis;
use crate::cards::spec::{
    FinancialTrendSnapshot, MetricKind, PeerComparisonSnapshot, PriceChartSnapshot,
    RelativeSeriesRole, RelativeTrendSnapshot, StatementChartSnapshot,
};
use crate::core::format::{Delta, NO_VALUE, format_figure};
use crate::core::layout::text_em;

/// One color per series, in order: the five chart tokens, then the foreground (a chart has at most six series).
pub const SERIES: [&str; 6] = [
    "chart-1",
    "chart-2",
    "chart-3",
    "chart-4",
    "chart-5",
    "foreground",
];

pub(super) fn series(index: usize) -> &'static str {
    SERIES[index % SERIES.len()]
}

pub(super) fn cls(classes: &'static str) -> Option<SharedString> {
    Some(SharedString::from(classes))
}

pub(super) fn owned(classes: String) -> Option<SharedString> {
    Some(SharedString::from(classes))
}

pub(super) const TICK: &str = "text-xs tabular-nums text-muted-foreground";

pub(super) fn caption(content: impl Into<SharedString>) -> Text {
    text(content.into()).app_class(cls("text-xs text-muted-foreground"))
}

/// A price series' caption: its currency, and its adjustment basis when the tool states it (`HKD · Unadjusted`).
#[must_use]
pub fn price_caption(currency: &str, basis: Option<AdjustmentBasis>, locale: Locale) -> String {
    match basis {
        Some(b) => format!("{currency} · {}", disclosures(locale).adjustment(b)),
        None => currency.to_owned(),
    }
}

/// A series by name, so none depends on its color alone; a dashed one is a benchmark.
pub(super) struct LegendEntry {
    pub(super) label: String,
    pub(super) color: &'static str,
    pub(super) dashed: bool,
    /// The series' change, drawn by [`legend_delta`].
    pub(super) delta: Option<Text>,
}

/// A legend entry's change, a blank one read as no value. A blank one takes gen-ui's 16-point extent for a missing
/// value (`min-h-4 min-w-4`): an empty text in the legend row is otherwise zero wide, and a view of no size is not on
/// screen for assistive technologies or UI tests.
pub(super) fn legend_delta(change: &Delta, locale: Locale, convention: PriceConvention) -> Text {
    let t = delta_text(change, locale, convention, "text-xs");
    if change.text == NO_VALUE {
        t.min_w(px(16.)).min_h(px(16.))
    } else {
        t
    }
}

pub(super) fn legend(entries: Vec<LegendEntry>) -> View {
    view()
        .app_class(cls("flex-row flex-wrap gap-x-3 gap-y-1"))
        .children(
            entries
                .into_iter()
                .map(|e| {
                    let swatch = e.color;
                    let mark =
                        view()
                            .app_class(cls("flex-row gap-0.5"))
                            .children(if e.dashed {
                                vec![
                                    view().app_class(owned(format!(
                                        "h-0.5 w-1 rounded-full bg-{swatch}"
                                    ))),
                                    view().app_class(owned(format!(
                                        "h-0.5 w-1 rounded-full bg-{swatch}"
                                    ))),
                                ]
                            } else {
                                vec![view().app_class(owned(format!(
                                    "h-0.5 w-3 rounded-full bg-{swatch}"
                                )))]
                            });
                    view()
                        .app_class(cls("flex-row items-center gap-1"))
                        .child(mark)
                        .child(text(e.label).app_class(cls("text-xs text-muted-foreground")))
                        .children(e.delta)
                })
                .collect::<Vec<_>>(),
        )
}

/// The x axis over dates: the first and the last.
pub(crate) fn date_axis(dates: Vec<SharedString>) -> impl IntoElement {
    let last = dates.len().saturating_sub(1) as f64;
    plot_axis()
        .tick_values(Some(vec![0.0, last]))
        .format(Some(TickFormat::from_fn(move |v, _| {
            dates.get(v as usize).cloned().unwrap_or_default()
        })))
        .label_class(owned(format!("pt-2 {TICK}")))
}

pub(crate) fn right_axis(format: impl Fn(f64) -> String + 'static) -> impl IntoElement {
    plot_axis()
        .placement(AxisPlacement::Right)
        .ticks(Some(4))
        .format(Some(TickFormat::from_fn(move |v, _| format(v).into())))
        .label_class(owned(format!("pl-2 {TICK}")))
}

pub(super) fn band(
    padding_inner: f32,
    padding_outer: f32,
    group_padding: f32,
    max_band_width: Option<f32>,
) -> Scale {
    let mut b = BandScale::default();
    b.padding_inner = Percentage(padding_inner);
    b.padding_outer = Percentage(padding_outer);
    b.group_padding = Percentage(group_padding);
    b.max_band_width = max_band_width.map(px);
    Scale::Band(b)
}

pub(crate) fn key(name: &'static str) -> Option<RowAccessor> {
    Some(RowAccessor::Key(name.into()))
}

/// Gaps for missing values: NaN, which the plot skips.
pub(super) fn nan(values: impl IntoIterator<Item = Option<f64>>) -> Vec<f64> {
    values.into_iter().map(|v| v.unwrap_or(f64::NAN)).collect()
}

/// The runs of values between gaps, each its own line (a line would join the points around a gap).
pub(crate) fn runs(values: &[Option<f64>]) -> Vec<Vec<(usize, f64)>> {
    let mut found = Vec::new();
    let mut run = Vec::new();
    for (i, v) in values.iter().enumerate() {
        match v {
            Some(v) => run.push((i, *v)),
            None if !run.is_empty() => found.push(std::mem::take(&mut run)),
            None => {}
        }
    }
    if !run.is_empty() {
        found.push(run);
    }
    found
}

/// A series with gaps on a linear x scale of row indices; a run of one point shows as a dot.
/// The benchmark's dash: 4 pt on, 3 pt off.
pub(super) fn dash() -> ElementStyle {
    ElementStyle::default().with(
        StyleKey::StrokeDasharray,
        PropertyValue::Dashes(Some(std::sync::Arc::from([px(4.), px(3.)]))),
    )
}

pub(super) fn gapped_line(values: &[Option<f64>], color: usize, dashed: bool) -> Vec<AnyElement> {
    runs(values)
        .into_iter()
        .map(|run| {
            let n = run.len();
            let rows = Rows::from_columns(
                n,
                [
                    (
                        SharedString::from("i"),
                        run.iter().map(|(i, _)| *i as f64).collect(),
                    ),
                    (
                        SharedString::from("v"),
                        run.iter().map(|(_, v)| *v).collect(),
                    ),
                ],
            );
            let swatch = series(color);
            line()
                .data(Some(rows))
                .x(key("i"))
                .y(key("v"))
                .curve(Curve::Linear)
                .dot(n == 1)
                .dot_class(owned(format!("size-1.5 rounded-full bg-{swatch}")))
                .app_class(owned(format!("stroke-{swatch} stroke-2")))
                .inline_style(if dashed {
                    dash()
                } else {
                    ElementStyle::default()
                })
                .into_element()
        })
        .collect()
}

/// Shared props of the charts that take only a snapshot, a locale and a label.
macro_rules! chart_props {
    ($name:ident, $snapshot:ty, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, PartialEq, Props)]
        pub struct $name {
            /// The data, as the data tool returned it.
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
    PriceChartProps,
    PriceChartSnapshot,
    "The props of [`PriceChart`]."
);
chart_props!(
    RelativeTrendChartProps,
    RelativeTrendSnapshot,
    "The props of [`RelativeTrendChart`]."
);
chart_props!(
    FinancialTrendChartProps,
    FinancialTrendSnapshot,
    "The props of [`FinancialTrendChart`]."
);
chart_props!(
    StatementChartProps,
    StatementChartSnapshot,
    "The props of [`StatementChart`]."
);
chart_props!(
    PeerComparisonChartProps,
    PeerComparisonSnapshot,
    "The props of [`PeerComparisonChart`]."
);

/// The close-price line, its price axis on the right, the first and last dates below.
#[component]
pub fn PriceChart(props: PriceChartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        props.snapshot.with(|s| {
            let closes: Vec<f64> = s.points.iter().map(|p| p.1).collect();
            let dates: Vec<SharedString> = s.points.iter().map(|p| p.0.clone()).collect();
            let rows = Rows::from_columns(closes.len(), [(SharedString::from("close"), closes)]);
            view()
                .app_class(cls("gap-2"))
                .child(caption(price_caption(
                    &s.currency,
                    s.adjustment_basis,
                    locale,
                )))
                .child(
                    plot()
                        .data(rows)
                        .y(key("close"))
                        .interactive(false)
                        .accessibility_label(props.accessibility_label.get())
                        .app_class(cls("mr-14 mb-6 h-40"))
                        .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                        .child(
                            line()
                                .curve(Curve::Linear)
                                .app_class(cls("stroke-chart-1 stroke-2")),
                        )
                        .child(right_axis(move |v| price_text(Some(v), locale)))
                        .child(date_axis(dates)),
                )
        })
    })
}

/// Each series as its change since the first date, the benchmark dashed, a missing value left as a gap.
#[component]
pub fn RelativeTrendChart(props: RelativeTrendChartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let words = labels(locale);
        props.snapshot.with(|s| {
            let last = s.dates.len().saturating_sub(1);
            let entries = s
                .series
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    let delta = relative_change(&x.values, last, locale);
                    let benchmark = x.role == RelativeSeriesRole::Benchmark;
                    LegendEntry {
                        label: if benchmark {
                            (words.qualified)(&x.name, words.benchmark)
                        } else {
                            x.name.to_string()
                        },
                        color: series(i),
                        dashed: benchmark,
                        delta: Some(legend_delta(&delta, locale, convention)),
                    }
                })
                .collect();
            let rows = Rows::from_columns(
                s.dates.len(),
                [(
                    SharedString::from("i"),
                    (0..s.dates.len()).map(|i| i as f64).collect(),
                )],
            );
            let lines = s
                .series
                .iter()
                .enumerate()
                .flat_map(|(i, x)| {
                    let changes: Vec<Option<f64>> = (0..x.values.len())
                        .map(|at| match rebased(&x.values, at) {
                            RebasedChange::Value(v) => v,
                            RebasedChange::AboveRange | RebasedChange::BelowRange => None,
                        })
                        .collect();
                    gapped_line(&changes, i, x.role == RelativeSeriesRole::Benchmark)
                })
                .collect::<Vec<_>>();
            view().app_class(cls("gap-2")).child(legend(entries)).child(
                plot()
                    .data(rows)
                    .x(key("i"))
                    .x_scale(Some(Scale::Linear {
                        domain: Some([0.0, last as f64]),
                        reverse: false,
                    }))
                    .interactive(false)
                    .accessibility_label(props.accessibility_label.get())
                    .app_class(cls("mr-14 mb-6 h-36"))
                    .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                    .child(
                        grid()
                            .y(Some(vec![0.0]))
                            .app_class(cls("stroke-muted-foreground")),
                    )
                    .children(lines)
                    .child(right_axis(move |v| percent_text(Some(v), locale)))
                    .child(date_axis(s.dates.clone())),
            )
        })
    })
}

/// Revenue and net income side by side per period. A negative value grows down; a missing one has no bar.
#[component]
pub fn FinancialTrendChart(
    props: FinancialTrendChartProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let columns = &labels(locale).columns;
        props.snapshot.with(|s| {
            let n = s.periods.len();
            let rows = Rows::from_columns(
                n,
                [
                    (
                        SharedString::from("revenue"),
                        nan(s.periods.iter().map(|p| p.revenue)),
                    ),
                    (
                        SharedString::from("parentNetIncome"),
                        nan(s.periods.iter().map(|p| p.parent_net_income)),
                    ),
                ],
            );
            let dates = s.periods.iter().map(|p| p.period_end.clone()).collect();
            view()
                .app_class(cls("gap-2"))
                .child(caption(s.currency.clone()))
                .child(legend(vec![
                    LegendEntry {
                        label: columns.revenue.into(),
                        color: series(0),
                        dashed: false,
                        delta: None,
                    },
                    LegendEntry {
                        label: columns.parent_net_income.into(),
                        color: series(1),
                        dashed: false,
                        delta: None,
                    },
                ]))
                .child(
                    plot()
                        .data(rows)
                        .x_scale(Some(band(0.3, 0.15, 0.1, Some(64.0))))
                        .interactive(false)
                        .accessibility_label(props.accessibility_label.get())
                        .app_class(cls("mr-16 mb-6 h-36"))
                        .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                        .child(
                            grid()
                                .y(Some(vec![0.0]))
                                .app_class(cls("stroke-muted-foreground")),
                        )
                        .child(bar().value(key("revenue")).app_class(cls("fill-chart-1")))
                        .child(
                            bar()
                                .value(key("parentNetIncome"))
                                .app_class(cls("fill-chart-2")),
                        )
                        .child(right_axis(move |v| currency_text(Some(v), locale)))
                        .child(date_axis(dates)),
                )
        })
    })
}

/// Points per statement line: the bands of the bars and the rows of the labels beside them have this height.
const LINE_HEIGHT: f32 = 32.0;

/// The current period in the first chart color, the comparison period in the fifth.
pub(crate) const fn period_color(index: usize) -> usize {
    if index == 0 { 0 } else { 4 }
}

/// Bars across: the current period is the upper bar of each line and the previous one below it.
#[component]
pub fn StatementChart(props: StatementChartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let words = labels(locale);
        props.snapshot.with(|s| {
            let unit = Some(s.unit);
            let value = |p: usize, id: &str| {
                s.periods
                    .get(p)
                    .and_then(|p| p.metrics.0.get(id).copied().flatten())
            };
            let text_of = |v: Option<f64>| {
                format_figure(metric_figure(MetricKind::Amount, unit, v), locale.format())
            };
            let n = s.metrics.len();
            let p0: Vec<Option<f64>> = s.metrics.iter().map(|m| value(0, &m.id)).collect();
            let p1: Vec<Option<f64>> = s.metrics.iter().map(|m| value(1, &m.id)).collect();
            let t0: Rc<Vec<SharedString>> =
                Rc::new(p0.iter().map(|v| text_of(*v).into()).collect());
            let t1: Rc<Vec<SharedString>> =
                Rc::new(p1.iter().map(|v| text_of(*v).into()).collect());
            // A loss is written left of its bar: it needs room beside the names. Twelve is `text-xs`.
            let loss_room = p0
                .iter()
                .chain(&p1)
                .filter(|v| v.is_some_and(|v| v < 0.0))
                .map(|v| (text_em(&text_of(*v)) * 12.0).ceil() + 8.0)
                .fold(0.0, f64::max);
            // On a phone the names then give way, so that the bars keep a length to compare.
            let names = if loss_room > 0.0 {
                "w-[30%] max-w-40 shrink-0"
            } else {
                "w-40 shrink-0"
            };
            let rows = Rows::from_columns(
                n,
                [
                    (SharedString::from("p0"), nan(p0)),
                    (SharedString::from("p1"), nan(p1)),
                ],
            );
            let bars = (0..s.periods.len().min(2))
                .map(|i| {
                    let texts = if i == 0 { t0.clone() } else { t1.clone() };
                    bar()
                        .value(key(if i == 0 { "p0" } else { "p1" }))
                        .label(Some(RowText::Rust(Rc::new(move |r| {
                            texts.get(r).cloned().unwrap_or_default()
                        }))))
                        .label_class(owned(format!("px-1 {TICK}")))
                        .app_class(owned(format!("fill-{}", series(period_color(i)))))
                        .into_element()
                })
                .collect::<Vec<_>>();
            let entries = s
                .periods
                .iter()
                .enumerate()
                .map(|(i, p)| LegendEntry {
                    label: period_text(
                        &crate::cards::spec::Period {
                            period_end: p.period_end.clone(),
                            period_type: p.period_type,
                        },
                        locale,
                    ),
                    color: series(period_color(i)),
                    dashed: false,
                    delta: None,
                })
                .collect();
            view()
                .app_class(cls("gap-2"))
                .child(caption(format!(
                    "{} · {}",
                    words.reports.get(s.report_kind.into()),
                    s.currency
                )))
                .child(legend(entries))
                .child(
                    view()
                        .flex_row()
                        .child(
                            view().app_class(cls(names)).children(
                                s.metrics
                                    .iter()
                                    .map(|m| {
                                        view()
                                            .h(px(LINE_HEIGHT))
                                            .app_class(cls("justify-center pr-2"))
                                            .child(
                                                text(m.label.clone())
                                                    .number_of_lines(2)
                                                    .app_class(cls("text-xs text-foreground")),
                                            )
                                    })
                                    .collect::<Vec<_>>(),
                            ),
                        )
                        .child(
                            plot()
                                .data(rows)
                                .y_scale(Some(band(0.2, 0.0, 0.1, None)))
                                .interactive(false)
                                .accessibility_label(props.accessibility_label.get())
                                .h(px(n as f32 * LINE_HEIGHT))
                                .app_class(owned(format!("flex-1 mr-16 ml-[{loss_room}px]")))
                                .child(
                                    grid()
                                        .x(Some(vec![0.0]))
                                        .app_class(cls("stroke-muted-foreground")),
                                )
                                .children(bars),
                        ),
                )
        })
    })
}

/// One bar chart per metric across the companies, the subject in its own color and starred on its axis label.
#[component]
pub fn PeerComparisonChart(
    props: PeerComparisonChartProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let words = labels(locale);
        let label = props.accessibility_label.get().unwrap_or_default();
        props.snapshot.with(|s| {
            // A metric read in a currency has one currency for every company.
            let currency = s.companies.first().and_then(|c| c.currency.clone());
            view().app_class(cls("gap-3")).children(
                s.metrics
                    .iter()
                    .map(|metric| {
                        let value = |code: &str| {
                            s.values
                                .0
                                .get(metric.id.as_ref())
                                .and_then(|m| m.0.get(code).copied().flatten())
                        };
                        let codes: Rc<Vec<SharedString>> = Rc::new(
                            s.companies
                                .iter()
                                .map(|c| {
                                    if c.code == s.subject {
                                        format!("★ {}", c.code).into()
                                    } else {
                                        c.code.clone()
                                    }
                                })
                                .collect(),
                        );
                        let texts: Rc<Vec<SharedString>> = Rc::new(
                            s.companies
                                .iter()
                                .map(|c| {
                                    format_figure(
                                        metric_figure(metric.kind, s.unit, value(&c.code)),
                                        locale.format(),
                                    )
                                    .into()
                                })
                                .collect(),
                        );
                        let subject: Vec<Option<f64>> = s
                            .companies
                            .iter()
                            .map(|c| (c.code == s.subject).then(|| value(&c.code)).flatten())
                            .collect();
                        let peer: Vec<Option<f64>> = s
                            .companies
                            .iter()
                            .map(|c| (c.code != s.subject).then(|| value(&c.code)).flatten())
                            .collect();
                        let rows = Rows::from_columns(
                            s.companies.len(),
                            [
                                (SharedString::from("subject"), nan(subject)),
                                (SharedString::from("peer"), nan(peer)),
                            ],
                        );
                        let heading = match (&currency, metric.kind) {
                            (Some(c), MetricKind::Amount | MetricKind::PerShare) => {
                                (words.qualified)(&metric.label, c)
                            }
                            _ => metric.label.to_string(),
                        };
                        let (t1, t2, c1) = (texts.clone(), texts, codes);
                        // A negative bar writes its value below its end: room for it above the company names.
                        let values: Vec<f64> =
                            s.companies.iter().filter_map(|c| value(&c.code)).collect();
                        let lo = values.iter().copied().fold(0.0_f64, f64::min);
                        let hi = values.iter().copied().fold(0.0_f64, f64::max);
                        let y_scale = (lo < 0.0).then_some(Scale::Linear {
                            domain: Some([lo - (hi - lo) * 0.35, hi]),
                            reverse: false,
                        });
                        view()
                            .app_class(cls("gap-1"))
                            .child(
                                text(heading).app_class(cls("text-xs font-medium text-foreground")),
                            )
                            .child(
                                plot()
                                    .data(rows)
                                    .x_scale(Some(band(0.3, 0.15, 0.0, Some(48.0))))
                                    .y_scale(y_scale)
                                    .interactive(false)
                                    .accessibility_label(Some(
                                        format!("{label} · {}", metric.label).into(),
                                    ))
                                    .app_class(cls("mt-4 mb-6 h-16"))
                                    .child(
                                        grid()
                                            .y(Some(vec![0.0]))
                                            .app_class(cls("stroke-muted-foreground")),
                                    )
                                    .child(
                                        bar()
                                            .value(key("subject"))
                                            .stack(Some("company".into()))
                                            .label(Some(RowText::Rust(Rc::new(move |r| {
                                                t1.get(r).cloned().unwrap_or_default()
                                            }))))
                                            .label_class(owned(format!("pb-1 {TICK}")))
                                            .app_class(cls("fill-chart-1")),
                                    )
                                    .child(
                                        bar()
                                            .value(key("peer"))
                                            .stack(Some("company".into()))
                                            .label(Some(RowText::Rust(Rc::new(move |r| {
                                                t2.get(r).cloned().unwrap_or_default()
                                            }))))
                                            .label_class(owned(format!("pb-1 {TICK}")))
                                            .app_class(cls("fill-muted-foreground/40")),
                                    )
                                    .child(
                                        plot_axis()
                                            .format(Some(TickFormat::from_fn(move |v, _| {
                                                c1.get(v as usize).cloned().unwrap_or_default()
                                            })))
                                            .label_class(owned(format!("pt-2 {TICK}"))),
                                    ),
                            )
                    })
                    .collect::<Vec<_>>(),
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::runs;

    #[test]
    fn runs_split_at_gaps() {
        let got = runs(&[Some(1.0), None, Some(2.0), Some(3.0), None]);
        assert_eq!(got, vec![vec![(0, 1.0)], vec![(2, 2.0), (3, 3.0)]]);
    }
}

use crate::base::segmented;
use crate::cards::spec::{PriceIndicator, PriceOverlay, PriceTrendSnapshot};
use crate::charts::kline::{
    Callbacks, KLineChartType, KLineIndicator, KLineOverlay, KLinePriceScale, KLineProps,
    KLineSession, kline_view,
};

/// The props of [`PriceTrendChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PriceTrendChartProps {
    /// The sessions, as the data tool returned them.
    pub snapshot: Prop<PriceTrendSnapshot>,
    /// The overlay the Bot picked first (moving averages by default).
    pub overlay: Prop<Option<PriceOverlay>>,
    /// The lower pane the Bot picked first (none by default).
    pub indicator: Prop<Option<PriceIndicator>>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
    /// What screen readers say of the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

const OVERLAYS: [PriceOverlay; 4] = [
    PriceOverlay::Ma,
    PriceOverlay::Ema,
    PriceOverlay::Boll,
    PriceOverlay::None,
];
const PANES: [PriceIndicator; 4] = [
    PriceIndicator::Macd,
    PriceIndicator::Rsi,
    PriceIndicator::Kdj,
    PriceIndicator::None,
];

pub(crate) const fn overlay_of(o: PriceOverlay) -> KLineOverlay {
    match o {
        PriceOverlay::Ma => KLineOverlay::Ma,
        PriceOverlay::Ema => KLineOverlay::Ema,
        PriceOverlay::Boll => KLineOverlay::Boll,
        PriceOverlay::None => KLineOverlay::None,
    }
}

pub(crate) const fn pane_of(i: PriceIndicator) -> KLineIndicator {
    match i {
        PriceIndicator::Macd => KLineIndicator::Macd,
        PriceIndicator::Rsi => KLineIndicator::Rsi,
        PriceIndicator::Kdj => KLineIndicator::Kdj,
        PriceIndicator::None => KLineIndicator::None,
    }
}

/// Candles, volume and indicators. The Bot's props pick the first indicators; two switches above the chart let the
/// reader change the overlay and the lower pane. A session without open, high or low draws only its close.
#[component]
pub fn PriceTrendChart(props: PriceTrendChartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let overlay = signal(
        OVERLAYS
            .iter()
            .position(|o| *o == props.overlay.get().unwrap_or_default())
            .unwrap_or(0),
    );
    let pane = signal(
        PANES
            .iter()
            .position(|p| *p == props.indicator.get().unwrap_or_default())
            .unwrap_or(3),
    );
    let bars = computed(move || {
        props.snapshot.with(|s| {
            let col = |f: &dyn Fn(&crate::cards::spec::PriceBar) -> Option<f64>| {
                s.bars
                    .iter()
                    .map(|b| f(b).unwrap_or(f64::NAN))
                    .collect::<Vec<_>>()
            };
            let dates: Vec<String> = s.bars.iter().map(|b| b.date.to_string()).collect();
            crate::core::kline::bars_from_columns(
                &dates,
                &col(&|b| b.open),
                &col(&|b| b.high),
                &col(&|b| b.low),
                &col(&|b| Some(b.close)),
                &col(&|b| b.volume.map(|v| v as f64)),
            )
        })
    });
    let words = move || &labels(props.locale.get()).indicators;
    let mark = move |up: bool| {
        let locale = props.locale.get();
        let c = PriceConvention::resolve(props.convention.get(), locale);
        let color = direction_class(
            Some(if up {
                crate::core::format::Direction::Up
            } else {
                crate::core::format::Direction::Down
            }),
            c,
        )
        .trim_start_matches("text-");
        Some(SharedString::from(format!("fill-{color} stroke-{color}")))
    };
    // A segment shows the indicator's code ("MA", not "MA moving average") so both switches fit on one row.
    let code = |label: &'static str| SharedString::from(label.split(' ').next().unwrap_or(label));
    let names = move |w: &crate::cards::labels::IndicatorLabels| {
        (
            vec![code(w.ma), code(w.ema), code(w.boll), code(w.none)],
            vec![code(w.macd), code(w.rsi), code(w.kdj), code(w.none)],
        )
    };
    view()
        .app_class(cls("gap-2"))
        .child(dynamic(move || {
            let w = words();
            let (o, p) = names(w);
            view()
                .app_class(cls("flex-row flex-wrap items-center gap-x-3 gap-y-1"))
                .child(props.snapshot.with(|s| {
                    caption(price_caption(
                        &s.currency,
                        s.adjustment_basis,
                        props.locale.get(),
                    ))
                }))
                .child(view().app_class(cls("flex-1")))
                .child(text(w.main).app_class(cls("text-xs text-muted-foreground")))
                .child(segmented(o.into_iter().enumerate(), overlay))
                .child(text(w.pane).app_class(cls("text-xs text-muted-foreground")))
                .child(segmented(p.into_iter().enumerate(), pane))
        }))
        .child(
            kline_view(
                bars,
                computed(Vec::new),
                KLineProps {
                    data: Prop::new(Rows::from_columns(0, [])),
                    session: Prop::new(KLineSession::Trading),
                    panes: Prop::new(Vec::new()),
                    overlay: Prop::bind(move || overlay_of(OVERLAYS[overlay.get()])),
                    indicator: Prop::bind(move || pane_of(PANES[pane.get()])),
                    indicators: Prop::new(None),
                    volume: Prop::new(true),
                    chart_type: Prop::new(KLineChartType::Candle),
                    price_scale: Prop::new(KLinePriceScale::Linear),
                    tools: Prop::new(None),
                    locale: props.locale,
                    up_class: Prop::bind(move || mark(true)),
                    down_class: Prop::bind(move || mark(false)),
                    flat_class: Prop::new(cls("fill-muted-foreground stroke-muted-foreground")),
                    line_class: Prop::new(None),
                    compares: Prop::new(Vec::new()),
                    compare_classes: Prop::new(Vec::new()),
                    drawings: Prop::new(Vec::new()),
                    drawing_classes: Prop::new(Vec::new()),
                    drawing_tool: Prop::new(None),
                    series_classes: Prop::new(
                        SERIES
                            .iter()
                            .map(|s| SharedString::from(format!("stroke-{s}")))
                            .collect(),
                    ),
                    grid_class: Prop::new(cls("stroke-border")),
                    crosshair_class: Prop::new(cls("stroke-muted-foreground")),
                    label_class: Prop::new(cls(TICK)),
                    tag_class: Prop::new(cls("rounded-sm bg-muted px-1")),
                    liquidations: Prop::new(None),
                    liquidation_class: Prop::new(None),
                    volume_profile: Prop::new(false),
                    volume_profile_class: Prop::new(None),
                    markers: Prop::new(Vec::new()),
                    marker_class: Prop::new(None),
                    risk_class: Prop::new(None),
                    extremes: Prop::new(false),
                    adjustment_cutoff: Prop::new(None),
                    reference_class: Prop::new(None),
                    linked_range: Prop::new(None),
                    linked_crosshair: Prop::new(None),
                    accessibility_label: Prop::bind(move || props.accessibility_label.get()),
                },
                Callbacks::default(),
            )
            .app_class(cls("h-84")),
        )
}
