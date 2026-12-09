//! `<CashflowList>`: dividends, distributions and interest by date, with where each stands.

use nsh_core::prelude::*;

use super::labels::{PortfolioLabels, portfolio_labels};
use super::spec::{CashflowKind, CashflowSnapshot, CashflowStatus};
use crate::base::Locale;
use crate::cards::common::{caption, classes, cls};
use crate::core::format::format_money;

/// The props of [`CashflowList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CashflowListProps {
    /// The payments, as the tool returned them.
    pub snapshot: Prop<CashflowSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

const fn kind(w: &PortfolioLabels, k: CashflowKind) -> &'static str {
    match k {
        CashflowKind::Dividend => w.dividend,
        CashflowKind::Distribution => w.distribution,
        CashflowKind::Interest => w.interest,
    }
}

const fn status(w: &PortfolioLabels, s: CashflowStatus) -> (&'static str, &'static str) {
    match s {
        CashflowStatus::Expected => (w.expected, "text-muted-foreground"),
        CashflowStatus::Announced => (w.announced, "text-foreground"),
        CashflowStatus::Received => (w.received, "text-muted-foreground"),
    }
}

/// The upcoming total, when the tool added it up, then a line per payment: its date, the payer and what it is, the
/// amount and where it stands (expected, announced, received).
#[component]
pub fn CashflowList(props: CashflowListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let w = portfolio_labels(locale);
        let l = locale.format();
        props.snapshot.with(|s| {
            let head = s.upcoming_total.map(|total| {
                view()
                    .app_class(cls("flex-row flex-wrap items-baseline gap-2"))
                    .child(
                        text(format!(
                            "{} {}",
                            s.currency,
                            format_money(Some(total), false, l)
                        ))
                        .app_class(cls("text-2xl font-semibold tabular-nums text-foreground")),
                    )
                    .children(s.upcoming_days.map(|d| caption((w.upcoming)(d))))
            });
            let lines = s.entries.iter().map(|e| {
                let (said, ink) = status(w, e.status);
                view()
                    .app_class(cls(
                        "flex-row items-center gap-3 border-b border-border py-2.5",
                    ))
                    .child(
                        text(e.date.clone())
                            .app_class(cls("w-24 text-xs tabular-nums text-muted-foreground")),
                    )
                    .child(
                        view()
                            .app_class(cls("min-w-0 flex-1"))
                            .child(
                                text(e.name.clone())
                                    .number_of_lines(1)
                                    .app_class(cls("text-sm text-foreground")),
                            )
                            .child(caption(kind(w, e.kind))),
                    )
                    .child(
                        view()
                            .app_class(cls("items-end"))
                            .child(text(format_money(Some(e.amount), false, l)).app_class(cls(
                                "text-sm font-semibold tabular-nums text-foreground",
                            )))
                            .child(text(said).app_class(classes(format!("text-xs {ink}")))),
                    )
            });
            view()
                .app_class(cls("gap-1"))
                .children(head)
                .children(lines.collect::<Vec<_>>())
        })
    })
}
