//! `<ShareholdingCard>`: the largest holders with their percent and shares, under the totals.

use nsh_core::prelude::*;

use super::common::{caption, cls};
use super::data::{count_text, percent_text};
use super::labels::labels;
use super::spec::ShareholdingSnapshot;
use crate::base::Locale;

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
            let mut summary = vec![(words.labelled)(words.total_holders, &count_text(Some(s.total_holders as f64), locale))];
            if let Some(free) = s.free_float_percent {
                summary.push((words.labelled)(words.free_float, &percent_text(Some(free), locale)));
            }
            view()
                .app_class(cls("gap-2"))
                .child(caption(summary.join(" · ")))
                .child(
                    view().app_class(cls("gap-1")).children(
                        s.holders
                            .iter()
                            .map(|h| {
                                view()
                                    .app_class(cls("flex-row items-center gap-3 border-b border-border pb-1"))
                                    .child(
                                        text(h.name.clone())
                                            .number_of_lines(1)
                                            .app_class(cls("min-w-0 flex-1 text-sm text-foreground")),
                                    )
                                    .child(
                                        text(percent_text(Some(h.held_percent), locale))
                                            .app_class(cls("w-16 shrink-0 text-right text-sm tabular-nums text-foreground")),
                                    )
                                    .child(
                                        text(count_text(Some(h.held_shares as f64), locale)).app_class(cls(
                                            "w-20 shrink-0 text-right text-xs tabular-nums text-muted-foreground",
                                        )),
                                    )
                            })
                            .collect::<Vec<_>>(),
                    ),
                )
        })
    })
}
