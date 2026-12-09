//! One warrant or CBBC: its price and today's change, what kind it is and who issued it, the four figures a buyer
//! weighs, and where the underlying sits against the break-even (a warrant) or the call level (a CBBC).

use nsh_core::prelude::*;

use super::labels::warrant_labels;
use super::spec::WarrantQuoteSnapshot;
use super::{bet_token, kind_chip};
use crate::base::{Locale, PriceConvention};
use crate::cards::common::{classes, cls};
use crate::cards::data::price_text;
use crate::cards::options::{decimals, fixed_percent};
use crate::cards::portfolio::{signed_percent, tone};
use crate::core::format::{NO_VALUE, format_fixed};
use crate::core::warrants::{PayoffTerms, warrant_break_even};

#[derive(Debug, Clone, PartialEq, Props)]
pub struct WarrantQuoteProps {
    /// The product, as the data tool returned it.
    pub snapshot: Prop<WarrantQuoteSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

fn tile(label: &'static str, figure: String, under: String) -> View {
    view()
        .app_class(cls(
            "min-w-36 flex-1 basis-0 gap-0.5 rounded-lg bg-muted px-3 py-2",
        ))
        .child(text(label).app_class(cls("text-xs text-muted-foreground")))
        .child(
            text(figure)
                .number_of_lines(1)
                .app_class(cls("text-base font-semibold tabular-nums text-foreground")),
        )
        .child(
            text(under)
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground")),
        )
}

/// A mark on the track.
fn mark(class: &'static str) -> View {
    view().app_class(cls(class))
}

/// The underlying's price against `target` on one track: the stretch between them filled in `fill`.
fn track(spot: f64, target: f64, fill: String) -> View {
    let lo = spot.min(target);
    let hi = spot.max(target);
    let pad = (hi - lo).max(hi * 0.01) * 0.6;
    let (from, to) = (lo - pad, hi + pad);
    let share = |a: f64, b: f64| ((b - a) / (to - from)) as f32;
    let spot_mark = mark("h-4 w-0.5 rounded-full bg-foreground");
    let target_mark = mark("h-4 w-0.5 rounded-full bg-muted-foreground");
    let (first, second) = if spot <= target {
        (spot_mark, target_mark)
    } else {
        (target_mark, spot_mark)
    };
    view()
        .app_class(cls("h-4 flex-row items-center"))
        .child(
            view()
                .flex_grow(share(from, lo))
                .app_class(cls("h-1.5 rounded-l-full bg-muted")),
        )
        .child(first)
        .child(
            view()
                .flex_grow(share(lo, hi))
                .app_class(classes(format!("h-1.5 {fill}"))),
        )
        .child(second)
        .child(
            view()
                .flex_grow(share(hi, to))
                .app_class(cls("h-1.5 rounded-r-full bg-muted")),
        )
}

/// The price large with today's change, the kind and issuer, effective gearing, premium, moneyness (or the distance
/// to the call level), days left, and a track from the underlying's price to the break-even or call level.
#[component]
pub fn WarrantQuote(props: WarrantQuoteProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = warrant_labels(locale);
        props.snapshot.with(|s| {
            let pct = |v: f64| fixed_percent(Some(v), 1, locale);
            let spot = s.underlying_price;
            let head = view()
                .app_class(cls("flex-row flex-wrap items-end gap-4"))
                .child(
                    text(price_text(Some(s.price), locale))
                        .number_of_lines(1)
                        .app_class(classes(format!(
                            "text-4xl font-semibold tabular-nums {}",
                            tone(s.change, convention)
                        ))),
                )
                .child(
                    view()
                        .app_class(cls("gap-0.5 pb-1"))
                        .child(
                            text(format!(
                                "{}  {}",
                                format_fixed(s.change, 3, true, locale.format()),
                                signed_percent(s.change_percent, locale)
                            ))
                            .number_of_lines(1)
                            .app_class(classes(format!(
                                "text-sm tabular-nums {}",
                                tone(s.change, convention)
                            ))),
                        )
                        .child(
                            text(s.currency.clone())
                                .app_class(cls("text-xs text-muted-foreground")),
                        ),
                )
                .child(view().flex_grow(1.0))
                .child(
                    view()
                        .app_class(cls("items-end gap-1 pb-1"))
                        .child(kind_chip(s.kind, w, convention))
                        .child(
                            text((w.issuer)(&s.issuer))
                                .number_of_lines(1)
                                .app_class(cls("text-xs text-muted-foreground")),
                        ),
                );
            let gearing = s.effective_gearing.map(|g| decimals(Some(g), 1, locale));
            let place = if s.kind.cbbc() {
                let level = s.call_level.unwrap_or(s.strike);
                tile(
                    w.to_call,
                    pct(((spot - level) / spot * 100.0).abs()),
                    (w.call_level_is)(&price_text(Some(level), locale)),
                )
            } else {
                let call = s.kind.bullish();
                let gap = (spot / s.strike - 1.0) * 100.0;
                let into = if call { gap } else { -gap };
                let figure = if into.abs() < 0.005 {
                    w.at_the_money.to_owned()
                } else if into > 0.0 {
                    (w.in_the_money)(&pct(into))
                } else {
                    (w.out_of_the_money)(&pct(-into))
                };
                tile(
                    w.moneyness,
                    figure,
                    (w.strike_is)(&price_text(Some(s.strike), locale)),
                )
            };
            let tiles = view()
                .app_class(cls("flex-row flex-wrap gap-2"))
                .child(tile(
                    w.gearing,
                    gearing
                        .as_deref()
                        .map_or_else(|| NO_VALUE.to_owned(), w.times),
                    gearing.as_deref().map(w.gearing_says).unwrap_or_default(),
                ))
                .child(tile(
                    w.premium,
                    s.premium_percent.map_or_else(|| NO_VALUE.to_owned(), pct),
                    if s.kind.bullish() {
                        w.premium_up
                    } else {
                        w.premium_down
                    }
                    .to_owned(),
                ))
                .child(place)
                .child(tile(w.left, (w.days)(s.days), (w.expires)(&s.expiry)));
            let terms = PayoffTerms {
                kind: s.kind.core(),
                price: s.price,
                strike: s.strike,
                call_level: s.call_level,
                entitlement: s.entitlement,
                underlying_price: spot,
            };
            let (target, target_text, target_class) = if s.kind.cbbc() {
                let level = s.call_level.unwrap_or(s.strike);
                (
                    Some(level),
                    (w.call_level_is)(&price_text(Some(level), locale)),
                    "text-warning".to_owned(),
                )
            } else {
                let b = warrant_break_even(&terms);
                (
                    b,
                    b.map(|b| (w.break_even)(&decimals(Some(b), 2, locale)))
                        .unwrap_or_default(),
                    format!("text-{}", bet_token(s.kind, convention)),
                )
            };
            let fill = if s.kind.cbbc() {
                "bg-warning/30".to_owned()
            } else {
                format!("bg-{}/30", bet_token(s.kind, convention))
            };
            let spot_text = (w.underlying)(&s.underlying_name, &price_text(Some(spot), locale));
            let figures = view()
                .app_class(cls("flex-row flex-wrap justify-between gap-2"))
                .child(
                    view()
                        .app_class(cls("flex-row items-baseline gap-1.5"))
                        .child(text(spot_text).app_class(cls("text-xs text-muted-foreground")))
                        .child(
                            text(signed_percent(s.underlying_change_percent, locale)).app_class(
                                classes(format!(
                                    "text-xs tabular-nums {}",
                                    tone(s.underlying_change_percent, convention)
                                )),
                            ),
                        ),
                )
                .child(
                    text((w.outstanding_iv)(
                        &s.outstanding_percent
                            .map_or_else(|| NO_VALUE.to_owned(), pct),
                        &s.iv_percent.map_or_else(|| NO_VALUE.to_owned(), pct),
                    ))
                    .app_class(cls("text-xs text-muted-foreground")),
                );
            let under = target.map(|t| {
                let below = t < spot;
                let spot_word = text(w.spot_now).app_class(cls("text-xs text-muted-foreground"));
                let target_word = text(target_text.clone())
                    .app_class(classes(format!("text-xs font-medium {target_class}")));
                let (left, right) = if below {
                    (target_word, spot_word)
                } else {
                    (spot_word, target_word)
                };
                view()
                    .app_class(cls("gap-1"))
                    .child(track(spot, t, fill.clone()))
                    .child(
                        view()
                            .app_class(cls("flex-row justify-between"))
                            .child(left)
                            .child(right),
                    )
            });
            view()
                .app_class(cls("gap-4"))
                .child(head)
                .child(tiles)
                .child(
                    view()
                        .app_class(cls("gap-1.5"))
                        .child(figures)
                        .children(under),
                )
                .into_element()
        })
    })
}
