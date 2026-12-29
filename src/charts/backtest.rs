//! The backtest report's curves: the account's equity against its starting capital, over its drawdown.

use nsh_base::plot::{
    AreaY0, AxisPlacement, Curve, Scale, TickFormat, area, grid, line, plot, plot_axis,
};
use nsh_core::{element::Rows, prelude::*};

use super::finance::{LegendEntry, TICK, cls, date_axis, key, legend, owned, right_axis};
use super::options::{fill, xy_line};
use crate::base::{Locale, PriceConvention};
use crate::cards::backtest::labels::backtest_labels;
use crate::cards::backtest::model::BacktestCurve;
use crate::cards::data::{amount_text, computed_percent_text};
use crate::cards::labels::derivatives;
use crate::core::format::Direction;

/// `values` over the rows `from..=to`, as `(i, v)` columns.
fn rows(values: &[f64], (from, to): (usize, usize)) -> Rows {
    Rows::from_columns(
        to - from + 1,
        [
            (
                SharedString::from("i"),
                (from..=to).map(|i| i as f64).collect(),
            ),
            (SharedString::from("v"), values[from..=to].to_vec()),
        ],
    )
}

/// One dot on the equity curve.
fn mark(values: &[f64], at: usize) -> AnyElement {
    line()
        .data(Some(rows(values, (at, at))))
        .x(key("i"))
        .y(key("v"))
        .dot(true)
        .dot_class(cls("size-2 rounded-full bg-chart-1"))
        .into_element()
}

/// The equity line with the starting capital dashed, and the drawdown under it on the same dates. `held` shades the
/// rows a picked trade was open on, with a dot at its entry and exit.
pub(crate) fn curves(
    curve: &BacktestCurve,
    capital: f64,
    decimals: u16,
    held: Option<(usize, usize)>,
    locale: Locale,
    convention: PriceConvention,
    label: Option<SharedString>,
) -> View {
    let words = backtest_labels(locale);
    let fall = fill(Direction::Down, convention);
    let last = curve.equity.len() - 1;
    // One point has no width to span: center it.
    let domain = if last == 0 {
        [-1.0, 1.0]
    } else {
        [0.0, last as f64]
    };
    let across = || {
        Some(Scale::Linear {
            domain: Some(domain),
            reverse: false,
        })
    };
    let entry = |label: &str, color, dashed| LegendEntry {
        label: label.to_owned(),
        color,
        dashed,
        delta: None,
    };
    let equity = plot()
        .data(rows(&curve.equity, (0, last)))
        .x(key("i"))
        .y(key("v"))
        .x_scale(across())
        .interactive(false)
        .accessibility_label(label)
        .app_class(cls("mr-14 h-40"))
        .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
        .children(held.map(|span| {
            area()
                .data(Some(rows(&curve.equity, span)))
                .x(key("i"))
                .y1(key("v"))
                .curve(Curve::Linear)
                .app_class(cls("fill-chart-1/20"))
        }))
        .child(xy_line(
            &[(domain[0], capital), (domain[1], capital)],
            "stroke-muted-foreground stroke-1".to_owned(),
            true,
        ))
        .child(
            line()
                .curve(Curve::Linear)
                .dot(last == 0)
                .dot_class(cls("size-1.5 rounded-full bg-chart-1"))
                .app_class(cls("stroke-chart-1 stroke-2")),
        )
        .children(
            held.map(|(from, to)| vec![mark(&curve.equity, from), mark(&curve.equity, to)])
                .unwrap_or_default(),
        )
        .child(right_axis(move |v| amount_text(Some(v), decimals, locale)));
    let worst = curve.max_drawdown.value * 100.0;
    let drawdown = plot()
        .data(rows(&curve.underwater, (0, last)))
        .x(key("i"))
        .y(key("v"))
        .x_scale(across())
        .interactive(false)
        .accessibility_label(Some(
            format!(
                "{} {}",
                derivatives(locale).max_drawdown,
                computed_percent_text(worst, locale)
            )
            .into(),
        ))
        .app_class(cls("mr-14 mb-6 h-16"))
        .child(
            grid()
                .y(Some(vec![0.0]))
                .app_class(cls("stroke-muted-foreground")),
        )
        .child(
            area()
                .y0(Some(AreaY0::Value(0.0)))
                .curve(Curve::Linear)
                .app_class(owned(format!("fill-{fall}/20 stroke-{fall} stroke-1"))),
        )
        .child(
            plot_axis()
                .placement(AxisPlacement::Right)
                .tick_values(Some(if worst < 0.0 {
                    vec![0.0, worst]
                } else {
                    vec![0.0]
                }))
                .format(Some(TickFormat::from_fn(move |v, _| {
                    computed_percent_text(v, locale).into()
                })))
                .label_class(owned(format!("pl-2 {TICK}"))),
        )
        .child(date_axis(curve.dates.clone()));
    view()
        .app_class(cls("gap-2"))
        .child(legend(vec![
            entry(words.equity, "chart-1", false),
            entry(words.initial_capital, "muted-foreground", true),
        ]))
        .child(equity)
        .child(text(words.drawdown).app_class(cls("text-xs text-muted-foreground")))
        .child(drawdown)
}
