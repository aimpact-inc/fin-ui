//! A row of choices where one is on: a period (1M 3M 1Y), a view (Chart / Table).

use nsh_core::prelude::*;

use super::card::cls;

/// The choices `options`, the one at `selected` on; pressing another selects it.
pub fn segmented(options: Vec<SharedString>, selected: Signal<usize>) -> View {
    view()
        .role(AccessibilityRole::Tablist)
        .app_class(cls("flex-row self-start gap-0.5 rounded-lg bg-muted p-0.5"))
        .children(
            options
                .into_iter()
                .enumerate()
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
