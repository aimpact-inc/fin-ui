use nsh_core::prelude::*;

/// A cost price and the share of the holdings bought at it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ChipLevel {
    /// The cost price, in the snapshot's currency.
    pub price: f64,
    /// The percent of the holdings at the price (`2.5` is 2.5%).
    pub percent: f64,
}

/// A security's cost-basis (chip) distribution: how its holdings spread over the prices they were bought at.
///
/// fin-ui weighs each level against the levels' total, so percents that sum to slightly more or less than 100 from
/// rounding read the same. It rejects levels not in strictly ascending price, a price not finite and positive, a
/// negative or non-finite percent, or levels that are all zero, and draws nothing for them. The Host bounds
/// `price_digits` to `1..=17`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ChipDistributionSnapshot {
    /// ISO date of the distribution.
    pub as_of: SharedString,
    /// ISO 4217 code of the prices.
    pub currency: SharedString,
    /// Significant digits every price, the average cost included, is shown to (the market's tick precision).
    pub price_digits: u16,
    /// The current price, which splits the holdings into those in profit and those at a loss.
    pub price: f64,
    /// The levels, lowest price first.
    pub levels: Vec<ChipLevel>,
}
