//! A change, written with its mark and sign (`▲ +1.2%`) and colored by the price convention.

use nsh_core::prelude::*;

use super::PriceConvention;
use crate::core::format::{Delta, Direction};

/// The text color of a move: a rise and a fall by the convention, no move in the plain foreground, and a missing
/// value muted.
#[must_use]
pub const fn direction_class(
    direction: Option<Direction>,
    convention: PriceConvention,
) -> &'static str {
    match (direction, convention) {
        (Some(Direction::Up), PriceConvention::GreenUp)
        | (Some(Direction::Down), PriceConvention::RedUp) => "text-price-up",
        (Some(Direction::Down), PriceConvention::GreenUp)
        | (Some(Direction::Up), PriceConvention::RedUp) => "text-price-down",
        (Some(Direction::Flat), _) => "text-foreground",
        (None, _) => "text-muted-foreground",
    }
}

/// A change in tabular figures, in its direction's color, with `class` for its size and weight.
pub fn delta(change: &Delta, convention: PriceConvention, class: &'static str) -> Text {
    let classes = format!(
        "tabular-nums {} {class}",
        direction_class(change.direction, convention)
    );
    text(change.text.clone()).app_class(Some(SharedString::from(classes)))
}
