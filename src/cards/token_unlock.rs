//! `<TokenUnlock>`: a token's unlock schedule, one dated row per release to a recipient group, scrolling sideways on
//! a narrow screen.

use nsh_core::prelude::*;

use super::common::cls;
use super::data::unlock_rows;
use super::labels::{labels, supply};
use super::spec::{EventType, TokenSupplySnapshot};
use crate::base::{Cell, Column, Locale, table};

/// The props of [`TokenUnlock`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TokenUnlockProps {
    /// The token, as the data tool returned it.
    pub snapshot: Prop<TokenSupplySnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// A figure cell, its blank value spoken as one.
fn figure(content: String, locale: Locale) -> Cell {
    let spoken = locale.spoken(&content);
    let cell = Cell::new(content);
    match spoken {
        Some(label) => cell.label(label),
        None => cell,
    }
}

/// Unlocks by date, as lock-up expiries, with the recipient group, the tokens released and their share of the
/// circulating supply. A schedule with a negative amount draws nothing.
#[component]
pub fn TokenUnlock(props: TokenUnlockProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let words = supply(locale);
        props.snapshot.with(|s| {
            let Ok(rows) = unlock_rows(s, locale) else {
                return view();
            };
            let columns = [
                Column::text(labels(locale).events.get(EventType::Lockup)),
                Column::text(words.recipient).grow(1.2),
                Column::figure((labels(locale).qualified)(words.amount, &s.symbol)),
                Column::figure(words.share_of_circulating),
            ];
            let cells = rows
                .into_iter()
                .map(|row| {
                    vec![
                        Cell::new(row.date).class("tabular-nums"),
                        Cell::new(row.recipient).class("font-medium"),
                        figure(row.amount, locale),
                        figure(row.share, locale),
                    ]
                })
                .collect();
            view().child(
                scroll().horizontal().child(
                    view()
                        .app_class(cls("min-w-108 grow"))
                        .child(table(&columns, cells)),
                ),
            )
        })
    })
}
