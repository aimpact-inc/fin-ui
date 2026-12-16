//! `<FigureChip snapshot={…} />`: one verified figure on a single line: what it is of, its value, its move (mark,
//! sign and the reader's price colors) and its time.

use nsh_core::prelude::*;

use super::common::{cls, delta_text};
use super::data::figure_text;
use super::labels::figures;
pub use super::spec::{FigureChange, FigureChipSnapshot};
use crate::base::{Locale, PriceConvention};

const CHIP: &str = "h-9 max-w-full flex-row items-center gap-2 self-start rounded-lg border border-border bg-card px-3";
const PRESSABLE: &str = "h-9 max-w-full flex-row items-center gap-2 self-start rounded-lg border border-border bg-card px-3 hover:bg-accent active:opacity-80";

/// The props of [`FigureChip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FigureChipProps {
    /// The figure, as the data tool returned it.
    pub snapshot: Prop<FigureChipSnapshot>,
    /// The language the figure is written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
    /// Whether the app opens the figure's source when the chip is pressed (it listens to `on_press`). The chip is
    /// then a button whose spoken sentence says so; otherwise it is plain text. What a press opens is the app's.
    #[prop(default)]
    pub pressable: Prop<bool>,
}

/// What the reader asks of a figure chip.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FigureChipEvent {
    /// The chip was pressed: the app opens the figure's source.
    Press,
}

/// The chip of one figure. Its parts are hidden from screen readers, which hear one sentence instead.
#[component]
pub fn FigureChip(props: FigureChipProps, cx: Scope<FigureChipEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let pressable = props.pressable.get();
        props.snapshot.with(|s| {
            let figure = figure_text(s, locale);
            let spoken = if pressable {
                (figures(locale).opens)(&figure.spoken)
            } else {
                figure.spoken.clone()
            };
            let chip = view()
                .test_id("finance-figure")
                .accessible(true)
                .label(spoken)
                .app_class(cls(if pressable { PRESSABLE } else { CHIP }))
                .child(
                    text(s.label.clone())
                        .number_of_lines(1)
                        .app_class(cls("shrink text-sm text-muted-foreground")),
                )
                .child(text(figure.value).app_class(cls(
                    "text-sm font-semibold tabular-nums text-card-foreground",
                )))
                .children(
                    figure
                        .change
                        .map(|c| delta_text(&c, locale, convention, "text-xs font-medium")),
                )
                .child(text(figure.as_of).app_class(cls("text-xs text-muted-foreground")));
            if pressable {
                chip.role(AccessibilityRole::Button)
                    .focusable(true)
                    .on_press(move |_: &PressEvent| cx.emit(FigureChipEvent::Press))
            } else {
                chip
            }
        })
    })
}
