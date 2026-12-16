//! `<StatementSankeyChart snapshot={…} />`: one period's statement flows as a [`Sankey`](super::sankey::Sankey),
//! under a caption naming the period and currency. The lines, their tones and the links are the snapshot's; this view
//! names no statement line.

use nsh_core::prelude::*;

use super::finance::{caption, cls};
use super::sankey::{SankeyLinkSpec, SankeyNodeSpec, sankey};
use crate::base::Locale;
use crate::cards::data::period_text;
use crate::cards::spec::StatementSankeySnapshot;

/// The props of [`StatementSankeyChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatementSankeyChartProps {
    /// The data, as the data tool returned it.
    pub snapshot: Prop<StatementSankeySnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// What screen readers say of the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The caption over a statement's flows: its period and currency (`FY2025 · HKD`).
#[must_use]
pub fn flow_caption(s: &StatementSankeySnapshot, locale: Locale) -> String {
    format!("{} · {}", period_text(&s.period, locale), &*s.currency)
}

/// One period's flows between the lines of a statement.
#[component]
pub fn StatementSankeyChart(
    props: StatementSankeyChartProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        props.snapshot.with(|s| {
            let nodes: Vec<SankeyNodeSpec> = s
                .nodes
                .iter()
                .map(|n| SankeyNodeSpec {
                    id: n.id.clone(),
                    label: n.label.clone(),
                    tone: n.tone,
                })
                .collect();
            let links: Vec<SankeyLinkSpec> = s
                .links
                .iter()
                .map(|l| SankeyLinkSpec {
                    source: l.source.clone(),
                    target: l.target.clone(),
                    value: l.value,
                })
                .collect();
            view()
                .app_class(cls("gap-2"))
                .child(caption(flow_caption(s, locale)))
                .child(
                    sankey()
                        .nodes(nodes)
                        .links(links)
                        .unit(s.unit)
                        .locale(locale)
                        .accessibility_label(props.accessibility_label.get())
                        .app_class(cls("h-64")),
                )
        })
    })
}
