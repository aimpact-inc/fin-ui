//! A row of choices where one is on: a period (1M 3M 1Y), a view (Chart / Table).

use nsh_base::{TabsElement, tab, tabs};
use nsh_core::{geometry::Axis, prelude::*};

use super::look;

/// The choices `options`, each with its key; the one whose key is `selected` is on, pressing another selects its
/// key. Keys stay with their choices when the list changes, so a choice survives others coming and going.
pub fn segmented(
    options: impl IntoIterator<Item = (usize, SharedString)>,
    selected: Signal<usize>,
) -> TabsElement {
    tabs()
        .orientation(Some(Axis::Horizontal))
        .indicator_class(|| Some(look::thumb()))
        .app_class(|| Some(look::track()))
        .children(
            options
                .into_iter()
                .map(|(i, option)| {
                    let on = move || selected.get() == i;
                    tab()
                        .selected(on)
                        .accessibility_label(Some(option.clone()))
                        .on_press(move |_: &()| selected.set(i))
                        .app_class(|| Some(look::segment()))
                        .child(text(option).app_class(move || Some(look::segment_text(on()))))
                })
                .collect::<Vec<_>>(),
        )
}
