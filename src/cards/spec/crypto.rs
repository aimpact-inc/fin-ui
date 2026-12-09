use nsh_core::prelude::*;

/// What a pair trades as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ContractKind {
    /// The asset itself.
    #[default]
    Spot,
    /// A futures contract that never expires, held to the spot price by funding.
    Perpetual,
    /// A futures contract that settles on its expiry.
    Future,
}

/// A trading pair on a venue: BTC/USDT perpetual on one exchange is another instrument than BTC/USD spot on another.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct Pair {
    /// Base asset code, such as `BTC`.
    pub base: SharedString,
    /// Quote asset code: any asset (`USDT`, `BTC`), not only an ISO 4217 currency.
    pub quote: SharedString,
    /// Exchange or venue name.
    pub venue: SharedString,
    /// What the pair trades as.
    pub contract: ContractKind,
    /// ISO date a future settles, when the tool states it. The Host allows it only on a `future`.
    #[prop(skip_none)]
    pub expiry: Option<SharedString>,
}

/// A pair's quote over the rolling 24-hour window a 24/7 market uses in place of a previous close.
///
/// Prices are in the quote asset. The Host bounds `price_digits` to `1..=17` and `base_decimals` to `0..=100`, and
/// allows the derivative fields (`mark` to `open_interest`) only on a perpetual or a future.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct CryptoQuoteSnapshot {
    /// UTC timestamp of the quote, `YYYY-MM-DDTHH:MM:SSZ`.
    pub as_of: SharedString,
    /// The instrument.
    pub pair: Pair,
    /// Significant digits of every price (the venue's tick precision).
    pub price_digits: u16,
    /// Decimal places of the base asset.
    pub base_decimals: u16,
    /// Last traded price.
    pub last: f64,
    /// Price 24 hours before `as_of`, which the 24h change is measured from.
    pub open_24h: f64,
    /// Highest price in the last 24 hours.
    pub high_24h: f64,
    /// Lowest price in the last 24 hours.
    pub low_24h: f64,
    /// Traded in the last 24 hours, in the base asset.
    pub base_volume_24h: f64,
    /// Traded in the last 24 hours, in the quote asset.
    pub quote_volume_24h: f64,
    /// Mark price of a derivative, when given.
    #[prop(skip_none)]
    pub mark: Option<f64>,
    /// Index price a derivative tracks, when given.
    #[prop(skip_none)]
    pub index: Option<f64>,
    /// Funding rate of the current interval in percent (0.01 is 0.01%), when given.
    #[prop(skip_none)]
    pub funding_rate_percent: Option<f64>,
    /// UTC timestamp of the next funding, `YYYY-MM-DDTHH:MM:SSZ`, when given.
    #[prop(skip_none)]
    pub next_funding_time: Option<SharedString>,
    /// Open interest in the quote asset, when given.
    #[prop(skip_none)]
    pub open_interest: Option<f64>,
}
