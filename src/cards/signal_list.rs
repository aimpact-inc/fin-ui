//! `<SignalList snapshot={…} />`: fired signals, one row each: side, category, name, timeframe, reading, strength and
//! age.

use nsh_core::prelude::*;

use super::common::{classes, cls, value_text};
use super::data::{signal_age_text, signal_value_text};
use super::labels::signals;
pub use super::spec::{SignalCategory, SignalEntry, SignalSide, SignalSnapshot};
use crate::base::{Locale, PriceConvention, Tone, badge, direction_class};
use crate::core::format::Direction;
use crate::core::signals::STRENGTH_STEPS;

/// The props of [`SignalList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SignalListProps {
    /// The signals, as the app computed them.
    pub snapshot: Prop<SignalSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes, and so a long signal; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// ▲ for long and ▼ for short, in the convention's rise or fall color; screen readers say the side.
fn side_mark(side: SignalSide, locale: Locale, convention: PriceConvention) -> Text {
    let (mark, direction) = match side {
        SignalSide::Long => ("▲", Direction::Up),
        SignalSide::Short => ("▼", Direction::Down),
    };
    text(mark)
        .label(signals(locale).side(side))
        .app_class(classes(format!(
            "w-4 shrink-0 text-sm {}",
            direction_class(Some(direction), convention)
        )))
}

/// Five bars, the first `step` filled.
fn strength_bars(step: u32, locale: Locale) -> View {
    view()
        .app_class(cls("h-3 shrink-0 flex-row items-end gap-0.5"))
        .accessible(true)
        .label((signals(locale).strength)(step, STRENGTH_STEPS))
        .children(
            (1..=STRENGTH_STEPS)
                .map(|i| {
                    view().app_class(if i <= step {
                        cls("h-3 w-1 rounded-sm bg-chart-3")
                    } else {
                        cls("h-3 w-1 rounded-sm bg-muted")
                    })
                })
                .collect::<Vec<_>>(),
        )
}

fn row(entry: &SignalEntry, as_of: &str, locale: Locale, convention: PriceConvention) -> View {
    view()
        .app_class(cls(
            "flex-row items-center gap-3 border-b border-border pb-2",
        ))
        .child(side_mark(entry.direction, locale, convention))
        .child(
            view()
                .app_class(cls("min-w-0 flex-1 gap-1"))
                .child(
                    text(entry.name.clone())
                        .number_of_lines(1)
                        .app_class(cls("text-sm font-medium text-foreground")),
                )
                .child(
                    view()
                        .app_class(cls("flex-row items-center gap-2"))
                        .child(badge(
                            signals(locale).category(entry.category),
                            Tone::Outline,
                        ))
                        .child(
                            text(entry.timeframe.clone())
                                .app_class(cls("text-xs text-muted-foreground")),
                        ),
                ),
        )
        .child(value_text(
            signal_value_text(entry, locale),
            "w-20 shrink-0 text-right text-sm text-foreground tabular-nums",
            locale,
        ))
        .child(strength_bars(entry.strength, locale))
        .child(value_text(
            signal_age_text(entry, as_of, locale),
            "w-20 shrink-0 text-right text-xs text-muted-foreground tabular-nums",
            locale,
        ))
}

/// Fired signals, in the app's order.
#[component]
pub fn SignalList(props: SignalListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        props.snapshot.with(|s| {
            view().app_class(cls("gap-2")).children(
                s.signals
                    .iter()
                    .map(|entry| row(entry, &s.as_of, locale, convention))
                    .collect::<Vec<_>>(),
            )
        })
    })
}
