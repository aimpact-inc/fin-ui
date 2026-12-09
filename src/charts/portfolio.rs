//! The asset-management charts: a portfolio's performance against its benchmark, and a yield curve. Each is the body
//! of its widget: the app's frame holds the title and the date.

use nsh_base::plot::{Curve, Scale, TickFormat, grid, line, plot, plot_axis};
use nsh_core::{
    element::{Rows, Style as ElementStyle},
    prelude::*,
};

use super::finance::{
    LegendEntry, TICK, caption, cls, date_axis, gapped_line, key, legend, owned, right_axis, series,
};
use crate::base::{Locale, PriceConvention, direction_class, segmented};
use crate::cards::data::{RebasedChange, percent_text, rebased, relative_change};
use crate::cards::portfolio::labels::portfolio_labels;
use crate::cards::portfolio::points_text;
use crate::cards::portfolio::spec::{NavSnapshot, YieldCurveSnapshot};

/// The props of [`NavChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavChartProps {
    /// The values, as the portfolio tool returned them.
    pub snapshot: Prop<NavSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a gain takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
    /// What screen readers say of the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The ISO date `months` months before `date` (`2026-12-05`, 3 → `2026-09-05`). The day is kept as it is, so the
/// result is only for ordering against other ISO dates.
#[must_use]
pub fn months_before(date: &str, months: u32) -> String {
    let year: i32 = date.get(0..4).and_then(|y| y.parse().ok()).unwrap_or(0);
    let month: i32 = date.get(5..7).and_then(|m| m.parse().ok()).unwrap_or(1);
    let day = date.get(8..10).unwrap_or("01");
    let total = year * 12 + (month - 1) - months as i32;
    format!(
        "{:04}-{:02}-{day}",
        total.div_euclid(12),
        total.rem_euclid(12) + 1
    )
}

/// The id of the window that covers all the dates.
const ALL: usize = 5;

/// The windows the switch offers, as `(label index, first date index)`: 1M, 3M, 6M, YTD and 1Y when the dates reach
/// back past their start, and always all of them. A window starts on the last date on or before its cutoff, so its
/// change is counted from the close before it.
#[must_use]
pub fn windows(dates: &[SharedString]) -> Vec<(usize, usize)> {
    let (Some(first), Some(last)) = (dates.first(), dates.last()) else {
        return vec![(ALL, 0)];
    };
    let cutoffs = [
        months_before(last, 1),
        months_before(last, 3),
        months_before(last, 6),
        format!("{}-01-01", last.get(0..4).unwrap_or("0000")),
        months_before(last, 12),
    ];
    let mut found: Vec<(usize, usize)> = cutoffs
        .iter()
        .enumerate()
        .filter(|(_, cutoff)| first.as_ref() < cutoff.as_str())
        .map(|(i, cutoff)| {
            let start = dates
                .iter()
                .rposition(|d| d.as_ref() <= cutoff.as_str())
                .unwrap_or(0);
            (i, start)
        })
        .collect();
    found.push((ALL, 0));
    found
}

fn change_since_start(values: &[Option<f64>]) -> Vec<Option<f64>> {
    (0..values.len())
        .map(|at| match rebased(values, at) {
            RebasedChange::Value(v) => v,
            RebasedChange::AboveRange | RebasedChange::BelowRange => None,
        })
        .collect()
}

