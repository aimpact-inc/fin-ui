//! `<DealerQuoteCard>`: multi-source bond dealer and valuation quotes with Bid, highlighted Mid,
//! and Ask columns showing price, yield, and basis-point change.

use nsh_core::prelude::*;

use super::labels::bond_labels;
use super::spec::{DealerQuoteLevel, DealerQuoteSnapshot, DealerQuoteSource};
use super::{bond_price_text, bond_yield_text, bps_delta};
use crate::base::{Locale, PriceConvention};
use crate::cards::common::{caption, cls, delta_text, value_text};
use crate::core::format::Delta;

/// The props of [`DealerQuoteCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DealerQuoteCardProps {
    /// Multi-source dealer and valuation quote levels, as the data tool returned them.
    pub snapshot: Prop<DealerQuoteSnapshot>,
    /// The language the figures and labels are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// Pre-formatted strings and delta for one Bid, Mid, or Ask column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FormattedDealerLevel {
    pub price: String,
    pub yield_text: String,
    pub change: Delta,
}

/// Formats one dealer quote side into price (3 decimals), yield (2 decimals + `%`), and signed
/// basis-point change delta.
#[must_use]
pub(crate) fn format_dealer_level(
    level: &DealerQuoteLevel,
    locale: Locale,
) -> FormattedDealerLevel {
    FormattedDealerLevel {
        price: bond_price_text(level.price, locale),
        yield_text: bond_yield_text(level.yield_percent, locale),
        change: bps_delta(level.change_bps, locale),
    }
}

/// Renders one Bid, Mid (highlighted when `featured`), or Ask quote column.
fn level_column(
    label: &'static str,
    level: &DealerQuoteLevel,
    featured: bool,
    locale: Locale,
    convention: PriceConvention,
) -> View {
    let formatted = format_dealer_level(level, locale);
    let box_class = if featured {
        "flex-1 basis-0 gap-1 rounded-lg bg-muted px-2.5 py-2"
    } else {
        "flex-1 basis-0 gap-1 rounded-lg px-2.5 py-2"
    };
    let label_class = if featured {
        "text-xs font-semibold text-foreground"
    } else {
        "text-xs font-medium text-muted-foreground"
    };
    view()
        .app_class(cls(box_class))
        .child(text(label).number_of_lines(1).app_class(cls(label_class)))
        .child(
            value_text(
                formatted.price,
                "text-base font-semibold tabular-nums text-foreground",
                locale,
            )
            .number_of_lines(1),
        )
        .child(
            value_text(
                formatted.yield_text,
                "text-xs font-medium tabular-nums text-foreground",
                locale,
            )
            .number_of_lines(1),
        )
        .child(
            delta_text(&formatted.change, locale, convention, "text-xs font-medium")
                .number_of_lines(1),
        )
}

/// Renders one pricing source header over its 3-column Bid | Mid | Ask grid.
fn source_block(
    source: &DealerQuoteSource,
    is_last: bool,
    locale: Locale,
    convention: PriceConvention,
) -> View {
    let w = bond_labels(locale);
    let frame = if is_last {
        "gap-2"
    } else {
        "gap-2 border-b border-border pb-3"
    };
    view()
        .app_class(cls(frame))
        .child(
            text(source.source.clone())
                .number_of_lines(1)
                .app_class(cls("text-xs font-semibold text-foreground")),
        )
        .child(
            view()
                .app_class(cls("flex-row gap-2"))
                .child(level_column(w.bid, &source.bid, false, locale, convention))
                .child(level_column(w.mid, &source.mid, true, locale, convention))
                .child(level_column(w.ask, &source.ask, false, locale, convention)),
        )
}

/// One block per dealer or valuation source, each showing a 3-column Bid, highlighted Mid, and Ask
/// grid with price, yield %, and convention-colored basis-point change.
#[component]
pub fn DealerQuoteCard(props: DealerQuoteCardProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = bond_labels(locale);
        props.snapshot.with(|s| {
            let isin = s
                .isin
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(|code| caption(format!("{} {code}", w.isin)));
            if s.sources.is_empty() {
                return view().app_class(cls("gap-2")).children(isin).child(
                    text(w.no_quotes)
                        .app_class(cls("py-4 text-center text-sm text-muted-foreground")),
                );
            }
            let total = s.sources.len();
            let blocks = s
                .sources
                .iter()
                .enumerate()
                .map(|(i, source)| source_block(source, i + 1 == total, locale, convention))
                .collect::<Vec<_>>();
            view()
                .app_class(cls("gap-3"))
                .children(isin)
                .children(blocks)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::format::{Direction, NO_VALUE};

    #[test]
    fn format_dealer_level_formats_complete_and_partial_quotes() {
        let full = DealerQuoteLevel {
            price: Some(98.45),
            yield_percent: Some(5.42),
            change_bps: Some(-4.5),
        };
        let out = format_dealer_level(&full, Locale::En);
        assert_eq!(out.price, "98.450");
        assert_eq!(out.yield_text, "5.42%");
        assert_eq!(out.change.text, "−4.5 bp");
        assert_eq!(out.change.direction, Some(Direction::Down));

        let positive = DealerQuoteLevel {
            price: Some(100.125),
            yield_percent: Some(3.8),
            change_bps: Some(6.25),
        };
        let out_pos = format_dealer_level(&positive, Locale::ZhHans);
        assert_eq!(out_pos.price, "100.125");
        assert_eq!(out_pos.yield_text, "3.80%");
        assert_eq!(out_pos.change.text, "+6.3 bp");
        assert_eq!(out_pos.change.direction, Some(Direction::Up));
    }

    #[test]
    fn format_dealer_level_renders_missing_and_non_finite_as_no_value() {
        let missing = DealerQuoteLevel {
            price: None,
            yield_percent: Some(f64::NAN),
            change_bps: Some(f64::INFINITY),
        };
        let out = format_dealer_level(&missing, Locale::ZhHk);
        assert_eq!(out.price, NO_VALUE);
        assert_eq!(out.yield_text, NO_VALUE);
        assert_eq!(out.change.text, NO_VALUE);
        assert_eq!(out.change.direction, None);
    }
}
