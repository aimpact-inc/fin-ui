use nsh_core::prelude::*;

/// A scheduled release of locked tokens to one recipient group: a supply event, the token counterpart of a lock-up
/// expiry ([`EventType::Lockup`](super::EventType::Lockup)).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct TokenUnlockEntry {
    /// ISO date (`YYYY-MM-DD`) the tokens unlock.
    pub date: SharedString,
    /// Who receives them, as the data tool names the group: `Team`, `Investors`, `Ecosystem`.
    pub recipient: SharedString,
    /// Tokens unlocked, not negative.
    pub amount: f64,
}

/// A token's supply tiers, price and unlock schedule. Every figure is optional: a missing tier draws nothing.
///
/// fin-ui rejects inconsistent tiers (circulating above total, total above max, a negative amount, more unlocking
/// within the window than is locked) and draws nothing for them. The Host bounds `decimals` to `0..=100` and
/// requires `unlocks` in ascending date order.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct TokenSupplySnapshot {
    /// ISO date of the snapshot; the unlock window starts the day after.
    pub as_of: SharedString,
    /// Token symbol, such as `ARB`.
    pub symbol: SharedString,
    /// Asset the price and values are in, such as `USD` or `USDT`.
    pub quote: SharedString,
    /// Decimal places token amounts are shown to.
    pub decimals: u16,
    /// Price per token in `quote`, when given.
    #[prop(skip_none)]
    pub price: Option<f64>,
    /// Tokens in circulation, when given.
    #[prop(skip_none)]
    pub circulating: Option<f64>,
    /// Tokens issued so far, circulating and locked, when given.
    #[prop(skip_none)]
    pub total: Option<f64>,
    /// Tokens that can ever exist, when supply is capped and the tool gives it.
    #[prop(skip_none)]
    pub max: Option<f64>,
    /// Scheduled unlocks, oldest first, when given.
    #[prop(skip_none)]
    pub unlocks: Option<Vec<TokenUnlockEntry>>,
}