/// The portfolio's change over the chosen window against its benchmark's (dashed), how far ahead or behind it is,
/// and a switch of windows (1M to all).
#[component]
pub fn NavChart(props: NavChartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    // The window's id, so the choice holds when the history grows or shrinks.
    let chosen = signal(ALL);
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let words = portfolio_labels(locale);
        props.snapshot.with(|s| {
            let offered = windows(&s.dates);
            let want = chosen.get();
            let start = offered
                .iter()
                .find(|(id, _)| *id == want)
                .map_or(0, |(_, start)| *start);
            let dates: Vec<SharedString> = s.dates[start..].to_vec();
            let last = dates.len().saturating_sub(1);
            let own = s.portfolio.values.get(start..).unwrap_or_default();
            let own_delta = relative_change(own, last, locale);
            let mut entries = vec![LegendEntry {
                label: s.portfolio.name.to_string(),
                color: series(0),
                dashed: false,
                delta: Some((
                    own_delta.text.clone(),
                    direction_class(own_delta.direction, convention),
                    locale.spoken(&own_delta.text),
                )),
            }];
            let mut lines = gapped_line(&change_since_start(own), 0, false);
            let mut gap_line = None;
            if let Some(b) = &s.benchmark {
                let theirs = b.values.get(start..).unwrap_or_default();
                let delta = relative_change(theirs, last, locale);
                entries.push(LegendEntry {
                    label: (words.benchmark)(&b.name),
                    color: series(5),
                    dashed: true,
                    delta: Some((
                        delta.text.clone(),
                        direction_class(delta.direction, convention),
                        locale.spoken(&delta.text),
                    )),
                });
                lines.extend(gapped_line(&change_since_start(theirs), 5, true));
                let ends = |v: &[Option<f64>]| match rebased(v, last) {
                    RebasedChange::Value(x) => x,
                    _ => None,
                };
                if let (Some(a), Some(z)) = (ends(own), ends(theirs)) {
                    let gap = a - z;
                    let p = points_text(gap, locale);
                    gap_line = Some(caption(if gap >= 0.0 {
                        (words.ahead)(&p)
                    } else {
                        (words.behind)(&p)
                    }));
                }
            }
            let rows = Rows::from_columns(
                dates.len(),
                [(
                    SharedString::from("i"),
                    (0..dates.len()).map(|i| i as f64).collect(),
                )],
            );
            view()
                .app_class(cls("gap-2"))
                .children((offered.len() > 1).then(|| {
                    segmented(
                        offered
                            .iter()
                            .map(|(id, _)| (*id, SharedString::from(words.ranges[*id]))),
                        chosen,
                    )
                }))
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap items-center gap-x-3 gap-y-1"))
                        .child(legend(entries))
                        .children(gap_line),
                )
                .child(
                    plot()
                        .data(rows)
                        .x(key("i"))
                        .x_scale(Some(Scale::Linear {
                            domain: Some([0.0, last as f64]),
                            reverse: false,
                        }))
                        .interactive(false)
                        .accessibility_label(props.accessibility_label.get())
                        .app_class(cls("mr-14 mb-6 h-48"))
                        .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
                        .child(
                            grid()
                                .y(Some(vec![0.0]))
                                .app_class(cls("stroke-muted-foreground")),
                        )
                        .children(lines)
                        .child(right_axis(move |v| percent_text(Some(v), locale)))
                        .child(date_axis(dates)),
                )
        })
    })
}

/// The props of [`YieldCurve`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct YieldCurveProps {
    /// The curves, as the tool returned them.
    pub snapshot: Prop<YieldCurveSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// What screen readers say of the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Where a tenor sits on the x axis: the log of its years, so one month, three months and a year are as far apart as
/// the long end's tenors.
#[must_use]
pub fn tenor_position(years: f64) -> f64 {
    years.ln()
}

/// The tenor the sentence is about: 10 years when the curve has it, else the longest.
fn key_tenor(s: &YieldCurveSnapshot) -> Option<usize> {
    s.tenors
        .iter()
        .position(|t| (t.years - 10.0).abs() < 1e-9)
        .or_else(|| s.tenors.len().checked_sub(1))
}

