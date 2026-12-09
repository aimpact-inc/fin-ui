use nsh_core::prelude::*;

use super::Pair;

/// A price level of an order book.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct BookLevel {
    /// Price in the quote asset.
    pub price: f64,
    /// Size resting at the price, in the base asset.
    pub quantity: f64,
}

/// An order book at one moment: the snapshot a depth chart and an order book list both read.
///
/// Prices are in the quote asset and sizes in the base asset. The Host bounds `price_digits` to `1..=17` and
/// `base_decimals` and `quote_decimals` to `0..=100`. The components reject a book whose levels are not finite and
/// positive, are out of order, or cross, and draw nothing for it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct OrderBookSnapshot {
    /// UTC timestamp of the book, `YYYY-MM-DDTHH:MM:SSZ`.
    pub as_of: SharedString,
    /// The instrument.
    pub pair: Pair,
    /// Significant digits of every price (the venue's tick precision).
    pub price_digits: u16,
    /// Decimal places of the base asset.
    pub base_decimals: u16,
    /// Decimal places of the quote asset.
    pub quote_decimals: u16,
    /// Buy orders, best (highest price) first, each price below the one before.
    pub bids: Vec<BookLevel>,
    /// Sell orders, best (lowest price) first, each price above the one before.
    pub asks: Vec<BookLevel>,
}

/// A price range where positions are estimated to be liquidated.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct LiquidationLevel {
    /// Lower price bound, in the quote asset.
    pub low: f64,
    /// Upper price bound, above `low`.
    pub high: f64,
    /// Estimated size liquidated inside the range, in `sizeAsset`.
    pub size: f64,
}

/// Estimated liquidation levels of one instrument, drawn as price bands over a chart.
///
/// The Host bounds `size_decimals` to `0..=100`. A level with bounds not finite and ascending, or a size not finite
/// and non-negative, makes the components draw no band.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct LiquidationLevels {
    /// UTC timestamp of the estimate, `YYYY-MM-DDTHH:MM:SSZ`.
    pub as_of: SharedString,
    /// Code of the asset the sizes count, such as `USDT` for notional or `BTC` for contracts in the base asset.
    pub size_asset: SharedString,
    /// Decimal places of `size_asset`.
    pub size_decimals: u16,
    /// The ranges, in tool order.
    pub levels: Vec<LiquidationLevel>,
}
