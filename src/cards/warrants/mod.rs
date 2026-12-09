//! The warrant and CBBC cards: one product's quote, the list on an underlying, where the call levels sit and which
//! days called the most. Each is the body of its widget: the app's frame holds the title and the date.

pub mod calendar;
pub mod labels;
pub mod levels;
pub mod quote;
pub mod spec;
pub mod table;

use nsh_core::prelude::*;

use self::labels::WarrantLabels;
use self::spec::WarrantKind;
use crate::base::{PriceConvention, direction_class};
use crate::cards::common::classes;
use crate::core::format::Direction;

/// The direction a product bets on, which takes a rise's or a fall's color.
#[must_use]
pub fn bet(kind: WarrantKind) -> Direction {
    if kind.bullish() {
        Direction::Up
    } else {
        Direction::Down
    }
}

/// The color token (no `text-` prefix) of a product's bet.
#[must_use]
pub fn bet_token(kind: WarrantKind, convention: PriceConvention) -> String {
    direction_class(Some(bet(kind)), convention).replace("text-", "")
}

/// A product's kind as its market calls it.
#[must_use]
pub fn kind_name(kind: WarrantKind, w: &WarrantLabels) -> &'static str {
    match kind {
        WarrantKind::CallWarrant => w.call_warrant,
        WarrantKind::PutWarrant => w.put_warrant,
        WarrantKind::BullCbbc => w.bull_cbbc,
        WarrantKind::BearCbbc => w.bear_cbbc,
    }
}

/// A chip naming a product's kind, in its bet's color.
#[must_use]
pub fn kind_chip(kind: WarrantKind, w: &WarrantLabels, convention: PriceConvention) -> View {
    let token = bet_token(kind, convention);
    view()
        .app_class(classes(format!(
            "shrink-0 self-start rounded-md px-1.5 py-0.5 bg-{token}/15"
        )))
        .child(
            text(kind_name(kind, w))
                .number_of_lines(1)
                .app_class(classes(format!("text-xs font-semibold text-{token}"))),
        )
}
