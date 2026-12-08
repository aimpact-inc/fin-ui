//! A small label in a rounded box: a status, a market, a tag.

use nsh_core::prelude::*;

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
    let (frame, ink) = match tone {
        Tone::Neutral => ("bg-secondary border-secondary", "text-secondary-foreground"),
        Tone::Outline => ("border-border", "text-foreground"),
        Tone::Primary => ("bg-primary border-primary", "text-primary-foreground"),
        Tone::Warning => ("border-warning", "text-warning"),
    };
    view()
        .app_class(Some(SharedString::from(format!(
            "flex-row items-center self-start rounded-md border px-1.5 py-0.5 {frame}"
        ))))
        .child(
            text(label.into()).app_class(Some(SharedString::from(format!(
                "text-xs font-medium {ink}"
            )))),
        )
}
