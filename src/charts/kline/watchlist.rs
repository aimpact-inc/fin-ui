//! `<KLineWatchlist>`: the symbols the reader follows beside the chart, each with its last price, its change and a
//! sparkline of its recent closes. Pressing one picks it: the app loads its bars into `KLine`.

use nsh_core::{AccessibilityValue, prelude::*};

use crate::base::{Locale, PriceConvention, direction_class, trend_line};
use crate::charts::finance::{cls, owned};
use crate::core::format::{Delta, NO_VALUE, format_fixed, format_percent_change_in};

/// The decimal places a price takes when its item gives none.
const DEFAULT_DECIMALS: u16 = 2;
/// The most decimal places a price takes.
const MAX_DECIMALS: u16 = 12;

/// One symbol on a watchlist, as the app's quote feed gives it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct KLineWatchItem {
    /// The symbol the app loads bars for, such as `600519` or `BTC-USDT`; unique in the list.
    pub symbol: SharedString,
    /// The name shown under the symbol.
    #[prop(skip_none)]
    pub name: Option<SharedString>,
    /// The last price; missing shows the blank mark.
    #[prop(skip_none)]
    pub last: Option<f64>,
    /// The change from the previous close, in percent (`2.35` for +2.35%).
    #[prop(skip_none)]
    pub change_percent: Option<f64>,
    /// Recent closes, oldest first, for the sparkline; fewer than two draw none.
    #[prop(default)]
    pub closes: Vec<f64>,
    /// Decimal places of the price, 0 to 12; 2 by default.
    #[prop(skip_none)]
    pub decimals: Option<u16>,
}

/// A watchlist row's text: the price to its places and the change with its mark and sign.
#[derive(Debug, Clone, PartialEq)]
pub struct WatchRow {
    /// The last price, or the blank mark.
    pub last: String,
    /// The change in percent (`▲ +2.35%`) and its direction.
    pub change: Delta,
}

/// The text of `item`'s row in `locale`.
#[must_use]
pub fn watch_row(item: &KLineWatchItem, locale: Locale) -> WatchRow {
    let places = item.decimals.unwrap_or(DEFAULT_DECIMALS).min(MAX_DECIMALS);
    let last = match item.last {
        Some(v) if v.is_finite() => format_fixed(
            Some(v),
            u8::try_from(places).unwrap_or(2),
            false,
            locale.format(),
        ),
        _ => NO_VALUE.to_owned(),
    };
    // A feed's change can carry every digit of the division; the row shows hundredths of a percent.
    let change = format_percent_change_in(
        item.change_percent
            .filter(|v| v.is_finite())
            .map(|v| (v * 100.0).round() / 100.0),
        locale.format(),
    );
    WatchRow { last, change }
}

/// The props of [`KLineWatchlist`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KLineWatchlistProps {
    /// The symbols, in the order the reader keeps them.
    #[prop(default)]
    pub items: Prop<Vec<KLineWatchItem>>,
    /// The symbol on the chart; its row shows picked.
    pub selected: Prop<Option<SharedString>>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
    /// What screen readers say of the list.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// What the watchlist tells the app.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KLineWatchlistEvent {
    /// The reader picked a symbol: load its bars and hand it back as `selected`. Pressing the symbol already on the
    /// chart sends nothing.
    #[args(symbol)]
    Select(SharedString),
}

/// One row: the symbol over its name, the sparkline, and the price over its change in the change's color.
fn row(
    item: KLineWatchItem,
    props: KLineWatchlistProps,
    cx: Scope<KLineWatchlistEvent>,
) -> AnyElement {
    let locale = props.locale.get();
    let convention = PriceConvention::resolve(props.convention.get(), locale);
    let text_of = watch_row(&item, locale);
    let ink = direction_class(text_of.change.direction, convention);
    let symbol = item.symbol.clone();
    let chosen = {
        let symbol = symbol.clone();
        move || props.selected.get().as_ref() == Some(&symbol)
    };
    let spoken = format!("{}, {}", text_of.last, text_of.change.text);
    let pick = symbol.clone();
    nsh_base::button()
        .accessibility_label(Some(symbol.clone()))
        .accessibility_value(move || {
            Some(AccessibilityValue {
                text: Some(spoken.clone().into()),
                ..Default::default()
            })
        })
        .selected(chosen.clone())
        .app_class(move || {
            cls(if chosen() {
                "w-full flex-row items-center gap-2 rounded-md bg-muted px-2 py-1.5"
            } else {
                "w-full flex-row items-center gap-2 rounded-md px-2 py-1.5 hover:bg-muted"
            })
        })
        .on_press(move || {
            if props.selected.get_untracked().as_ref() == Some(&pick) {
                return;
            }
            cx.emit(KLineWatchlistEvent::Select(pick.clone()));
        })
        .child(
            view()
                .app_class(cls("flex-1 min-w-0"))
                .child(text(symbol).app_class(cls("text-sm font-semibold text-foreground")))
                .children(item.name.clone().map(|name| {
                    text(name)
                        .number_of_lines(1)
                        .app_class(cls("text-xs text-muted-foreground"))
                })),
        )
        .children((item.closes.len() >= 2).then(|| trend_line(&item.closes, false, convention)))
        .child(
            view()
                .app_class(cls("items-end"))
                .child(text(text_of.last).app_class(cls("text-sm tabular-nums text-foreground")))
                .child(
                    text(text_of.change.text)
                        .app_class(owned(format!("text-xs tabular-nums {ink}"))),
                ),
        )
        .into_element()
}

/// The watchlist: one row per symbol, the picked one marked.
#[component]
pub fn KLineWatchlist(
    props: KLineWatchlistProps,
    cx: Scope<KLineWatchlistEvent>,
) -> impl IntoElement {
    scroll().test_id("finance-kline-watchlist").child(
        view()
            .app_class(cls("w-full gap-0.5 py-1"))
            .accessible(true)
            .label(move || props.accessibility_label.get().unwrap_or_default())
            .child(dynamic(move || {
                props
                    .items
                    .get()
                    .into_iter()
                    .map(|item| row(item, props.clone(), cx))
                    .collect::<Vec<AnyElement>>()
            })),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(last: Option<f64>, change: Option<f64>, decimals: Option<u16>) -> KLineWatchItem {
        KLineWatchItem {
            symbol: "HBLH".into(),
            last,
            change_percent: change,
            decimals,
            ..Default::default()
        }
    }

    #[test]
    fn a_row_writes_the_price_to_its_places_and_the_change_with_its_sign() {
        let r = watch_row(&item(Some(12.345), Some(2.504_917), None), Locale::En);
        assert_eq!(r.last, "12.35");
        assert!(r.change.text.ends_with("+2.5%"), "{}", r.change.text);
        assert_eq!(r.change.direction, Some(crate::core::format::Direction::Up));
        let r = watch_row(&item(Some(0.000_123), Some(-1.0), Some(6)), Locale::En);
        assert_eq!(r.last, "0.000123");
        assert_eq!(
            r.change.direction,
            Some(crate::core::format::Direction::Down)
        );
    }

    #[test]
    fn a_missing_or_broken_figure_shows_the_blank_mark() {
        let r = watch_row(&item(None, None, None), Locale::ZhHans);
        assert_eq!(r.last, NO_VALUE);
        assert_eq!(r.change.direction, None);
        let r = watch_row(
            &item(Some(f64::NAN), Some(f64::INFINITY), Some(40)),
            Locale::En,
        );
        assert_eq!(r.last, NO_VALUE);
        assert_eq!(r.change.direction, None);
    }
}
