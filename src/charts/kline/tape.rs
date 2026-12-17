//! `<KLineTradeTape>`: the latest trades beside the chart, newest at the top, each price in the color of the side that
//! took it.

use nsh_core::prelude::*;

use crate::base::{Locale, PriceConvention, direction_class};
use crate::charts::finance::{cls, owned};
use crate::core::format::{Direction, format_fixed};

/// The rows shown when the app gives no number.
const DEFAULT_ROWS: u32 = 30;
/// The decimal places a price takes when the app gives none.
const DEFAULT_PRICE_DECIMALS: u16 = 2;
/// The decimal places a size takes when the app gives none.
const DEFAULT_QUANTITY_DECIMALS: u16 = 0;
/// The most decimal places a figure takes.
const MAX_DECIMALS: u16 = 12;

/// Which side took a trade: a buyer lifting the ask, or a seller hitting the bid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KLineTradeSide {
    /// A buyer took the ask: the price shows in a rise's color.
    #[default]
    Buy,
    /// A seller took the bid: the price shows in a fall's color.
    Sell,
}

/// One trade, as the app's feed gives it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct KLineTrade {
    /// When it traded: a clock time (`14:03:27`) or a timestamp (`2026-12-04T14:03:27Z`), of which the tape shows the
    /// clock time.
    pub time: SharedString,
    /// The price.
    pub price: f64,
    /// The size.
    pub quantity: f64,
    /// The side that took it.
    pub side: KLineTradeSide,
}

/// A tape row's text.
#[derive(Debug, Clone, PartialEq)]
pub struct TapeRow {
    pub time: String,
    pub price: String,
    pub quantity: String,
    pub side: KLineTradeSide,
}

/// The clock time of `time`: what follows the `T` of a timestamp, to the second; a clock time as it is.
fn clock(time: &str) -> String {
    let after = time.split_once('T').map_or(time, |(_, t)| t);
    after.chars().take(8).collect()
}

fn places(decimals: Option<u16>, default: u16) -> u8 {
    u8::try_from(decimals.unwrap_or(default).min(MAX_DECIMALS)).unwrap_or(2)
}

/// The rows of the tape: the latest `rows` of `trades` (oldest first, as they stream in), newest first. A trade
/// whose price or size is not a positive number is left out.
#[must_use]
pub fn tape_rows(
    trades: &[KLineTrade],
    rows: usize,
    price_decimals: Option<u16>,
    quantity_decimals: Option<u16>,
    locale: Locale,
) -> Vec<TapeRow> {
    let (pp, qp) = (
        places(price_decimals, DEFAULT_PRICE_DECIMALS),
        places(quantity_decimals, DEFAULT_QUANTITY_DECIMALS),
    );
    trades
        .iter()
        .rev()
        .filter(|t| {
            t.price.is_finite() && t.price > 0.0 && t.quantity.is_finite() && t.quantity > 0.0
        })
        .take(rows)
        .map(|t| TapeRow {
            time: clock(&t.time),
            price: format_fixed(Some(t.price), pp, false, locale.format()),
            quantity: format_fixed(Some(t.quantity), qp, false, locale.format()),
            side: t.side,
        })
        .collect()
}

/// The column heads, by locale.
fn heads(locale: Locale) -> [&'static str; 3] {
    match locale {
        Locale::En => ["Time", "Price", "Size"],
        Locale::ZhHans => ["时间", "价格", "数量"],
        Locale::ZhHant | Locale::ZhHk => ["時間", "價格", "數量"],
    }
}

/// The props of [`KLineTradeTape`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KLineTradeTapeProps {
    /// The trades, oldest first, as they stream in.
    #[prop(default)]
    pub trades: Prop<Vec<KLineTrade>>,
    /// The most rows shown; 30 by default.
    pub rows: Prop<Option<u32>>,
    /// Decimal places of the prices, 0 to 12; 2 by default.
    pub price_decimals: Prop<Option<u16>>,
    /// Decimal places of the sizes, 0 to 12; none by default.
    pub quantity_decimals: Prop<Option<u16>>,
    /// The language of the heads and figures (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default. Buys take a rise's, sells a fall's.
    pub convention: Prop<Option<PriceConvention>>,
    /// What screen readers say of the tape.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The tape: time, price and size, newest trade first.
#[component]
pub fn KLineTradeTape(props: KLineTradeTapeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let head = move |i: usize, align: &'static str| {
        text(move || SharedString::from(heads(props.locale.get())[i])).app_class(owned(format!(
            "flex-1 text-xs text-muted-foreground {align}"
        )))
    };
    view()
        .test_id("finance-kline-tape")
        .app_class(cls("gap-0.5"))
        .accessible(true)
        .label(move || props.accessibility_label.get().unwrap_or_default())
        .child(
            view()
                .flex_row()
                .app_class(cls("px-2"))
                .child(head(0, "text-left"))
                .child(head(1, "text-right"))
                .child(head(2, "text-right")),
        )
        .child(dynamic(move || {
            let locale = props.locale.get();
            let convention = PriceConvention::resolve(props.convention.get(), locale);
            let rows = props.rows.get().unwrap_or(DEFAULT_ROWS) as usize;
            props
                .trades
                .with(|trades| {
                    tape_rows(
                        trades,
                        rows,
                        props.price_decimals.get(),
                        props.quantity_decimals.get(),
                        locale,
                    )
                })
                .into_iter()
                .map(|r| {
                    let direction = match r.side {
                        KLineTradeSide::Buy => Direction::Up,
                        KLineTradeSide::Sell => Direction::Down,
                    };
                    let ink = direction_class(Some(direction), convention);
                    view()
                        .flex_row()
                        .app_class(cls("px-2"))
                        .child(text(r.time).app_class(cls(
                            "flex-1 text-left text-xs tabular-nums text-muted-foreground",
                        )))
                        .child(text(r.price).app_class(owned(format!(
                            "flex-1 text-right text-xs tabular-nums {ink}"
                        ))))
                        .child(text(r.quantity).app_class(cls(
                            "flex-1 text-right text-xs tabular-nums text-foreground",
                        )))
                        .into_element()
                })
                .collect::<Vec<AnyElement>>()
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trade(time: &'static str, price: f64, quantity: f64, side: KLineTradeSide) -> KLineTrade {
        KLineTrade {
            time: time.into(),
            price,
            quantity,
            side,
        }
    }

    #[test]
    fn the_tape_shows_the_latest_trades_newest_first() {
        let trades = [
            trade("09:30:00", 10.0, 100.0, KLineTradeSide::Buy),
            trade("2026-12-04T09:30:05Z", 10.05, 200.0, KLineTradeSide::Sell),
            trade("09:30:09", 10.1, 300.0, KLineTradeSide::Buy),
        ];
        let rows = tape_rows(&trades, 2, None, None, Locale::En);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].time, "09:30:09");
        assert_eq!(rows[0].price, "10.10");
        assert_eq!(rows[1].time, "09:30:05");
        assert_eq!(rows[1].quantity, "200");
        assert_eq!(rows[1].side, KLineTradeSide::Sell);
    }

    #[test]
    fn a_trade_without_a_positive_price_or_size_is_left_out() {
        let trades = [
            trade("1", 10.0, 1.5, KLineTradeSide::Buy),
            trade("2", f64::NAN, 1.0, KLineTradeSide::Buy),
            trade("3", 10.0, 0.0, KLineTradeSide::Sell),
        ];
        let rows = tape_rows(&trades, 10, Some(1), Some(3), Locale::ZhHans);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].price, "10.0");
        assert_eq!(rows[0].quantity, "1.500");
    }
}
