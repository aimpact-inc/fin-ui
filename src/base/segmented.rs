//! A row of choices where one is on: a period (1M 3M 1Y), a view (Chart / Table).

use nsh_core::prelude::*;

use super::card::cls;

/// The choices `options`, each with its key; the one whose key is `selected` is on, pressing another selects its
/// key. Keys stay with their choices when the list changes, so a choice survives others coming and going.
pub fn segmented(
    options: impl IntoIterator<Item = (usize, SharedString)>,
    selected: Signal<usize>,
) -> View {
    view()
        .role(AccessibilityRole::Tablist)
        .app_class(cls("flex-row self-start gap-0.5 rounded-lg bg-muted p-0.5"))
        .children(
            options
                .into_iter()
                .map(|(i, option)| {
                    let on = move || selected.get() == i;
                    view()
                        .role(AccessibilityRole::Tab)
                        .accessible(true)
                        .label(option.clone())
                        .accessibility_state(move || AccessibilityState {
                            selected: on(),
                            ..Default::default()
                        })
                        .on_press(move |_: &PressEvent| selected.set(i))
                        .app_class(move || {
                            cls(if on() {
                                "rounded-md bg-background px-2.5 py-1 shadow-sm"
                            } else {
                                "rounded-md px-2.5 py-1"
                            })
                        })
                        .child(text(option).app_class(move || {
                            cls(if on() {
                                "text-xs font-medium text-foreground"
                            } else {
                                "text-xs font-medium text-muted-foreground"
                            })
                        }))
                })
                .collect::<Vec<_>>(),
        )
}
