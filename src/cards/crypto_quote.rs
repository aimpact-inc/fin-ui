//! `<CryptoQuote snapshot={…} />`: a trading pair's header, its last price, the rolling 24h change, range and volume,
//! and a perpetual's mark, index, funding and open interest when the snapshot has them.
//!
//! A body without a card frame, like [`super::kpi_strip::KpiStrip`]: an app stacks it above a `KLine` or puts it in
//! its own frame.

use nsh_core::prelude::*;

use super::common::{caption, cls, delta_text, value_text};
use super::data::{QuoteModel, quote_model};
use super::labels::{QuoteLabels, quote_labels};
pub use super::spec::{ContractKind, CryptoQuoteSnapshot, Pair};
use crate::base::{Locale, PriceConvention, Tone, badge};

/// The props of [`CryptoQuote`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CryptoQuoteProps {
    /// The quote, as the data tool returned it.
    pub snapshot: Prop<CryptoQuoteSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
    /// The time now as a UTC timestamp (`YYYY-MM-DDTHH:MM:SSZ`), which the next-funding countdown counts from. The
    /// component reads no clock: an app ticks this for a live countdown. Without it the funding time shows instead.
    pub now: Prop<Option<SharedString>>,
}

const LABEL: &str = "text-xs text-muted-foreground";
const VALUE: &str = "text-sm text-foreground tabular-nums";

/// A small figure under its label.
fn stat(label: Text, value: String, locale: Locale) -> View {
    view()
        .app_class(cls("gap-0.5"))
        .child(label)
        .child(value_text(value, VALUE, locale))
}

/// A plain label.
fn plain(label: &'static str) -> Text {
    text(label).app_class(cls(LABEL))
}

/// A label for a term that needs a definition: dotted underline, the definition in the pointer's tooltip and read to
/// screen readers after the term.
fn term(label: &'static str, definition: &'static str) -> Text {
    text(label)
        .accessibility_description(definition)
        .tooltip(
            text(definition)
                .app_class(cls(
                    "rounded-md border border-border bg-popover px-2 py-1 text-xs text-popover-foreground",
                ))
                .into_element(),
        )
        .app_class(cls(
            "text-xs text-muted-foreground underline decoration-dotted",
        ))
}

fn stats(model: QuoteModel, labels: &QuoteLabels, locale: Locale) -> View {
    let optional = [
        model
            .mark
            .map(|v| stat(term(labels.mark, labels.mark_term), v, locale)),
        model
            .index
            .map(|v| stat(term(labels.index, labels.index_term), v, locale)),
        model
            .funding
            .map(|v| stat(term(labels.funding, labels.funding_term), v, locale)),
        model
            .countdown
            .map(|v| stat(plain(labels.countdown), v, locale)),
        model
            .next_funding
            .map(|v| stat(plain(labels.next_funding), v, locale)),
        model
            .open_interest
            .map(|v| stat(plain(labels.open_interest), v, locale)),
    ];
    view()
        .app_class(cls("flex-row flex-wrap gap-x-4 gap-y-2"))
        .child(stat(plain(labels.high_24h), model.high, locale))
        .child(stat(plain(labels.low_24h), model.low, locale))
        .child(stat(plain(labels.volume_24h), model.base_volume, locale))
        .child(stat(plain(labels.turnover_24h), model.quote_volume, locale))
        .children(optional.into_iter().flatten().collect::<Vec<_>>())
}

/// A trading pair's quote header: the body of a crypto quote widget.
#[component]
pub fn CryptoQuote(props: CryptoQuoteProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let now = props.now.get();
        let labels = quote_labels(locale);
        let model = props
            .snapshot
            .with(|s| quote_model(s, now.as_deref(), locale));
        let identity = view()
            .app_class(cls("flex-row flex-wrap items-center gap-2"))
            .child(
                text(model.pair.clone())
                    .role(AccessibilityRole::Header)
                    .app_class(cls("text-base font-semibold text-foreground")),
            )
            .child(badge(model.contract.clone(), Tone::Outline))
            .child(text(model.venue.clone()).app_class(cls(LABEL)));
        let price = view()
            .app_class(cls("flex-row flex-wrap items-baseline gap-2"))
            .child(value_text(
                model.last.clone(),
                "text-2xl font-semibold text-foreground tabular-nums",
                locale,
            ))
            .child(delta_text(
                &model.change,
                locale,
                convention,
                "text-sm font-medium",
            ))
            .child(delta_text(
                &model.change_percent,
                locale,
                convention,
                "text-sm font-medium",
            ))
            .child(caption(labels.change_24h));
        view()
            .app_class(cls("gap-3"))
            .child(identity)
            .child(price)
            .child(stats(model, labels, locale))
    })
}
