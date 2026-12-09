//! `<MetricTableCard>`: metrics down, companies across; a row's date shows once under the metric, an odd cell's under its figure.

use nsh_core::prelude::*;

use super::data::metric_table_model;
use super::labels::disclosures;
use super::spec::{MetricTableProps, MetricTableSnapshot, MissingReason, missing_reason};
use crate::base::{Cell, Column, Locale, table};
use crate::core::format::NO_VALUE;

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
        let (model, reasons) = props.snapshot.with(|s| {
            // The reason for each blank cell the tool explained, row by row, after the metric's own column.
            let reasons: Vec<Vec<Option<MissingReason>>> = s
                .metrics
                .iter()
                .map(|m| {
                    s.companies
                        .iter()
                        .map(|c| {
                            missing_reason(s.missing_reasons.as_ref(), &["cells", &m.id, &c.code])
                        })
                        .collect()
                })
                .collect();
            (
                props.props.with(|p| metric_table_model(p, s, locale)),
                reasons,
            )
        });
        let words = disclosures(locale);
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
            .zip(&reasons)
            .map(|(row, reasons)| {
                row.iter()
                    .enumerate()
                    .map(|(column, cell)| {
                        let mut c = Cell::new(cell.text.clone());
                        if let Some(note) = &cell.note {
                            c = c.note(note.clone());
                        }
                        let reason = column
                            .checked_sub(1)
                            .and_then(|i| reasons.get(i).copied().flatten());
                        if let Some(reason) = reason.filter(|_| cell.text == NO_VALUE) {
                            c = c.cue(words.missing(reason));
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
