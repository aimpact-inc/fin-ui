use nsh_core::prelude::*;

use super::{MetricKind, Unit};
use crate::core::signals::SignalDirection;

/// Which side a signal points to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SignalSide {
    /// Toward a rise.
    #[default]
    Long,
    /// Toward a fall.
    Short,
}

impl From<SignalSide> for SignalDirection {
    fn from(side: SignalSide) -> Self {
        match side {
            SignalSide::Long => Self::Long,
            SignalSide::Short => Self::Short,
        }
    }
}

/// What a signal reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SignalCategory {
    /// Perpetual funding rates.
    #[default]
    Funding,
    /// Open interest.
    #[prop(rename = "open_interest")]
    OpenInterest,
    /// Liquidations.
    Liquidation,
    /// A technical indicator.
    Technical,
}

/// A fired signal, as the app defines it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct SignalEntry {
    /// The side it points to.
    pub direction: SignalSide,
    /// What it reads.
    pub category: SignalCategory,
    /// The app's name for it.
    pub name: SharedString,
    /// The timeframe it is computed on, as the app writes it (`1h`, `4h`).
    pub timeframe: SharedString,
    /// The reading that fired it, or null.
    pub value: Option<f64>,
    /// The measure of `value`.
    pub kind: MetricKind,
    /// The scale of an amount `value`; `one` for every other kind.
    pub unit: Unit,
    /// Strength step, `1..=5`.
    pub strength: u32,
    /// The app's weight in the composite bias, at least 0.
    pub weight: f64,
    /// UTC timestamp it fired at (`YYYY-MM-DDTHH:MM:SSZ`).
    pub fired_at: SharedString,
}

/// Fired signals. Read by both the signal list and the bias gauge, so the score is always that of the listed signals.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct SignalSnapshot {
    /// UTC timestamp of the snapshot (`YYYY-MM-DDTHH:MM:SSZ`), which ages are measured from.
    pub as_of: SharedString,
    /// Signals, in app order.
    pub signals: Vec<SignalEntry>,
}

/// One asset's move and positioning.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct RegimeAsset {
    /// Display code (`BTC`).
    pub code: SharedString,
    /// Price change in percent.
    pub price_change_percent: f64,
    /// Open-interest change in percent.
    pub open_interest_change_percent: f64,
    /// Open interest, at least 0, in one unit across the assets.
    pub open_interest: f64,
}

/// Assets by price change and open-interest change over one window.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct RegimeSnapshot {
    /// ISO date or UTC timestamp of the snapshot.
    pub as_of: SharedString,
    /// Assets, in app order.
    pub assets: Vec<RegimeAsset>,
}
