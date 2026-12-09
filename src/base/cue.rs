//! A small info mark beside a blank figure that says why it is blank. The figure itself stays blank.

use nsh_core::prelude::*;

use super::card::cls;

/// A muted ⓘ: screen readers say `reason`, and the pointer's tooltip shows it (touch screens show no tooltip).
pub fn info_cue(reason: impl Into<SharedString>) -> Text {
    let reason = reason.into();
    text("ⓘ")
        .label(reason.clone())
        .tooltip(
            text(reason)
                .app_class(cls(
                    "rounded-md border border-border bg-popover px-2 py-1 text-xs text-popover-foreground",
                ))
                .into_element(),
        )
        .app_class(cls("text-xs text-muted-foreground"))
}
