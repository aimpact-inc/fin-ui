//! The frame of every fin-ui card: a title line, the body, and the as-of footnote that every figure needs.

use nsh_core::prelude::*;

/// A card: `title` (and an optional `meta` line beside it, such as the currency), the `body`, and `footnote` (the
/// data's date, from [`super::Locale::as_of`]) at the bottom. The app's `class` on the component's root adds to it.
pub fn card(
    title: Option<SharedString>,
    meta: Option<SharedString>,
    body: impl IntoElement,
    footnote_text: SharedString,
) -> View {
    let head = (title.is_some() || meta.is_some()).then(|| {
        view()
            .app_class(cls("flex-row items-baseline gap-2"))
            .children(title.map(|t| {
                text(t)
                    .role(AccessibilityRole::Header)
                    .app_class(cls("flex-1 text-sm font-semibold text-card-foreground"))
            }))
            .children(meta.map(|m| text(m).app_class(cls("text-xs text-muted-foreground"))))
    });
    view()
        .app_class(cls("gap-3 rounded-xl border border-border bg-card p-4"))
        .children(head)
        .child(body)
        .child(footnote(footnote_text))
}

/// The small muted line under a card's data.
pub fn footnote(content: SharedString) -> Text {
    text(content).app_class(cls("text-xs text-muted-foreground"))
}

/// Static classes, as the `Option` that `app_class` takes.
pub(crate) fn cls(classes: &'static str) -> Option<SharedString> {
    Some(SharedString::from(classes))
}
