//! `<Contribution>`: two-way bars of what each item added to or took from a total.

use nsh_core::prelude::*;

use super::labels::portfolio_labels;
use super::spec::{ContributionItem, ContributionPeriod, ContributionSnapshot};
use super::{cents, signed_percent, tone};
use crate::base::{Locale, PriceConvention, Tone, badge, segmented};
use crate::cards::common::{caption, classes, cls};

/// The props of [`Contribution`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContributionProps {
    /// The contributions, as the tool returned them.
    pub snapshot: Prop<ContributionSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a gain takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// The items to draw, largest gain first and largest loss last, at most `limit` of them: the biggest by size, so a
/// large loss is never cut for a small gain. The rest come back summed, with their count.
#[must_use]
pub fn ranked(
    items: &[ContributionItem],
    limit: usize,
) -> (Vec<ContributionItem>, Option<(usize, f64)>) {
    let mut by_size = items.to_vec();
    by_size.sort_by(|a, b| b.value.abs().total_cmp(&a.value.abs()));
    let rest = by_size.split_off(limit.min(by_size.len()));
    by_size.sort_by(|a, b| b.value.total_cmp(&a.value));
    let rest = (!rest.is_empty()).then(|| (rest.len(), cents(rest.iter().map(|i| i.value).sum())));
    (by_size, rest)
}

/// A bar from the middle line: right for a gain, left for a loss, its length the item's share of the largest.
fn bar(value: f64, largest: f64, convention: PriceConvention) -> View {
    let share = if largest > 0.0 {
        (value.abs() / largest).min(1.0) as f32
    } else {
        0.0
    };
    let fill = tone(Some(value), convention).replace("text-", "bg-");
    let half = |filled: bool, toward_end: bool| {
        let mut h = view()
            .flex_grow(1.0)
            .basis(px(0.0))
            .app_class(cls("flex-row"));
        if filled {
            let b = view()
                .flex_grow(share)
                .app_class(classes(format!("h-3.5 rounded-sm {fill}")));
            let gap = view().flex_grow(1.0 - share);
            h = if toward_end {
                h.child(gap).child(b)
            } else {
                h.child(b).child(gap)
            };
        }
        h
    };
    view()
        .app_class(cls("flex-1 flex-row items-center"))
        .child(half(value < 0.0, true))
        .child(view().app_class(cls("h-5 w-px bg-border")))
        .child(half(value > 0.0, false))
}

fn period(
    p: &ContributionPeriod,
    limit: usize,
    locale: Locale,
    convention: PriceConvention,
) -> View {
    let words = portfolio_labels(locale);
    let (items, rest) = ranked(&p.items, limit);
    let largest = items.iter().map(|i| i.value.abs()).fold(0.0, f64::max);
    let total = text(signed_percent(Some(p.total), locale)).app_class(classes(format!(
        "text-xs tabular-nums {}",
        tone(Some(p.total), convention)
    )));
    let [before, after] = (words.contribution_intro)(&p.label);
    let lines = items.iter().map(|i| {
        view()
            .app_class(cls(
                "flex-row items-center gap-3 border-b border-border py-2",
            ))
            .child(
                text(i.label.clone())
                    .number_of_lines(1)
                    .app_class(cls("w-28 text-sm text-foreground")),
            )
            .child(bar(i.value, largest, convention))
            .child(
                text(signed_percent(Some(i.value), locale)).app_class(classes(format!(
                    "w-16 text-right text-sm tabular-nums {}",
                    tone(Some(i.value), convention)
                ))),
            )
    });
    let mut chips = Vec::new();
    if let Some(top) = items.first().filter(|i| i.value > 0.0) {
        chips.push(badge((words.top)(&top.label), Tone::Neutral));
    }
    if let Some(drag) = items.last().filter(|i| i.value < 0.0) {
        chips.push(badge((words.drag)(&drag.label), Tone::Neutral));
    }
    if let Some((n, sum)) = rest {
        chips.push(badge(
            (words.rest)(n, &signed_percent(Some(sum), locale)),
            Tone::Neutral,
        ));
    }
    view()
        .app_class(cls("gap-2"))
        .child(
            view()
                .app_class(cls("flex-row flex-wrap items-baseline"))
                .child(caption(before))
                .child(total)
                .child(caption(after)),
        )
        .child(view().children(lines.collect::<Vec<_>>()))
        .children((!chips.is_empty()).then(|| {
            view()
                .app_class(cls("flex-row flex-wrap gap-2"))
                .children(chips)
        }))
}

/// Each item's contribution as a bar from a middle line (gains right, losses left, both in the price colors with
/// their signed figure), the period's total above, the top earner, the biggest drag and the rest below.
#[component]
pub fn Contribution(props: ContributionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let selected = signal(0usize);
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        props.snapshot.with(|s| {
            let at = selected.get().min(s.periods.len().saturating_sub(1));
            let limit = s.limit.unwrap_or(7) as usize;
            view()
                .app_class(cls("gap-3"))
                .children((s.periods.len() > 1).then(|| {
                    segmented(
                        s.periods.iter().map(|p| p.label.clone()).enumerate(),
                        selected,
                    )
                }))
                .children(
                    s.periods
                        .get(at)
                        .map(|p| period(p, limit, locale, convention)),
                )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(label: &'static str, value: f64) -> ContributionItem {
        ContributionItem {
            label: label.into(),
            value,
        }
    }

    #[test]
    fn the_largest_by_size_are_drawn_gains_first() {
        let items = [
            item("a", 0.05),
            item("b", -0.71),
            item("c", 1.24),
            item("d", 0.02),
            item("e", -0.01),
        ];
        let (drawn, rest) = ranked(&items, 3);
        let labels: Vec<_> = drawn.iter().map(|i| i.label.to_string()).collect();
        assert_eq!(labels, ["c", "a", "b"]);
        assert_eq!(rest, Some((2, 0.01)));
        assert_eq!(ranked(&items, 9).1, None);
    }
}
