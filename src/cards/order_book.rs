//! `<OrderBook>`: an order book as a price ladder, asks over bids around the mid, each row with a bar of the side's
//! cumulative depth through it.

use nsh_core::{AccessibilityValue, prelude::*};

use super::common::{caption, cls};
use super::data::{amount_text, book_depth, book_row_text, crypto_price_text};
use super::labels::{DepthLabels, LadderLabels, depth, ladder};
use super::spec::OrderBookSnapshot;
use crate::base::{Locale, PriceConvention, direction_class};
use crate::charts::depth::{row_line, side_colors, spoken, stat};
use crate::core::book::{Depth, Side};
use crate::core::format::{Direction, NO_VALUE};

/// The props of [`OrderBook`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OrderBookProps {
    /// The order book, as the data tool returned it.
    pub snapshot: Prop<OrderBookSnapshot>,
    /// The levels shown on each side, nearest the mid first; every level by default.
    pub levels: Prop<Option<u32>>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default. Bids take a rise's, asks a fall's.
    pub convention: Prop<Option<PriceConvention>>,
    /// What screen readers say of the ladder.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The asks above the bids around the mid and spread. Each row's bar is its side's size from the best level through
/// it, against the deeper side's total over the rows shown. Hovering a row, pressing it, or the up and down arrows
/// once the ladder has the focus pick a level, and the line under the ladder sums filling the book through it;
/// Escape, leaving the ladder or its losing the focus clears the pick, and that line then shows each side's total.
/// A book the core rejects draws the blank mark.
#[component]
pub fn OrderBook(props: OrderBookProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let picked = signal(None::<(Side, usize)>);
    let focused = signal(false);
    let book = computed(move || props.snapshot.with(book_depth));
    let shown = move || props.levels.get().map_or(usize::MAX, |n| n as usize);
    let rows = computed(move || {
        let shown = shown();
        book.with(|b| b.as_ref().map(|b| b.ladder(shown)).unwrap_or_default())
    });
    let summary = computed(move || {
        let locale = props.locale.get();
        let (side, index) = picked.get()?;
        book.with(|book| {
            let summary = book.as_ref().ok()?.summary(side, index)?;
            Some(props.snapshot.with(|s| book_row_text(s, &summary, locale)))
        })
    });
    effect(move || {
        if !focused.get() {
            return;
        }
        for (keystroke, step) in [("up", -1_isize), ("down", 1)] {
            on_key_with(
                keystroke,
                KeyOptions {
                    repeat: true,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| {
                    rows.with(|rows| {
                        let at = picked.get().and_then(|p| rows.iter().position(|r| *r == p));
                        let next = match at {
                            Some(i) => i
                                .saturating_add_signed(step)
                                .min(rows.len().saturating_sub(1)),
                            // The first press starts at the best level on the side the arrow points to.
                            None => rows.iter().position(|r| r.0 == Side::Bid).map_or(0, |bid| {
                                if step < 0 { bid.saturating_sub(1) } else { bid }
                            }),
                        };
                        picked.set(rows.get(next).copied());
                    });
                },
            );
        }
        on_key_with(
            "escape",
            KeyOptions {
                for_focus: true,
                ..Default::default()
            },
            move |_| picked.set(None),
        );
    });
    view()
        .app_class(cls("gap-2"))
        .focusable(true)
        .accessible(true)
        .label(move || props.accessibility_label.get().unwrap_or_default())
        .accessibility_value(move || {
            let words = depth(props.locale.get());
            summary.with(|row| {
                row.as_ref().map(|row| AccessibilityValue {
                    text: Some(spoken(words, row).into()),
                    ..Default::default()
                })
            })
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || {
            focused.set(false);
            picked.set(None);
        })
        .on_mouse_leave(move |_: &MouseEvent| picked.set(None))
        .child(dynamic(move || {
            let locale = props.locale.get();
            let convention = PriceConvention::resolve(props.convention.get(), locale);
            book.with(|book| match book {
                Ok(book) => props
                    .snapshot
                    .with(|s| ladder_view(book, s, shown(), locale, convention, picked)),
                Err(_) => caption(NO_VALUE).into_element(),
            })
        }))
        .child(dynamic(move || {
            let locale = props.locale.get();
            let words = depth(locale);
            let convention = PriceConvention::resolve(props.convention.get(), locale);
            summary.with(|row| match row {
                Some(row) => row_line(words, row, convention),
                None => book.with(|book| {
                    let Ok(book) = book else {
                        return view().into_element();
                    };
                    props
                        .snapshot
                        .with(|s| totals_line(book, s, shown(), words, locale, convention))
                }),
            })
        }))
}

/// Each side's total size over the rows shown, in its color.
fn totals_line(
    book: &Depth,
    s: &OrderBookSnapshot,
    shown: usize,
    words: &DepthLabels,
    locale: Locale,
    convention: PriceConvention,
) -> AnyElement {
    let total = |side: Side| {
        let size = book.cum_base_within(side, shown)?;
        Some(format!(
            "{} {}",
            amount_text(Some(size), s.base_decimals, locale),
            s.pair.base
        ))
    };
    let item = |side: Side, direction: Direction| {
        total(side).map(|value| {
            stat(
                words.side(side),
                value,
                direction_class(Some(direction), convention).to_owned(),
            )
        })
    };
    view()
        .app_class(cls(
            "min-h-4 flex-row flex-wrap items-baseline gap-x-3 gap-y-1",
        ))
        .children(item(Side::Bid, Direction::Up))
        .children(item(Side::Ask, Direction::Down))
        .into_element()
}

/// The header, the asks, the mid row and the bids.
fn ladder_view(
    book: &Depth,
    s: &OrderBookSnapshot,
    shown: usize,
    locale: Locale,
    convention: PriceConvention,
    picked: Signal<Option<(Side, usize)>>,
) -> AnyElement {
    let words = depth(locale);
    let columns = ladder(locale);
    let (bid_color, ask_color) = side_colors(convention);
    let deepest = book.max_cum_base_within(shown);
    let price = |v: f64| crypto_price_text(Some(v), s.price_digits, locale);
    let size = |v: f64| amount_text(Some(v), s.base_decimals, locale);
    let row = |(side, index): (Side, usize)| {
        let level = book.side(side)[index];
        let color = match side {
            Side::Bid => bid_color,
            Side::Ask => ask_color,
        };
        let fill = if deepest > 0.0 {
            (level.cum_base / deepest) as f32
        } else {
            0.0
        };
        ladder_row(
            [
                price(level.price),
                size(level.quantity),
                size(level.cum_base),
            ],
            color,
            fill,
            (side, index),
            picked,
        )
    };
    let rows = book.ladder(shown);
    let split = rows
        .iter()
        .position(|r| r.0 == Side::Bid)
        .unwrap_or(rows.len());
    let mid_row = view()
        .app_class(cls(
            "flex-row items-baseline gap-3 border-y border-border px-1 py-1.5",
        ))
        .child(
            text(crypto_price_text(book.mid(), s.price_digits, locale))
                .app_class(cls("text-sm font-semibold tabular-nums text-foreground")),
        )
        .children(book.spread().map(|spread| {
            view()
                .app_class(cls("flex-row items-baseline gap-1"))
                .child(text(words.spread).app_class(cls("text-xs text-muted-foreground")))
                .child(
                    text(price(spread))
                        .app_class(cls("text-xs tabular-nums text-muted-foreground")),
                )
        }));
    view()
        .child(header(columns, words, s))
        .children(rows[..split].iter().copied().map(row).collect::<Vec<_>>())
        .child(mid_row)
        .children(rows[split..].iter().copied().map(row).collect::<Vec<_>>())
        .into_element()
}

/// The column headers, each with the asset it counts in.
fn header(columns: &LadderLabels, words: &DepthLabels, s: &OrderBookSnapshot) -> View {
    let head = |label: &str, asset: &str, class: &'static str| {
        text(format!("{label} ({asset})")).app_class(cls(class))
    };
    let right = "flex-1 text-right text-xs text-muted-foreground";
    view()
        .app_class(cls("flex-row gap-3 px-1 pb-1"))
        .child(head(
            columns.price,
            &s.pair.quote,
            "flex-1 text-xs text-muted-foreground",
        ))
        .child(head(columns.size, &s.pair.base, right))
        .child(head(words.total, &s.pair.base, right))
}

/// One level: its price in its side's color, its size and the side's size through it, over a bar of that depth
/// from the right edge.
fn ladder_row(
    [price, size, total]: [String; 3],
    color: &'static str,
    fill: f32,
    level: (Side, usize),
    picked: Signal<Option<(Side, usize)>>,
) -> View {
    let fill = fill.clamp(0.0, 1.0);
    view()
        .app_class(cls("relative flex-row gap-3 px-1 py-0.5"))
        .on_mouse_enter(move |_: &MouseEvent| picked.set(Some(level)))
        // A press pins the level, as hovering it does, so a click on the hovered row keeps its summary.
        .on_press(move |_: &PressEvent| picked.set(Some(level)))
        .child(
            view()
                .app_class(cls("absolute inset-0 bg-muted"))
                .pointer_events(PointerEvents::None)
                .opacity(move || {
                    if picked.get() == Some(level) {
                        1.0_f32
                    } else {
                        0.0
                    }
                }),
        )
        .child(
            view()
                .app_class(cls("absolute inset-0 flex-row"))
                .pointer_events(PointerEvents::None)
                .child(view().flex_grow(1.0 - fill))
                .child(
                    view()
                        .flex_grow(fill)
                        .app_class(Some(format!("bg-{color}/15").into())),
                ),
        )
        .child(text(price).app_class(Some(
            format!("flex-1 text-xs tabular-nums text-{color}").into(),
        )))
        .child(text(size).app_class(cls(
            "flex-1 text-right text-xs tabular-nums text-foreground",
        )))
        .child(text(total).app_class(cls(
            "flex-1 text-right text-xs tabular-nums text-muted-foreground",
        )))
}
