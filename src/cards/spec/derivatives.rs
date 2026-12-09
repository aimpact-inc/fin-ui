use nsh_core::prelude::*;

/// Which way a position faces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PositionSide {
    /// Gains when the price rises.
    #[default]
    Long,
    /// Gains when the price falls.
    Short,
}

/// An open derivatives position, as the venue reports it. Amounts (value, PNL, margin, funding) are in the
/// snapshot's settlement asset.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct OpenPosition {
    /// Market label, such as `BTC-PERP`.
    pub market: SharedString,
    /// Long or short. The only carrier of direction: `size` is a magnitude.
    pub side: PositionSide,
    /// Symbol of the asset the size counts, such as `BTC`.
    pub base_asset: SharedString,
    /// Size in the base asset, a magnitude (>= 0).
    pub size: f64,
    /// Decimal places the size is shown to, 0 to 100.
    pub size_decimals: u16,
    /// Significant digits the prices are shown to, 1 to 17.
    pub price_sig_digits: u16,
    /// Notional value at the mark price.
    pub position_value: f64,
    /// Average entry price.
    pub entry_price: f64,
    /// Mark price.
    pub mark_price: f64,
    /// Unrealized profit or loss, signed.
    pub unrealized_pnl: f64,
    /// Return on the position's margin in percent (`5.2` is 5.2%), as the venue computes it, when reported.
    #[prop(skip_none)]
    pub roe_percent: Option<f64>,
    /// Liquidation price, when the venue reports one.
    #[prop(skip_none)]
    pub liquidation_price: Option<f64>,
    /// Margin held for the position, when reported.
    #[prop(skip_none)]
    pub margin: Option<f64>,
    /// Funding accrued since the position opened, signed: positive received, negative paid. When reported.
    #[prop(skip_none)]
    pub funding: Option<f64>,
}

/// Open positions of one account.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PositionSnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// Symbol of the asset amounts settle in, such as `USDC`.
    pub settle_asset: SharedString,
    /// Decimal places settlement amounts are shown to, 0 to 100.
    pub settle_decimals: u16,
    /// Positions, in tool order.
    pub positions: Vec<OpenPosition>,
}

/// A derivatives account's margin state, in its settlement asset.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct MarginSummarySnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// Symbol of the asset amounts settle in, such as `USDC`.
    pub settle_asset: SharedString,
    /// Decimal places settlement amounts are shown to, 0 to 100.
    pub settle_decimals: u16,
    /// Account equity, unrealized PNL included.
    pub equity: f64,
    /// Unrealized profit or loss across positions, signed.
    pub unrealized_pnl: f64,
    /// Maintenance margin required by open positions.
    pub maintenance_margin: f64,
    /// Balance available to open positions or withdraw.
    pub available_balance: f64,
    /// Margin usage in percent (`42.5` is 42.5%), as the venue defines it.
    pub margin_usage_percent: f64,
}

/// One day's close of a derivatives account.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PerformancePoint {
    /// ISO date (`YYYY-MM-DD`): one point per day.
    pub date: SharedString,
    /// Account value, positive.
    pub account_value: f64,
    /// Cumulative profit or loss since the series start, signed.
    pub pnl: f64,
}

/// A derivatives account's daily value and PNL. The Host requires strictly ascending dates.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PerformanceSnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// Symbol of the asset amounts settle in, such as `USDC`.
    pub settle_asset: SharedString,
    /// Decimal places settlement amounts are shown to, 0 to 100.
    pub settle_decimals: u16,
    /// Daily points, oldest first.
    pub points: Vec<PerformancePoint>,
}

/// The curve a performance chart draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PerformanceMetric {
    /// Account value.
    #[default]
    #[prop(rename = "account_value")]
    AccountValue,
    /// Cumulative profit or loss.
    Pnl,
}

/// The trailing window a performance chart shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PerformancePeriod {
    /// The last 7 days.
    #[prop(rename = "7d")]
    Week,
    /// The last 30 days.
    #[prop(rename = "30d")]
    Month,
    /// The last 90 days.
    #[prop(rename = "90d")]
    Quarter,
    /// Every point.
    #[default]
    All,
}

impl PerformancePeriod {
    /// The days the window spans; `None` for every point.
    #[must_use]
    pub const fn days(self) -> Option<u32> {
        match self {
            Self::Week => Some(7),
            Self::Month => Some(30),
            Self::Quarter => Some(90),
            Self::All => None,
        }
    }
}