/// Yields across maturities: the current curve solid with a dot per tenor, earlier ones dashed, the tenors below on
/// a log scale, and a sentence on the 10-year yield against the first earlier curve.
#[component]
pub fn YieldCurve(props: YieldCurveProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let words = portfolio_labels(locale);
        props.snapshot.with(|s| {
            let xs: Vec<f64> = s.tenors.iter().map(|t| tenor_position(t.years)).collect();
            let names: Vec<SharedString> = s.tenors.iter().map(|t| t.label.clone()).collect();
            let colors = [0usize, 5, 2, 3];
            let entries = s
                .curves
                .iter()
                .enumerate()
                .map(|(i, c)| LegendEntry {
                    label: c.label.to_string(),
                    color: series(colors[i % 4]),
                    dashed: i > 0,
                    delta: None,
                })
                .collect();
            let curves = s.curves.iter().enumerate().map(|(i, c)| {
                let points: Vec<(f64, f64)> = xs
                    .iter()
                    .zip(&c.yields)
                    .filter_map(|(x, y)| y.map(|y| (*x, y)))
                    .collect();
                let swatch = series(colors[i % 4]);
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
                    .dot(i == 0)
                    .dot_class(owned(format!(
                        "size-2 rounded-full border-2 border-{swatch} bg-card"
                    )))
                    .app_class(owned(format!("stroke-{swatch} stroke-2")))
                    .inline_style(if i > 0 {
                        super::finance::dash()
                    } else {
                        ElementStyle::default()
                    })
                    .into_element()
            });
            let sentence = key_tenor(s).and_then(|k| {
                let now = s.curves.first()?.yields.get(k).copied().flatten()?;
                let tenor = &s.tenors[k].label;
                let y = percent_text(Some(now), locale);
                Some(
                    match s
                        .curves
                        .get(1)
                        .and_then(|c| c.yields.get(k).copied().flatten().map(|then| (c, then)))
                    {
                        Some((c, then)) => {
                            let diff = crate::cards::portfolio::cents(now - then);
                            let higher = (diff != 0.0).then_some(diff > 0.0);
                            (words.curve_versus)(
                                tenor,
                                &y,
                                &points_text(diff, locale),
                                &c.label,
                                higher,
                            )
                        }
                        None => (words.curve_now)(tenor, &y),
                    },
                )
            });
            let lowest = xs.first().copied().unwrap_or(0.0);
            let highest = xs.last().copied().unwrap_or(1.0);
            let rows = Rows::from_columns(xs.len(), [(SharedString::from("x"), xs.clone())]);
            view()
                .app_class(cls("gap-2"))
                .children(s.name.clone().map(caption))
                .child(legend(entries))
                .child(
                    plot()
                        .data(rows)
                        .x(key("x"))
                        .x_scale(Some(Scale::Linear {
                            domain: Some([lowest, highest]),
                            reverse: false,
                        }))
                        .interactive(false)
                        .accessibility_label(props.accessibility_label.get())
                        .app_class(cls("mr-14 mb-6 h-40"))
                        .child(grid().ticks(Some(3)).app_class(cls("stroke-border")))
                        .children(curves.collect::<Vec<_>>())
                        .child(right_axis(move |v| percent_text(Some(v), locale)))
                        .child(
                            plot_axis()
                                .tick_values(Some(xs.clone()))
                                .format(Some(TickFormat::from_fn(move |v, _| {
                                    xs.iter()
                                        .position(|x| (x - v).abs() < 1e-9)
                                        .and_then(|i| names.get(i).cloned())
                                        .unwrap_or_default()
                                })))
                                .label_class(owned(format!("pt-2 {TICK}"))),
                        ),
                )
                .children(sentence.map(caption))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn months_before_crosses_years() {
        assert_eq!(months_before("2026-12-05", 3), "2026-09-05");
        assert_eq!(months_before("2026-02-28", 3), "2025-11-28");
        assert_eq!(months_before("2026-01-31", 12), "2025-01-31");
    }

    #[test]
    fn a_window_needs_dates_before_its_start() {
        let dates: Vec<SharedString> = [
            "2026-05-29",
            "2026-06-30",
            "2026-09-04",
            "2026-11-04",
            "2026-12-04",
        ]
        .map(SharedString::from)
        .to_vec();
        // 1M starts at 11-04 (on the cutoff), 3M at 09-04, 6M at 05-29 (the last before 06-04), YTD and 1Y reach past
        // the first date, so they are not offered.
        assert_eq!(windows(&dates), vec![(0, 3), (1, 2), (2, 0), (5, 0)]);
    }
}
