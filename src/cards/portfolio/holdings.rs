//! `<Holdings>`: a portfolio's positions with their weight, value, today's move, gain and a short trend.

use nsh_base::plot::{Curve, line, plot};
use nsh_core::{
    element::{RowAccessor, Rows},
    prelude::*,
};

use super::labels::portfolio_labels;
use super::spec::{Holding, HoldingsSnapshot};
use super::{Side, figure, head, row, signed_percent, tone};
use crate::base::{Locale, PriceConvention, direction_class, weight_bar};
use crate::cards::common::{caption, classes, cls};
use crate::cards::data::percent_text;
use crate::core::format::{format_money, format_percent_change_in};

/// The props of [`Holdings`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HoldingsProps {
    /// The positions, as the portfolio tool returned them.
    pub snapshot: Prop<HoldingsSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a gain takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// A small line of recent closes, in the color of its move from the first to the last.
fn sparkline(values: &[f64], convention: PriceConvention) -> AnyElement {
    let change = match (values.first(), values.last()) {
        (Some(a), Some(b)) => Some(b - a),
        _ => None,
    };
    let color = direction_class(super::direction(change), convention).trim_start_matches("text-");
    let rows = Rows::from_columns(
        values.len(),
        [
            (
                SharedString::from("i"),
                (0..values.len()).map(|i| i as f64).collect(),
            ),
            (SharedString::from("v"), values.to_vec()),
        ],
    );
    plot()
        .data(rows)
        .x(RowAccessor::key("i"))
        .y(RowAccessor::key("v"))
        .interactive(false)
        .app_class(cls("h-6 w-16"))
        .child(
            line()
                .curve(Curve::Linear)
                .app_class(classes(format!("stroke-{color} stroke-2"))),
        )
        .into_element()
}

/// The columns' shares of the width: name, weight, value, today, gain, return, trend.
const GROW: [f32; 7] = [1.4, 1.5, 1.3, 0.9, 1.6, 1.4, 0.9];

fn position(
    h: &Holding,
    heaviest: f64,
    locale: Locale,
    convention: PriceConvention,
    trend: bool,
) -> View {
    let l = locale.format();
    let name = view()
        .child(
            text(h.name.clone())
                .number_of_lines(1)
                .app_class(cls("text-sm text-foreground")),
        )
        .child(
            text(h.symbol.clone())
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground")),
        );
    let weight = view()
        .app_class(cls("flex-row items-center gap-2"))
        // Against the heaviest position, so the differences show.
        .child(weight_bar(
            h.weight_percent / heaviest * 100.0,
            "bg-chart-1",
            "w-10",
        ))
        .child(
            text(percent_text(Some(h.weight_percent), locale))
                .app_class(cls("w-11 text-right text-sm tabular-nums text-foreground")),
        );
    let gain_rate = format_percent_change_in(h.gain_percent, l);
    let mut cells = vec![
        (GROW[0], Side::Start, name.into_element()),
        (GROW[1], Side::End, weight.into_element()),
        (
            GROW[2],
            Side::End,
            figure(
                format_money(Some(h.market_value), false, l),
                "text-foreground",
            ),
        ),
        (
            GROW[3],
            Side::End,
            figure(
                signed_percent(h.day_change_percent, locale),
                tone(h.day_change_percent, convention),
            ),
        ),
        (
            GROW[4],
            Side::End,
            figure(format_money(h.gain, true, l), tone(h.gain, convention)),
        ),
        (
            GROW[5],
            Side::End,
            figure(
                gain_rate.text,
                &format!(
                    "font-medium {}",
                    direction_class(gain_rate.direction, convention)
                ),
            ),
        ),
    ];
    if trend {
        cells.push((
            GROW[6],
            Side::End,
            match &h.trend {
                Some(values) if values.len() > 1 => sparkline(values, convention),
                _ => figure("", ""),
            },
        ));
    }
    row(cells, false)
}

/// One line per position: name and code, a bar of its weight, market value, today's move, gain or loss in money and
/// in percent, and a sparkline of recent closes when the tool sent them.
#[component]
pub fn Holdings(props: HoldingsProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let words = portfolio_labels(locale);
        props.snapshot.with(|s| {
            let trend = s
                .holdings
                .iter()
                .any(|h| h.trend.as_ref().is_some_and(|t| t.len() > 1));
            let mut header = vec![
                (GROW[0], Side::Start, head(words.holding)),
                (GROW[1], Side::End, head(words.weight)),
                (GROW[2], Side::End, head((words.market_value)(&s.currency))),
                (GROW[3], Side::End, head(words.day)),
                (GROW[4], Side::End, head((words.gain)(&s.currency))),
                (GROW[5], Side::End, head(words.gain_percent)),
            ];
            if trend {
                header.push((
                    GROW[6],
                    Side::End,
                    head((words.trend)(s.trend_days.unwrap_or(7))),
                ));
            }
            let shown = s.holdings.len();
            let heaviest = s
                .holdings
                .iter()
                .map(|h| h.weight_percent)
                .fold(f64::MIN_POSITIVE, f64::max);
            view()
                .app_class(cls("gap-2"))
                .children(
                    s.total_count
                        .filter(|t| *t as usize > shown)
                        .map(|t| caption((words.showing)(shown, t))),
                )
                .child(
                    view().child(row(header, true)).children(
                        s.holdings
                            .iter()
                            .map(|h| position(h, heaviest, locale, convention, trend))
                            .collect::<Vec<_>>(),
                    ),
                )
        })
    })
}
