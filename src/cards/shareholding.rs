//! `<ShareholdingCard>`: the largest holders with their percent, a bar of it and their shares, under the totals.

use nsh_core::prelude::*;

use super::common::{caption, cls};
use super::data::{count_text, percent_text};
use super::labels::labels;
use super::spec::ShareholdingSnapshot;
use crate::base::{Locale, weight_bar};

/// The props of [`ShareholdingCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ShareholdingCardProps {
    /// The holdings, as the data tool returned them.
    pub snapshot: Prop<ShareholdingSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// Holders by name, percent held and shares held.
#[component]
pub fn ShareholdingCard(props: ShareholdingCardProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let words = labels(locale);
        props.snapshot.with(|s| {
            let mut summary = vec![(words.labelled)(
                words.total_holders,
                &count_text(Some(s.total_holders as f64), locale),
            )];
            if let Some(issued) = s.issued_shares {
                summary.push((words.labelled)(
                    words.issued_shares,
                    &count_text(Some(issued as f64), locale),
                ));
            }
            if let Some(free) = s.free_float_percent {
                summary.push((words.labelled)(
                    words.free_float,
                    &percent_text(Some(free), locale),
                ));
            }
            let rows = s
                .holders
                .iter()
                .map(|h| {
                    let note = h.as_of.as_deref().map(words.cell_as_of);
                    holding_row(
                        h.name.clone(),
                        note,
                        h.held_percent,
                        Some(h.held_shares),
                        "bg-chart-3",
                        locale,
                    )
                })
                .chain(s.other_percent.map(|percent| {
                    holding_row(
                        words.other_holders.into(),
                        None,
                        percent,
                        None,
                        "bg-muted-foreground",
                        locale,
                    )
                }))
                .collect::<Vec<_>>();
            view()
                .app_class(cls("gap-2"))
                .child(caption(summary.join(" · ")))
                .child(view().app_class(cls("gap-1")).children(rows))
        })
    })
}

/// One holding: the name with its filing date under it, a bar of its percent of the issued shares, the percent and
/// the shares, when known.
fn holding_row(
    name: SharedString,
    note: Option<String>,
    percent: f64,
    shares: Option<u64>,
    fill_class: &'static str,
    locale: Locale,
) -> View {
    view()
        .app_class(cls(
            "flex-row items-center gap-3 border-b border-border pb-1",
        ))
        .child(
            view()
                .app_class(cls("min-w-0 flex-1"))
                .child(
                    text(name)
                        .number_of_lines(1)
                        .app_class(cls("text-sm text-foreground")),
                )
                .children(note.map(|n| {
                    text(n)
                        .number_of_lines(1)
                        .app_class(cls("text-xs text-muted-foreground"))
                })),
        )
        .child(weight_bar(percent, fill_class, "w-16 shrink-0"))
        .child(text(percent_text(Some(percent), locale)).app_class(cls(
            "w-16 shrink-0 text-right text-sm tabular-nums text-foreground",
        )))
        .child(
            text(shares.map_or_else(String::new, |n| count_text(Some(n as f64), locale)))
                .app_class(cls(
                    "w-20 shrink-0 text-right text-xs tabular-nums text-muted-foreground",
                )),
        )
}
