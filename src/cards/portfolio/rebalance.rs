//! `<Rebalance>`: each part's share now against its target, and what to buy or sell to get back.

use nsh_core::prelude::*;

use super::labels::portfolio_labels;
use super::spec::{RebalanceRow, RebalanceSnapshot};
use super::{Side, cents, figure, head, row};
use crate::base::{Locale, Tone, badge};
use crate::cards::common::{caption, cls};
use crate::cards::data::percent_text;
use crate::core::format::format_money;

/// The props of [`Rebalance`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RebalanceProps {
    /// The parts and the portfolio's value, as the tool returned them.
    pub snapshot: Prop<RebalanceSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// What to do with a part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Trade {
    /// Sell this much money of it.
    Sell(f64),
    /// Buy this much.
    Buy(f64),
    /// Leave it: it is within the tolerance.
    Hold,
}

/// The trade that brings `r` to its target in a portfolio worth `total`, unless it is within `tolerance` points.
#[must_use]
pub fn trade(r: &RebalanceRow, total: f64, tolerance: f64) -> Trade {
    let off = cents(r.current_percent - r.target_percent);
    if off.abs() <= tolerance {
        return Trade::Hold;
    }
    let amount = cents(off.abs() / 100.0 * total);
    if off > 0.0 {
        Trade::Sell(amount)
    } else {
        Trade::Buy(amount)
    }
}

/// A sentence on the part furthest off its target, or that all are on target.
fn intro(s: &RebalanceSnapshot, tolerance: f64, locale: Locale) -> String {
    let w = portfolio_labels(locale);
    let furthest = s
        .rows
        .iter()
        .map(|r| (r, cents(r.current_percent - r.target_percent)))
        // The first of equals: `max_by` keeps the last.
        .rev()
        .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
    match furthest {
        Some((r, off)) if off.abs() > tolerance => {
            let p = percent_text(Some(off.abs()), locale);
            if off > 0.0 {
                (w.over_target)(&r.label, &p)
            } else {
                (w.under_target)(&r.label, &p)
            }
        }
        _ => (w.all_on_target)(&percent_text(Some(tolerance), locale)),
    }
}

/// The part furthest off in a sentence, then a line per part: its share now, its target, and the trade (sell or buy
/// an amount, or hold), estimated at the snapshot's prices before fees.
#[component]
pub fn Rebalance(props: RebalanceProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let w = portfolio_labels(locale);
        let l = locale.format();
        props.snapshot.with(|s| {
            let tolerance = s.tolerance.unwrap_or(2.0);
            let lines = s.rows.iter().map(|r| {
                let action = match trade(r, s.total_value, tolerance) {
                    t @ (Trade::Sell(a) | Trade::Buy(a)) => {
                        let verb = if matches!(t, Trade::Sell(_)) {
                            w.sell
                        } else {
                            w.buy
                        };
                        view()
                            .app_class(cls("flex-row items-center gap-2"))
                            .child(badge(verb, Tone::Neutral))
                            .child(text(format_money(Some(a), false, l)).app_class(cls(
                                "text-sm font-semibold tabular-nums text-foreground",
                            )))
                            .into_element()
                    }
                    Trade::Hold => figure(w.hold, "text-muted-foreground"),
                };
                row(
                    vec![
                        (1.2, Side::Start, figure(r.label.clone(), "text-foreground")),
                        (
                            1.0,
                            Side::End,
                            figure(
                                percent_text(Some(r.current_percent), locale),
                                "text-foreground",
                            ),
                        ),
                        (
                            1.0,
                            Side::End,
                            figure(
                                percent_text(Some(r.target_percent), locale),
                                "text-muted-foreground",
                            ),
                        ),
                        (1.8, Side::End, action),
                    ],
                    false,
                )
            });
            view()
                .app_class(cls("gap-2"))
                .child(caption(intro(s, tolerance, locale)))
                .child(
                    view()
                        .child(row(
                            vec![
                                (1.2, Side::Start, head(w.part)),
                                (1.0, Side::End, head(w.current)),
                                (1.0, Side::End, head(w.target)),
                                (1.8, Side::End, head((w.trade)(&s.currency))),
                            ],
                            true,
                        ))
                        .children(lines.collect::<Vec<_>>()),
                )
                .child(caption((w.estimate)(&s.as_of)))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(current: f64, target: f64) -> RebalanceRow {
        RebalanceRow {
            label: "x".into(),
            current_percent: current,
            target_percent: target,
        }
    }

    #[test]
    fn a_trade_moves_the_gap_in_money() {
        assert_eq!(
            trade(&part(52.0, 45.0), 1_286_420.35, 2.0),
            Trade::Sell(90_049.42)
        );
        assert_eq!(
            trade(&part(23.0, 30.0), 1_286_420.35, 2.0),
            Trade::Buy(90_049.42)
        );
        assert_eq!(trade(&part(12.0, 13.5), 1_286_420.35, 2.0), Trade::Hold);
    }
}
