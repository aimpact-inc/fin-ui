//! `<AnalystRange>`: analysts' price targets against the price, their ratings, and their recent changes.

use nsh_core::prelude::*;

use super::labels::{ResearchLabels, research_labels};
use super::spec::{AnalystSnapshot, Rating};
use crate::base::{Locale, PriceConvention, range_position};
use crate::cards::common::{caption, classes, cls, delta_text};
use crate::cards::data::price_text;
use crate::cards::portfolio::{part, signed_percent, tone};
use crate::core::format::format_percent_change_in;

/// The props of [`AnalystRange`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AnalystRangeProps {
    /// The consensus, as the tool returned it.
    pub snapshot: Prop<AnalystSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

const fn rating(w: &ResearchLabels, r: Rating) -> &'static str {
    match r {
        Rating::Buy => w.buy,
        Rating::Hold => w.hold,
        Rating::Sell => w.sell,
    }
}

/// The room from the price to the mean target, in percent.
#[must_use]
pub fn room(price: f64, mean: f64) -> Option<f64> {
    (price > 0.0).then(|| ((mean / price - 1.0) * 1000.0).round() / 10.0)
}

/// A marker at `at` (0–1) along a track, with its words above or below.
fn marker(at: f32, mark: impl IntoElement) -> View {
    view()
        .app_class(cls("flex-row"))
        .child(view().flex_grow(at))
        .child(mark)
        .child(view().flex_grow(1.0 - at))
}

/// The room to the mean target large, the low–high target track with the mean and the price on it, a bar of buy,
/// hold and sell ratings, and the recent target changes.
#[component]
pub fn AnalystRange(props: AnalystRangeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = research_labels(locale);
        let l = locale.format();
        props.snapshot.with(|s| {
            let upside = room(s.price, s.target_mean);
            let (low, high) = (s.target_low.min(s.price), s.target_high.max(s.price));
            let mean_at = range_position(low, high, s.target_mean);
            let price_at = range_position(low, high, s.price);
            let track = view()
                .app_class(cls("gap-1"))
                .child(marker(
                    mean_at,
                    text((w.mean)(&price_text(Some(s.target_mean), locale)))
                        .app_class(cls("text-xs font-semibold text-primary")),
                ))
                .child(
                    view()
                        .app_class(cls("relative h-3 justify-center"))
                        .child(view().app_class(cls("h-1.5 rounded-full bg-chart-1/25")))
                        .child(view().app_class(cls("absolute inset-0")).child(marker(
                            mean_at,
                            view().app_class(cls("h-3 w-1 rounded-full bg-primary")),
                        )))
                        .child(view().app_class(cls("absolute inset-0")).child(marker(
                            price_at,
                            view().app_class(cls(
                                "size-3 rounded-full border-2 border-foreground bg-card",
                            )),
                        ))),
                )
                .child(
                    view()
                        .app_class(cls("flex-row items-baseline"))
                        .child(
                            text(price_text(Some(low), locale))
                                .app_class(cls("text-xs tabular-nums text-muted-foreground")),
                        )
                        .child(view().app_class(cls("flex-1")))
                        .child(
                            text((w.now)(&price_text(Some(s.price), locale)))
                                .app_class(cls("text-xs tabular-nums text-foreground")),
                        )
                        .child(view().app_class(cls("flex-1")))
                        .child(
                            text(price_text(Some(high), locale))
                                .app_class(cls("text-xs tabular-nums text-muted-foreground")),
                        ),
                );
            let total = s.buy + s.hold + s.sell;
            let ratings = [
                (w.buy, s.buy, 0usize),
                (w.hold, s.hold, 4),
                (w.sell, s.sell, 5),
            ];
            let bar = view()
                .app_class(cls("h-2 flex-row gap-0.5 overflow-hidden rounded-full"))
                .children(
                    ratings
                        .iter()
                        .filter(|(_, n, _)| *n > 0)
                        .map(|(_, n, c)| {
                            view()
                                .flex_grow(*n as f32)
                                .app_class(classes(format!("bg-{}", part(*c))))
                        })
                        .collect::<Vec<_>>(),
                );
            let legend =
                view().app_class(cls("flex-row flex-wrap gap-3")).children(
                    ratings
                        .iter()
                        .map(|(word, n, c)| {
                            view()
                                .app_class(cls("flex-row items-center gap-1"))
                                .child(view().app_class(classes(format!(
                                    "size-2.5 rounded-sm bg-{}",
                                    part(*c)
                                ))))
                                .child(
                                    text(format!("{word} {n}"))
                                        .app_class(cls("text-xs text-foreground")),
                                )
                        })
                        .collect::<Vec<_>>(),
                );
            let changes = s.changes.iter().map(|c| {
                let moved = c.from.map(|f| {
                    (
                        f,
                        if f > 0.0 {
                            ((c.to / f - 1.0) * 1000.0).round() / 10.0
                        } else {
                            0.0
                        },
                    )
                });
                let target = match c.from {
                    Some(f) => format!(
                        "{} → {}",
                        price_text(Some(f), locale),
                        price_text(Some(c.to), locale)
                    ),
                    None => price_text(Some(c.to), locale),
                };
                let change =
                    match moved {
                        Some((_, m)) if m != 0.0 => text(signed_percent(Some(m), locale))
                            .app_class(classes(format!(
                                "w-16 text-right text-sm tabular-nums {}",
                                tone(Some(m), convention)
                            ))),
                        _ => text(w.kept)
                            .app_class(cls("w-16 text-right text-sm text-muted-foreground")),
                    };
                view()
                    .app_class(cls(
                        "flex-row items-center gap-3 border-b border-border py-2",
                    ))
                    .child(
                        text(c.date.clone())
                            .app_class(cls("w-24 text-xs tabular-nums text-muted-foreground")),
                    )
                    .child(
                        text(format!("{} · {}", c.firm, rating(w, c.rating)))
                            .number_of_lines(1)
                            .app_class(cls("flex-1 text-sm text-foreground")),
                    )
                    .child(text(target).app_class(cls("text-sm tabular-nums text-foreground")))
                    .child(change)
            });
            view()
                .app_class(cls("gap-3"))
                .children(s.window.clone().map(caption))
                .child(
                    view()
                        .app_class(cls("flex-row items-baseline gap-2"))
                        .child(delta_text(
                            &format_percent_change_in(upside, l),
                            locale,
                            convention,
                            "text-2xl font-semibold",
                        ))
                        .child(caption(w.target_room)),
                )
                .child(track)
                .child(caption((w.brokers)(total)))
                .child(bar)
                .child(legend)
                .children((!s.changes.is_empty()).then(|| caption(w.recent)))
                .child(view().children(changes.collect::<Vec<_>>()))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::room;

    #[test]
    fn room_is_the_mean_over_the_price() {
        assert_eq!(room(128.4, 148.5), Some(15.7));
        assert_eq!(room(0.0, 1.0), None);
    }
}
