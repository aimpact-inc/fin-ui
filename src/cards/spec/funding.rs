use nsh_core::prelude::*;

/// A settled funding.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FundingPoint {
    /// UTC timestamp of the settlement, `YYYY-MM-DDTHH:MM:SSZ`.
    pub time: SharedString,
    /// The settled rate in percent (0.01 is 0.01%).
    pub rate_percent: f64,
}

/// A perpetual's funding: the settled history, the rate of the interval now accruing, and when it settles.
///
/// Rates are in percent per interval, as [`super::CryptoQuoteSnapshot`]'s `funding_rate_percent`. The Host bounds
/// `interval_hours` to `1..=8` and requires `history` in strictly ascending time.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FundingSnapshot {
    /// UTC timestamp of the snapshot, `YYYY-MM-DDTHH:MM:SSZ`.
    pub as_of: SharedString,
    /// Hours between settlements on this venue.
    pub interval_hours: u16,
    /// The rate of the interval now accruing, which settles at `next_funding_time`.
    pub current_rate_percent: f64,
    /// The venue's estimate of the interval after it, when given.
    #[prop(skip_none)]
    pub predicted_rate_percent: Option<f64>,
    /// UTC timestamp of the next settlement, `YYYY-MM-DDTHH:MM:SSZ`.
    pub next_funding_time: SharedString,
    /// Settled rates, oldest first.
    pub history: Vec<FundingPoint>,
}
