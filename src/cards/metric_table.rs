//! `<MetricTableCard>`: metrics down, companies across; a row's date shows once under the metric, an odd cell's under its figure.

use nsh_core::prelude::*;

use super::data::metric_table_model;
use super::spec::{MetricTableProps, MetricTableSnapshot};
use crate::base::{Cell, Column, Locale, table};

/// The props of [`MetricTableCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MetricTableCardProps {
    /// The cells, as the data tool returned them.
    pub snapshot: Prop<MetricTableSnapshot>,
    /// The Bot's title and options.
    #[prop(default)]
    pub props: Prop<MetricTableProps>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// The same table as the Data tab.
#[component]
pub fn MetricTableCard(props: MetricTableCardProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let model = props
            .snapshot
            .with(|s| props.props.with(|p| metric_table_model(p, s, locale)));
        let columns = model
            .header
            .iter()
            .map(|h| {
                let c = if h.numeric {
                    Column::figure(h.text.clone())
                } else {
                    Column::text(h.text.clone())
                };
                if h.wide { c.grow(2.0) } else { c }
            })
            .collect::<Vec<_>>();
        let rows = model
            .rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|cell| {
                        let mut c = Cell::new(cell.text.clone());
                        if let Some(note) = &cell.note {
                            c = c.note(note.clone());
                        }
                        match locale.spoken(&cell.text) {
                            Some(label) => c.label(label),
                            None => c,
                        }
                    })
                    .collect()
            })
            .collect();
        table(&columns, rows)
    })
}
