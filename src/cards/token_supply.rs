//! `<TokenSupply>`: a token's supply tiers (circulating, unlocking within a window, locked) as one bar over its
//! diluted supply, with its market cap and fully diluted value.

use nsh_core::prelude::*;

use super::common::{cls, value_text};
use super::data::{SupplyTierKind, supply_model};
use super::labels::{labels, supply};
use super::spec::TokenSupplySnapshot;
use crate::base::{Locale, stacked_bar};

/// Days after the snapshot date the unlocking tier counts by default.
pub const DEFAULT_UNLOCK_WINDOW_DAYS: u16 = 30;

/// The props of [`TokenSupply`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TokenSupplyProps {
    /// The token, as the data tool returned it.
    pub snapshot: Prop<TokenSupplySnapshot>,
    /// Days after the snapshot date whose scheduled unlocks form the unlocking tier; 30 by default.
    pub window_days: Prop<Option<u16>>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// The data color of a tier, the same on its bar segment and its legend swatch.
const fn fill(kind: SupplyTierKind) -> &'static str {
    match kind {
        SupplyTierKind::Circulating => "bg-chart-3",
        SupplyTierKind::Unlocking => "bg-chart-4",
        SupplyTierKind::Locked => "bg-chart-5",
    }
}

/// A figure under its label.
fn tile(label: String, value: String, locale: Locale) -> View {
    view()
        .app_class(cls("min-w-32 flex-1 basis-0 gap-0.5"))
        .child(
            text(label)
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground")),
        )
        .child(value_text(
            value,
            "text-base font-semibold tabular-nums text-foreground",
            locale,
        ))
}

/// The tiers laid end to end over the max supply (the total when uncapped), so the muted rest of the track is supply
/// not yet issued; a legend names each tier with its amount and share. A tier the tool left out draws nothing, and
/// inconsistent tiers draw nothing at all.
#[component]
pub fn TokenSupply(props: TokenSupplyProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let window = props
            .window_days
            .get()
            .unwrap_or(DEFAULT_UNLOCK_WINDOW_DAYS);
        let words = supply(locale);
        props.snapshot.with(|s| {
            let Ok(model) = supply_model(s, window, locale) else {
                return view();
            };
            let segments: Vec<(f64, String)> = model
                .tiers
                .iter()
                .filter_map(|t| t.fill.map(|share| (share, fill(t.kind).to_owned())))
                .collect();
            let legend = model.tiers.into_iter().map(|t| {
                view()
                    .app_class(cls("flex-row items-center gap-1.5"))
                    .child(view().app_class(Some(SharedString::from(format!(
                        "size-2 rounded-sm {}",
                        fill(t.kind)
                    )))))
                    .child(text(t.label).app_class(cls("text-xs text-muted-foreground")))
                    .child(value_text(
                        t.amount,
                        "text-xs font-medium tabular-nums text-foreground",
                        locale,
                    ))
                    .child(value_text(
                        t.percent,
                        "text-xs tabular-nums text-muted-foreground",
                        locale,
                    ))
            });
            let qualified = labels(locale).qualified;
            let tiles = [
                (words.market_cap, &s.quote, model.market_cap),
                (
                    words.fully_diluted_value,
                    &s.quote,
                    model.fully_diluted_value,
                ),
                (words.total_supply, &s.symbol, model.total),
                (words.max_supply, &s.symbol, model.max),
            ]
            .into_iter()
            .filter_map(|(label, unit, value)| {
                value.map(|v| tile(qualified(label, unit), v, locale))
            });
            view()
                .app_class(cls("gap-3"))
                .children((!segments.is_empty()).then(|| stacked_bar(&segments, "w-full")))
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap gap-x-4 gap-y-1"))
                        .children(legend),
                )
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap gap-x-4 gap-y-2"))
                        .children(tiles),
                )
        })
    })
}
