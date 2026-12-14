//! A small label in a rounded box: a status, a market, a tag.

use nsh_core::prelude::*;

use super::look;

/// A badge's look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    /// Filled with the secondary surface.
    #[default]
    Neutral,
    /// Only a border.
    Outline,
    /// The app's accent.
    Primary,
    /// A caution, such as stale data.
    Warning,
}

/// A badge reading `label`.
pub fn badge(label: impl Into<SharedString>, tone: Tone) -> View {
    view()
        .app_class(move || Some(look::badge(tone)))
        .child(text(label.into()).app_class(move || Some(look::badge_text(tone))))
}
