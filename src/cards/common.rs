//! What the card bodies share.

use nsh_core::prelude::*;

use crate::base::{Cell, Locale, PriceConvention, direction_class, missing_value};
use crate::core::format::{Delta, NO_VALUE};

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
    let blank = content == NO_VALUE;
    let mut t = text(content).app_class(cls(class));
    if blank {
        t = missing_value(t, locale.no_value());
    }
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
    let mut t = text(change.text.clone()).app_class(classes(format!(
        "tabular-nums {} {class}",
        direction_class(change.direction, convention)
    )));
    if change.text == NO_VALUE {
        t = missing_value(t, locale.no_value());
    }
    match spoken {
        Some(label) => t.label(label),
        None => t,
    }
}

/// A table cell of a figure, its blank value spoken as one.
pub(crate) fn figure_cell(content: String, locale: Locale) -> Cell {
    let spoken = locale.spoken(&content);
    let cell = Cell::new(content);
    match spoken {
        Some(label) => cell.label(label),
        None => cell,
    }
}

/// A figure under its label, one of a wrapping row of tiles.
pub(crate) fn tile(label: impl Into<SharedString>, value: impl IntoElement) -> View {
    view()
        .app_class(cls("min-w-32 flex-1 basis-0 gap-0.5"))
        .child(
            text(label.into())
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground")),
        )
        .child(value)
}

/// A small muted caption line.
pub(crate) fn caption(content: impl Into<SharedString>) -> Text {
    text(content.into()).app_class(cls("text-xs text-muted-foreground tabular-nums"))
}
