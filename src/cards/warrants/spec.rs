//! The data of the warrant and CBBC cards and charts, as the data tool returns it. A product's direction is only ever
//! its `kind` field, never guessed from its name; a code the tool has no terms for still arrives, its terms missing.

use nsh_core::prelude::*;

/// What a Hong Kong structured product is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum WarrantKind {
    #[default]
    CallWarrant,
    PutWarrant,
    BullCbbc,
    BearCbbc,
}

impl WarrantKind {
    /// Whether it gains when the underlying rises.
    #[must_use]
    pub fn bullish(self) -> bool {
        matches!(self, Self::CallWarrant | Self::BullCbbc)
    }

    /// Whether it is a callable bull/bear contract.
    #[must_use]
    pub fn cbbc(self) -> bool {
        matches!(self, Self::BullCbbc | Self::BearCbbc)
    }

    /// The same kind in the core's terms.
    #[must_use]
    pub fn core(self) -> crate::core::warrants::WarrantKind {
        use crate::core::warrants::WarrantKind as K;
        match self {
            Self::CallWarrant => K::CallWarrant,
            Self::PutWarrant => K::PutWarrant,
            Self::BullCbbc => K::BullCbbc,
            Self::BearCbbc => K::BearCbbc,
        }
    }
}

/// One warrant or CBBC, priced.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct WarrantQuoteSnapshot {
    pub as_of: SharedString,
    pub code: SharedString,
    pub name: SharedString,
    pub issuer: SharedString,
    pub currency: SharedString,
    pub kind: WarrantKind,
    pub price: f64,
    #[prop(skip_none)]
    pub change: Option<f64>,
    #[prop(skip_none)]
    pub change_percent: Option<f64>,
    pub strike: f64,
    /// A CBBC's call level.
    #[prop(skip_none)]
    pub call_level: Option<f64>,
    /// Underlying units per product unit: `0.01` for a 100 : 1 ratio.
    pub entitlement: f64,
    /// The expiry date (ISO).
    pub expiry: SharedString,
    pub days: u32,
    #[prop(skip_none)]
    pub effective_gearing: Option<f64>,
    #[prop(skip_none)]
    pub premium_percent: Option<f64>,
    #[prop(skip_none)]
    pub outstanding_percent: Option<f64>,
    #[prop(skip_none)]
    pub iv_percent: Option<f64>,
    pub underlying_name: SharedString,
    pub underlying_price: f64,
    #[prop(skip_none)]
    pub underlying_change_percent: Option<f64>,
}

/// One line of a warrant list. Everything past the code and issuer is missing for a code without terms.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct WarrantRow {
    pub code: SharedString,
    pub issuer: SharedString,
    #[prop(skip_none)]
    pub kind: Option<WarrantKind>,
    #[prop(skip_none)]
    pub strike: Option<f64>,
    #[prop(skip_none)]
    pub call_level: Option<f64>,
    #[prop(skip_none)]
    pub expiry: Option<SharedString>,
    #[prop(skip_none)]
    pub outstanding_percent: Option<f64>,
    #[prop(skip_none)]
    pub premium_percent: Option<f64>,
    #[prop(skip_none)]
    pub effective_gearing: Option<f64>,
    #[prop(skip_none)]
    pub iv_percent: Option<f64>,
    #[prop(skip_none)]
    pub last: Option<f64>,
    #[prop(skip_none)]
    pub change_percent: Option<f64>,
}

/// The warrants and CBBCs on one underlying. Prices and outstanding quantities come on their own dates.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct WarrantTableSnapshot {
    pub pricing_as_of: SharedString,
    pub outstanding_as_of: SharedString,
    pub underlying: SharedString,
    pub rows: Vec<WarrantRow>,
}

/// The outstanding value of the CBBCs called at one level.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct CallLevel {
    pub call_level: f64,
    /// `bullCbbc` or `bearCbbc`.
    pub kind: WarrantKind,
    /// The outstanding value, in the currency.
    pub outstanding: f64,
}

#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct CallLevelSnapshot {
    pub as_of: SharedString,
    pub underlying: SharedString,
    pub currency: SharedString,
    pub spot: f64,
    pub levels: Vec<CallLevel>,
}

/// The terms a payoff needs.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct CbbcPayoffSnapshot {
    pub as_of: SharedString,
    pub code: SharedString,
    pub currency: SharedString,
    pub kind: WarrantKind,
    pub price: f64,
    pub strike: f64,
    #[prop(skip_none)]
    pub call_level: Option<f64>,
    pub entitlement: f64,
    pub underlying_price: f64,
}

/// One CBBC on the gearing scatter.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct GearingPoint {
    pub kind: WarrantKind,
    pub distance_percent: f64,
    pub gearing: f64,
    pub turnover: f64,
}

#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct GearingSnapshot {
    pub as_of: SharedString,
    pub underlying: SharedString,
    pub points: Vec<GearingPoint>,
}

/// One issuer's implied volatilities on an underlying.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct IssuerVol {
    pub issuer: SharedString,
    pub count: u32,
    pub median_percent: f64,
    pub low_percent: f64,
    pub high_percent: f64,
}

#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct IssuerVolSnapshot {
    pub as_of: SharedString,
    pub underlying: SharedString,
    #[prop(skip_none)]
    pub historical_vol_percent: Option<f64>,
    pub issuers: Vec<IssuerVol>,
}

/// A CBBC called on the day.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct CalledItem {
    pub code: SharedString,
    pub kind: WarrantKind,
    pub call_level: f64,
    pub strike: f64,
    pub entitlement: f64,
    /// The residual value per unit, once published.
    #[prop(skip_none)]
    pub residual_value: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct CalledSnapshot {
    pub as_of: SharedString,
    pub date: SharedString,
    pub underlying: SharedString,
    pub items: Vec<CalledItem>,
}

/// How many CBBCs were called on a trading day.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct CalledDay {
    /// ISO date.
    pub date: SharedString,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct CalledMonth {
    /// `2026-10`.
    pub month: SharedString,
    pub days: Vec<CalledDay>,
    #[prop(skip_none)]
    pub settlement_median: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct CalledCalendarSnapshot {
    pub as_of: SharedString,
    pub underlying: SharedString,
    pub months: Vec<CalledMonth>,
}
