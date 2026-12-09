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

/// One venue's current funding of an asset.
///
/// The Host bounds `interval_hours` to `1..=8`, as [`FundingSnapshot`]'s.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct VenueRate {
    /// The rate of the interval now accruing, in percent per interval (0.01 is 0.01%).
    pub rate_percent: f64,
    /// Hours between settlements on this venue for this asset.
    pub interval_hours: u16,
}

/// One asset's current funding on each venue.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FundingMatrixRow {
    /// The asset, such as `BTC`.
    pub asset: SharedString,
    /// One entry per venue, in the order of the snapshot's `venues`; null where the venue lists no perpetual of the
    /// asset.
    pub rates: Vec<Option<VenueRate>>,
}

/// Current funding of several assets across venues, for comparing the carry of one asset between venues.
///
/// Rates are per each venue's own settlement interval, as the venue quotes them. The Host requires every row to
/// have one entry per venue.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FundingMatrixSnapshot {
    /// UTC timestamp of the snapshot, `YYYY-MM-DDTHH:MM:SSZ`.
    pub as_of: SharedString,
    /// The venues, left to right.
    pub venues: Vec<SharedString>,
    /// The assets, top to bottom.
    pub rows: Vec<FundingMatrixRow>,
}
