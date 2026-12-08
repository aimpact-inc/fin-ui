//! What the card bodies share.

use nsh_core::prelude::*;

use crate::base::{Locale, PriceConvention, direction_class};
use crate::core::format::Delta;

/// Static classes, as the `Option` that `app_class` takes.
pub(crate) fn cls(classes: &'static str) -> Option<SharedString> {
    Some(SharedString::from(classes))
}

/// Built classes.
pub(crate) fn classes(classes: String) -> Option<SharedString> {
    Some(SharedString::from(classes))
}

/// A text of `class`, its blank value spoken as one.
pub(crate) fn value_text(content: String, class: &'static str, locale: Locale) -> Text {
    let spoken = locale.spoken(&content);
    let t = text(content).app_class(cls(class));
    match spoken {
        Some(label) => t.label(label),
        None => t,
    }
}

/// A change in tabular figures, colored by the convention; `class` for size and alignment.
pub(crate) fn delta_text(
    change: &Delta,
    locale: Locale,
    convention: PriceConvention,
    class: &str,
) -> Text {
    let spoken = locale.spoken(&change.text);
    let t = text(change.text.clone()).app_class(classes(format!(
        "tabular-nums {} {class}",
        direction_class(change.direction, convention)
    )));
    match spoken {
        Some(label) => t.label(label),
        None => t,
    }
}

/// A small muted caption line.
pub(crate) fn caption(content: impl Into<SharedString>) -> Text {
    text(content.into()).app_class(cls("text-xs text-muted-foreground tabular-nums"))
}
