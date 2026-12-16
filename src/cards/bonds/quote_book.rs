//! `<BondQuoteBook>`: two-sided OTC multi-dealer quote book for a single bond, with collapsible
//! bid and ask dealer ladders and convention-aware side tinting.

use nsh_core::prelude::*;

use super::labels::bond_labels;
use super::spec::{BondQuoteBookSnapshot, DealerBookEntry, QuoteSide};
use super::{bond_chip, bond_price_text, bond_yield_text, quote_side_class, rating_tone};
use crate::base::{Locale, PriceConvention, Tone, missing_value};
use crate::cards::common::{classes, cls, value_text};
use crate::core::format::{NO_VALUE, format_number};

/// Default number of dealer quotes shown per side before collapsing behind an expand toggle.
pub const DEFAULT_PREVIEW_ROWS: usize = 2;

/// Column width weights for the 4-column dealer table: Offerer, Price, Quantity, Yield.
const GROWS: [f32; 4] = [1.5, 0.95, 1.05, 1.0];

/// The props of [`BondQuoteBook`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BondQuoteBookProps {
    /// The two-sided OTC dealer quote book, as the data tool returned it.
    pub snapshot: Prop<BondQuoteBookSnapshot>,
    /// The language the figures and words are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default. Bids take a rise's color, asks a fall's.
    pub convention: Prop<Option<PriceConvention>>,
}

/// Number of dealer rows visible on one side given `total` entries, `preview` limit, and whether
/// the side is `expanded`.
#[must_use]
pub const fn visible_count(total: usize, preview: usize, expanded: bool) -> usize {
    if expanded || total <= preview {
        total
    } else {
        preview
    }
}

