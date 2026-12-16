//! `<SectorMapChart snapshot={…} />`: sectors in the tool's rank order as a one-column [`Heatmap`](super::heatmap),
//! each row shaded by its price change around zero and labelled with its net inflow (`Banks · +12.3亿`). The reasons
//! the tool gave for blank figures follow the map, since a cell has no room for a cue.

use nsh_core::prelude::*;

use super::finance::{caption, cls};
use super::heatmap::heatmap;
use crate::base::Locale;
use crate::cards::data::{sector_label, sector_reasons};
use crate::cards::labels::{labels, sectors};
use crate::cards::spec::{MetricKind, SectorMapSnapshot};

/// The props of [`SectorMapChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SectorMapChartProps {
    /// The data, as the data tool returned it.
    pub snapshot: Prop<SectorMapSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// What screen readers say of the map as one element; without it, each cell is read on its own.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The caption over a sector map: what its row labels' amounts are, in which currency (`Net inflow · CNY`).
#[must_use]
pub fn sector_caption(s: &SectorMapSnapshot, locale: Locale) -> String {
    format!("{} · {}", sectors(locale).net_inflow, &*s.currency)
}

/// Sectors' price changes, shaded around zero, with their net inflows.
#[component]
pub fn SectorMapChart(props: SectorMapChartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        props.snapshot.with(|s| {
            let rows: Vec<SharedString> = s
                .sectors
                .iter()
                .map(|sector| sector_label(sector, s.unit, locale).into())
                .collect();
            let values: Vec<Vec<Option<f64>>> = s
                .sectors
                .iter()
                .map(|sector| vec![sector.change_percent])
                .collect();
            view()
                .app_class(cls("gap-2"))
                .child(caption(sector_caption(s, locale)))
                .child(
                    heatmap()
                        .rows(rows)
                        .columns(vec![SharedString::from(labels(locale).columns.change)])
                        .values(values)
                        .kind(MetricKind::Percent)
                        .locale(locale)
                        .accessibility_label(props.accessibility_label.get()),
                )
                .children(sector_reasons(s, locale).into_iter().map(caption))
        })
    })
}
