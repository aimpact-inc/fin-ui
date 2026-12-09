//! Where the CBBCs on an underlying would be called: outstanding value by call level, bears above the price and
//! bulls below, with the price drawn between them.

use nsh_core::prelude::*;

use super::bet_token;
use super::labels::warrant_labels;
use super::spec::{CallLevel, CallLevelSnapshot};
use crate::base::{Locale, PriceConvention};
use crate::cards::common::{classes, cls};
use crate::cards::data::{currency_text, price_text};

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CallLevelMapProps {
    /// The levels, as the data tool returned them.
    pub snapshot: Prop<CallLevelSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// The levels from the highest down.
fn descending(levels: &[CallLevel]) -> Vec<&CallLevel> {
    let mut sorted: Vec<&CallLevel> = levels.iter().collect();
    sorted.sort_by(|a, b| b.call_level.total_cmp(&a.call_level));
    sorted
}

fn spot_line(label: String) -> View {
    view()
        .app_class(cls("flex-row items-center gap-2 py-1"))
        .child(view().app_class(cls("h-0.5 flex-1 bg-primary")))
        .child(
            view()
                .app_class(cls("rounded-md bg-primary px-2 py-0.5"))
                .child(text(label).app_class(cls(
                    "text-xs font-semibold tabular-nums text-primary-foreground",
                ))),
        )
}

/// A bar per call level, its length the outstanding value, in a bull's or a bear's color; the underlying's price as a
/// line where it falls.
#[component]
pub fn CallLevelMap(props: CallLevelMapProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = warrant_labels(locale);
        props.snapshot.with(|s| {
            let largest = s.levels.iter().map(|l| l.outstanding).fold(0.0, f64::max);
            let sorted = descending(&s.levels);
            let mut lines: Vec<AnyElement> = Vec::new();
            let mut drawn = false;
            for level in sorted {
                if !drawn && level.call_level < s.spot {
                    lines.push(spot_line((w.spot)(&price_text(Some(s.spot), locale))).into_element());
                    drawn = true;
                }
                let share = if largest > 0.0 {
                    (level.outstanding / largest) as f32
                } else {
                    0.0
                };
                let token = bet_token(level.kind, convention);
                lines.push(
                    view()
                        .app_class(cls("h-6 flex-row items-center gap-2"))
                        .child(
                            text(price_text(Some(level.call_level), locale))
                                .number_of_lines(1)
                                .app_class(cls(
                                    "w-16 shrink-0 text-right text-xs tabular-nums text-muted-foreground",
                                )),
                        )
                        .child(
                            view()
                                .flex_grow(1.0)
                                .app_class(cls("flex-row items-center gap-2"))
                                .child(
                                    view()
                                        .flex_grow(share * 0.82)
                                        .app_class(classes(format!("h-3 rounded-sm bg-{token}/80"))),
                                )
                                .child(
                                    text(currency_text(Some(level.outstanding), locale))
                                        .number_of_lines(1)
                                        .app_class(cls("shrink-0 text-xs tabular-nums text-foreground")),
                                )
                                .child(view().flex_grow(1.0 - share * 0.82)),
                        )
                        .into_element(),
                );
            }
            if !drawn {
                lines.push(spot_line((w.spot)(&price_text(Some(s.spot), locale))).into_element());
            }
            let legend = |kind, label: &'static str| {
                view()
                    .app_class(cls("flex-row items-center gap-1"))
                    .child(view().app_class(classes(format!(
                        "h-2.5 w-2.5 rounded-sm bg-{}/80",
                        bet_token(kind, convention)
                    ))))
                    .child(text(label).app_class(cls("text-xs text-muted-foreground")))
            };
            view()
                .app_class(cls("gap-2"))
                .child(
                    view()
                        .app_class(cls("flex-row gap-3"))
                        .child(legend(super::spec::WarrantKind::BearCbbc, w.bear))
                        .child(legend(super::spec::WarrantKind::BullCbbc, w.bull)),
                )
                .child(view().children(lines))
                .child(text(w.call_map_note).app_class(cls("text-xs text-muted-foreground")))
                .into_element()
        })
    })
}