/// Translates a semantic side text class (`text-price-up` / `text-price-down`) into its subtle
/// tinted header surface class (`bg-price-up/10` / `bg-price-down/10`).
fn side_bg_class(color_class: &'static str) -> &'static str {
    match color_class {
        "text-price-up" => "bg-price-up/10",
        "text-price-down" => "bg-price-down/10",
        _ => "bg-muted",
    }
}

/// Best finite dealer price on `side`: highest price for bids, lowest price for asks.
fn best_price(entries: &[DealerBookEntry], side: QuoteSide) -> Option<f64> {
    let prices = entries
        .iter()
        .filter_map(|entry| entry.price.filter(|p| p.is_finite()));
    match side {
        QuoteSide::Bid => prices.max_by(f64::total_cmp),
        QuoteSide::Ask => prices.min_by(f64::total_cmp),
    }
}

/// Formats an optional finite quote size with locale grouping, or [`NO_VALUE`] when missing.
fn quantity_text(value: Option<f64>, locale: Locale) -> String {
    value.filter(|v| v.is_finite()).map_or_else(
        || NO_VALUE.to_owned(),
        |v| format_number(v, locale.format()),
    )
}

/// Returns trimmed non-empty text or [`NO_VALUE`] when absent or blank.
fn optional_text(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or(NO_VALUE)
        .to_owned()
}

/// A single-line figure text styled with dynamic semantic classes, with missing-value speech and
/// test-id markup when blank.
fn figure_text(content: String, class: String, locale: Locale) -> Text {
    let spoken = locale.spoken(&content);
    let blank = content == NO_VALUE;
    let mut t = text(content).number_of_lines(1).app_class(classes(class));
    if blank {
        t = missing_value(t, locale.no_value());
    }
    match spoken {
        Some(label) => t.label(label),
        None => t,
    }
}

/// One cell of the 3-up bond metadata strip (`ISIN`, `remaining_term`, `as_of`).
fn meta_cell(label: &'static str, value: String, locale: Locale) -> View {
    view()
        .app_class(cls("min-w-24 flex-1 basis-0 gap-0.5"))
        .child(
            text(label)
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground")),
        )
        .child(
            value_text(
                value,
                "text-xs font-medium tabular-nums text-foreground",
                locale,
            )
            .number_of_lines(1),
        )
}

/// One 4-column dealer table row with shared column proportions and alignment.
fn dealer_row(cells: [AnyElement; 4], row_class: &'static str) -> View {
    view().app_class(cls(row_class)).children(
        cells
            .into_iter()
            .enumerate()
            .map(|(i, cell)| {
                view()
                    .flex_grow(GROWS[i])
                    .basis(px(0.0))
                    .app_class(cls(if i == 0 { "items-start" } else { "items-end" }))
                    .child(cell)
            })
            .collect::<Vec<_>>(),
    )
}

/// One stacked Bid or Ask section: side-tinted header bar, 4-column dealer table, and optional
/// expand/collapse toggle when entries exceed the preview count.
fn book_side_section(
    s: &BondQuoteBookSnapshot,
    side: QuoteSide,
    expanded: Signal<bool>,
    locale: Locale,
    convention: PriceConvention,
) -> View {
    let w = bond_labels(locale);
    let entries = match side {
        QuoteSide::Bid => &s.bids,
        QuoteSide::Ask => &s.asks,
    };
    let side_ink = quote_side_class(side, convention);
    let side_bg = side_bg_class(side_ink);
    let count_label = match side {
        QuoteSide::Bid => (w.bids_count)(entries.len()),
        QuoteSide::Ask => (w.asks_count)(entries.len()),
    };
    let best_label = match side {
        QuoteSide::Bid => w.best_bid,
        QuoteSide::Ask => w.best_ask,
    };
    let best = best_price(entries, side)
        .map(|price| format!("{best_label} {}", bond_price_text(Some(price), locale)));

    let header_bar = view()
        .app_class(classes(format!(
            "flex-row items-center justify-between gap-2 rounded-md px-2.5 py-1.5 {side_bg}"
        )))
        .child(
            text(count_label)
                .number_of_lines(1)
                .app_class(classes(format!(
                    "text-xs font-semibold tabular-nums {side_ink}"
                ))),
        )
        .children(best.map(|text_value| {
            text(text_value)
                .number_of_lines(1)
                .app_class(classes(format!(
                    "text-xs font-medium tabular-nums {side_ink}"
                )))
        }));

    let qty_header = s
        .quantity_unit
        .as_deref()
        .map(str::trim)
        .filter(|unit| !unit.is_empty())
        .map_or_else(
            || w.quantity.to_owned(),
            |unit| format!("{} ({unit})", w.quantity),
        );

    let col_head = |label: SharedString| {
        text(label)
            .number_of_lines(1)
            .app_class(cls("text-xs font-medium text-muted-foreground"))
            .into_element()
    };

    let column_header = dealer_row(
        [
            col_head(SharedString::from(w.offerer)),
            col_head(SharedString::from(w.price)),
            col_head(SharedString::from(qty_header)),
            col_head(SharedString::from(w.yield_label)),
        ],
        "flex-row items-center gap-2 border-b border-border px-2 py-1.5",
    );

    if entries.is_empty() {
        return view()
            .app_class(cls("gap-1"))
            .child(header_bar)
            .child(column_header)
            .child(text(w.no_quotes).app_class(cls("px-2 py-2 text-xs text-muted-foreground")));
    }

    let preview = s
        .preview_rows
        .map_or(DEFAULT_PREVIEW_ROWS, |count| count as usize);
    let is_expanded = expanded.get();
    let shown = visible_count(entries.len(), preview, is_expanded);

    let rows: Vec<View> = entries
        .iter()
        .take(shown)
        .map(|entry| {
            let offerer = value_text(
                optional_text(Some(entry.offerer.as_str())),
                "text-sm text-foreground",
                locale,
            )
            .number_of_lines(1)
            .into_element();
            let price = figure_text(
                bond_price_text(entry.price, locale),
                format!("text-sm font-semibold tabular-nums {side_ink}"),
                locale,
            )
            .into_element();
            let quantity = figure_text(
                quantity_text(entry.quantity, locale),
                "text-sm tabular-nums text-foreground".to_owned(),
                locale,
            )
            .into_element();
            let yield_cell = figure_text(
                bond_yield_text(entry.yield_percent, locale),
                format!("text-sm tabular-nums {side_ink}"),
                locale,
            )
            .into_element();
            dealer_row(
                [offerer, price, quantity, yield_cell],
                "flex-row items-center gap-2 border-b border-border px-2 py-1.5",
            )
        })
        .collect();

    let toggle = (entries.len() > preview).then(|| {
        let remaining = entries.len().saturating_sub(preview);
        let label = if is_expanded {
            w.show_less.to_owned()
        } else {
            format!("{} · +{remaining}", (w.show_all)(entries.len()))
        };
        view().app_class(cls("items-center pt-1")).child(
            view()
                .role(AccessibilityRole::Button)
                .accessible(true)
                .label(label.clone())
                .on_press(move |_: &PressEvent| expanded.set(!expanded.get()))
                .app_class(cls("rounded-md px-2.5 py-1 hover:bg-accent"))
                .child(
                    text(label)
                        .number_of_lines(1)
                        .app_class(cls("text-xs font-medium tabular-nums text-primary")),
                ),
        )
    });

    view()
        .app_class(cls("gap-0.5"))
        .child(header_bar)
        .child(column_header)
        .children(rows)
        .children(toggle)
}

/// Two-sided OTC multi-dealer quote book: bond identity header with rating and currency chips,
/// 3-up metadata strip (`ISIN`, remaining term, as-of date), and stacked Bid/Ask dealer tables
/// with independent collapsible previews.
#[component]
pub fn BondQuoteBook(props: BondQuoteBookProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let expanded_bids = signal(false);
    let expanded_asks = signal(false);

    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = bond_labels(locale);
        props.snapshot.with(|s| {
            let rating_badge = s
                .rating
                .as_deref()
                .map(str::trim)
                .filter(|r| !r.is_empty())
                .map(|r| bond_chip(r.to_owned(), rating_tone(r)));
            let currency_badge = (!s.currency.trim().is_empty())
                .then(|| bond_chip(s.currency.trim().to_owned(), Tone::Outline));
            let issuer_line = (!s.issuer.trim().is_empty()).then(|| {
                text(s.issuer.clone())
                    .number_of_lines(1)
                    .app_class(cls("text-xs text-muted-foreground"))
            });

            let identity = view()
                .app_class(cls("flex-row items-start justify-between gap-3"))
                .child(
                    view()
                        .app_class(cls("flex-1 gap-0.5"))
                        .child(
                            value_text(
                                optional_text(Some(s.bond_name.as_str())),
                                "text-base font-semibold text-foreground",
                                locale,
                            )
                            .number_of_lines(1),
                        )
                        .children(issuer_line),
                )
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap items-center gap-1.5"))
                        .children(rating_badge)
                        .children(currency_badge),
                );

            let meta = view()
                .app_class(cls(
                    "flex-row flex-wrap gap-2 rounded-lg bg-muted px-3 py-2",
                ))
                .child(meta_cell(
                    w.isin,
                    optional_text(Some(s.isin.as_str())),
                    locale,
                ))
                .child(meta_cell(
                    w.remaining_term,
                    optional_text(s.remaining_term.as_deref()),
                    locale,
                ))
                .child(meta_cell(
                    w.date,
                    optional_text(Some(s.as_of.as_str())),
                    locale,
                ));

            view()
                .app_class(cls("gap-3"))
                .child(identity)
                .child(meta)
                .child(book_side_section(
                    s,
                    QuoteSide::Bid,
                    expanded_bids,
                    locale,
                    convention,
                ))
                .child(book_side_section(
                    s,
                    QuoteSide::Ask,
                    expanded_asks,
                    locale,
                    convention,
                ))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quote(offerer: &'static str, price: Option<f64>) -> DealerBookEntry {
        DealerBookEntry {
            offerer: offerer.into(),
            price,
            quantity: Some(5.0),
            yield_percent: Some(5.15),
        }
    }

    #[test]
    fn visible_count_respects_preview_and_expanded_state() {
        assert_eq!(visible_count(0, 2, false), 0);
        assert_eq!(visible_count(0, 2, true), 0);
        assert_eq!(visible_count(1, 2, false), 1);
        assert_eq!(visible_count(2, 2, false), 2);
        assert_eq!(visible_count(5, 2, false), 2);
        assert_eq!(visible_count(5, 2, true), 5);
        assert_eq!(visible_count(4, 0, false), 0);
        assert_eq!(visible_count(4, 0, true), 4);
    }

    #[test]
    fn best_price_selects_highest_bid_and_lowest_ask() {
        let quotes = [
            quote("Dealer A", Some(98.25)),
            quote("Dealer B", None),
            quote("Dealer C", Some(f64::NAN)),
            quote("Dealer D", Some(98.60)),
            quote("Dealer E", Some(98.10)),
        ];
        assert_eq!(best_price(&quotes, QuoteSide::Bid), Some(98.60));
        assert_eq!(best_price(&quotes, QuoteSide::Ask), Some(98.10));
        assert_eq!(best_price(&[], QuoteSide::Bid), None);
        assert_eq!(best_price(&[quote("Blank", None)], QuoteSide::Ask), None);
    }

    #[test]
    fn side_tint_and_quantity_formatting() {
        assert_eq!(
            side_bg_class(quote_side_class(QuoteSide::Bid, PriceConvention::GreenUp)),
            "bg-price-up/10"
        );
        assert_eq!(
            side_bg_class(quote_side_class(QuoteSide::Ask, PriceConvention::GreenUp)),
            "bg-price-down/10"
        );
        assert_eq!(
            side_bg_class(quote_side_class(QuoteSide::Bid, PriceConvention::RedUp)),
            "bg-price-down/10"
        );
        assert_eq!(quantity_text(Some(1250.5), Locale::En), "1,250.5");
        assert_eq!(quantity_text(None, Locale::En), NO_VALUE);
        assert_eq!(quantity_text(Some(f64::NAN), Locale::En), NO_VALUE);
    }
}
