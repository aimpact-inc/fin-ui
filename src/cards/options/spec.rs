//! The data of the option cards and charts, as the data tool returns it. The Host checks bounds and formats.

use nsh_core::prelude::*;

/// One side of a strike's quote. Each figure is `None` when the venue did not report it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct OptionQuote {
    /// Last traded price.
    #[prop(skip_none)]
    pub last: Option<f64>,
    /// Today's change of the last price, in percent (`5.2` is 5.2%).
    #[prop(skip_none)]
    pub change_percent: Option<f64>,
    /// Implied volatility in percent (`32.4` is 32.4%).
    #[prop(skip_none)]
    pub iv_percent: Option<f64>,
    /// Delta as the venue reports it (−1 to 1).
    #[prop(skip_none)]
    pub delta: Option<f64>,
    /// Open contracts.
    #[prop(skip_none)]
    pub open_interest: Option<f64>,
    /// Contracts traded today.
    #[prop(skip_none)]
    pub volume: Option<f64>,
}

/// A strike's call and put.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct OptionChainRow {
    pub strike: f64,
    #[prop(skip_none)]
    pub call: Option<OptionQuote>,
    #[prop(skip_none)]
    pub put: Option<OptionQuote>,
}

/// The strikes of one expiry, ascending.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct OptionExpiry {
    /// ISO date of the expiry.
    pub date: SharedString,
    /// Calendar days left.
    pub days: u32,
    pub rows: Vec<OptionChainRow>,
}

/// An underlying's listed options by expiry, nearest first.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct OptionChainSnapshot {
    /// ISO date (and time) of the quotes.
    pub as_of: SharedString,
    /// Display name of the underlying.
    pub underlying: SharedString,
    /// ISO 4217 code the prices are in.
    pub currency: SharedString,
    /// The underlying's last price.
    pub spot: f64,
    pub expiries: Vec<OptionExpiry>,
}

/// Call or put.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum OptionSide {
    #[default]
    Call,
    Put,
}

/// One contract, for its sensitivities: fin-ui prices it from its implied volatility.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct OptionContractSnapshot {
    pub as_of: SharedString,
    /// Display name of the contract, such as `DEMO 12-30 132.5 C`.
    pub name: SharedString,
    pub currency: SharedString,
    pub side: OptionSide,
    pub strike: f64,
    /// The underlying's last price.
    pub spot: f64,
    /// Calendar days to expiry.
    pub days: u32,
    /// Implied volatility in percent.
    pub iv_percent: f64,
    /// Risk-free rate in percent.
    pub rate_percent: f64,
    /// Dividend yield in percent.
    #[prop(default)]
    pub dividend_yield_percent: f64,
}

/// Implied volatility by strike for one expiry.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct SmileCurve {
    /// ISO date of the expiry.
    pub expiry: SharedString,
    /// Calendar days left.
    pub days: u32,
    /// Strikes, ascending.
    pub strikes: Vec<f64>,
    /// Implied volatility in percent at each strike; `None` where none was quoted.
    pub iv_percent: Vec<Option<f64>>,
}

/// Implied volatility smiles of an underlying, nearest expiry first.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct VolSmileSnapshot {
    pub as_of: SharedString,
    pub underlying: SharedString,
    pub spot: f64,
    pub curves: Vec<SmileCurve>,
}

/// What a strategy leg holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LegInstrument {
    #[default]
    Call,
    Put,
    /// The underlying itself (a covered call's shares).
    Underlying,
}

/// One leg of a strategy.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct StrategyLeg {
    pub instrument: LegInstrument,
    /// Strike of an option leg.
    #[prop(skip_none)]
    pub strike: Option<f64>,
    /// Contracts (or shares): positive bought, negative sold.
    pub quantity: f64,
    /// Premium paid or received per unit, or the underlying's entry price.
    pub price: f64,
    /// Implied volatility of an option leg in percent, for today's value.
    #[prop(skip_none)]
    pub iv_percent: Option<f64>,
}

/// A multi-leg option strategy on one expiry.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct StrategySnapshot {
    pub as_of: SharedString,
    /// Display name, such as `Bull call spread`.
    pub name: SharedString,
    pub underlying: SharedString,
    pub currency: SharedString,
    pub spot: f64,
    /// Calendar days to the legs' expiry.
    pub days: u32,
    /// Units per contract (100 shares).
    pub multiplier: f64,
    /// Risk-free rate in percent.
    pub rate_percent: f64,
    /// Volatility in percent the chance of profit assumes (the at-the-money implied volatility).
    pub vol_percent: f64,
    pub legs: Vec<StrategyLeg>,
}
