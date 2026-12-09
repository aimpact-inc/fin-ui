//! `<PositionTable>`: open derivatives positions, one row each, scrolling sideways on a narrow screen.

use nsh_core::prelude::*;

use super::common::{caption, cls};
use super::data::position_row;
use super::labels::derivatives;
use super::spec::PositionSnapshot;
use crate::base::{Cell, Column, Locale, PriceConvention, direction_class, table};
use crate::core::format::{Delta, spoken_digits};

/// The props of [`PositionTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PositionTableProps {
    /// The positions, as the data tool returned them.
    pub snapshot: Prop<PositionSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default. A long takes a rise's color, a short a fall's.
    pub convention: Prop<Option<PriceConvention>>,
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

/// A price cell: subscript zero counts are spoken in full.
fn price(content: String, locale: Locale) -> Cell {
    match spoken_digits(&content) {
        Some(spoken) => Cell::new(content).label(spoken),
        None => figure(content, locale),
    }
}

/// A signed change in its direction's color.
fn change(delta: Delta, locale: Locale, convention: PriceConvention) -> Cell {
    figure(delta.text, locale).class(direction_class(delta.direction, convention))
}

/// Positions by market and side, with size, value, entry and mark prices, unrealized PNL and its ROE,
/// liquidation price, margin and accrued funding. Read-only: actions stay in the host app.
#[component]
pub fn PositionTable(props: PositionTableProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let words = derivatives(locale);
        let columns = [
            Column::text(words.market).grow(1.4),
            Column::text(words.side).grow(0.7),
            Column::figure(words.size).grow(1.6),
            Column::figure(words.position_value),
            Column::figure(words.entry_price),
            Column::figure(words.mark_price),
            Column::figure(words.pnl_roe).grow(1.6),
            Column::figure(words.liquidation_price),
            Column::figure(words.margin),
            Column::figure(words.funding).grow(1.1),
        ];
        props.snapshot.with(|s| {
            let rows = s
                .positions
                .iter()
                .map(|p| {
                    let row = position_row(p, s.settle_decimals, locale);
                    let mut pnl = change(row.pnl, locale, convention);
                    if !row.roe.text.is_empty() {
                        pnl = pnl
                            .note(row.roe.text)
                            .note_class(direction_class(row.roe.direction, convention));
                    }
                    vec![
                        Cell::new(row.market).class("font-medium"),
                        Cell::new(row.side)
                            .class(direction_class(Some(row.side_direction), convention)),
                        figure(row.size, locale),
                        figure(row.position_value, locale),
                        price(row.entry_price, locale),
                        price(row.mark_price, locale),
                        pnl,
                        price(row.liquidation_price, locale),
                        figure(row.margin, locale),
                        change(row.funding, locale, convention),
                    ]
                })
                .collect();
            view()
                .app_class(cls("gap-2"))
                .child(caption(s.settle_asset.clone()))
                .child(
                    scroll().horizontal().child(
                        view()
                            .app_class(cls("min-w-232 grow"))
                            .child(table(&columns, rows)),
                    ),
                )
        })
    })
}
