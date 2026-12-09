//! Text of the derivatives views: position rows, the margin summary and the performance curve.

use nsh_core::prelude::*;

use crate::base::Locale;
use crate::cards::labels::derivatives;
use crate::cards::spec::{
    MarginSummarySnapshot, OpenPosition, PerformanceMetric, PerformancePeriod, PerformanceSnapshot,
    PositionSide,
};
use crate::core::format::{
    ChangeUnit, Delta, Direction, Figure, Measure, format_change, format_figure,
    format_percent_change_in,
};
use crate::core::layout::{
    DrawdownInterval, MarginLevel, MarginThresholds, drawdown_interval, margin_level, period_start,
};
use crate::core::stats::Date;

/// The direction a side takes the color of: a long a rise's, a short a fall's.
#[must_use]
pub const fn side_direction(side: PositionSide) -> Direction {
    match side {
        PositionSide::Long => Direction::Up,
        PositionSide::Short => Direction::Down,
    }
}

/// A price to `sig_digits` significant digits, which the Host keeps in 1–17.
#[must_use]
pub fn crypto_price_text(value: Option<f64>, sig_digits: u16, locale: Locale) -> String {
    let sig_digits = u8::try_from(sig_digits).expect("Host-validated price digits");
    format_figure(
        Figure::new(Measure::Price { sig_digits }, value),
        locale.format(),
    )
}

/// The measure of a settlement or base asset amount to `decimals` places, which the Host keeps in 0–100.
fn quantity(decimals: u16) -> Measure {
    Measure::Quantity {
        decimals: u8::try_from(decimals).expect("Host-validated quantity decimals"),
    }
}

/// A maximum drawdown, a fraction of the peak (`-0.1642`), as a percent to two places (`-16.42%`): the fraction
/// comes from computed account values, so it carries every binary digit `Measure::Percent` would print. A drawdown
/// under 0.01% stays unrounded so it reads `<0.01%`, not 0%.
#[must_use]
pub fn drawdown_text(fraction: f64, locale: Locale) -> String {
    let percent = fraction * 100.0;
    let shown = if percent.abs() < 0.01 {
        percent
    } else {
        (percent * 100.0).round() / 100.0
    };
    super::percent_text(Some(shown), locale)
}

/// An amount of an asset to `decimals` places.
#[must_use]
pub fn amount_text(value: Option<f64>, decimals: u16, locale: Locale) -> String {
    format_figure(Figure::new(quantity(decimals), value), locale.format())
}

/// A signed amount of an asset as a change (`▲ +12.5`), its direction from its sign.
#[must_use]
pub fn signed_amount(value: Option<f64>, decimals: u16, locale: Locale) -> Delta {
    format_change(quantity(decimals), value, ChangeUnit::Abs, locale.format())
}

/// A position's cells, in column order. A field the venue did not report reads as nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct PositionRow {
    pub market: SharedString,
    pub side: &'static str,
    pub side_direction: Direction,
    /// Size and base asset (`1.25 BTC`).
    pub size: String,
    pub position_value: String,
    pub entry_price: String,
    pub mark_price: String,
    pub pnl: Delta,
    pub roe: Delta,
    pub liquidation_price: String,
    pub margin: String,
    pub funding: Delta,
}

/// The cells of `position`, its amounts to `settle_decimals` places.
#[must_use]
pub fn position_row(position: &OpenPosition, settle_decimals: u16, locale: Locale) -> PositionRow {
    let price = |value| crypto_price_text(value, position.price_sig_digits, locale);
    PositionRow {
        market: position.market.clone(),
        side: derivatives(locale).side(position.side),
        side_direction: side_direction(position.side),
        size: format!(
            "{} {}",
            amount_text(Some(position.size), position.size_decimals, locale),
            position.base_asset
        ),
        position_value: amount_text(Some(position.position_value), settle_decimals, locale),
        entry_price: price(Some(position.entry_price)),
        mark_price: price(Some(position.mark_price)),
        pnl: signed_amount(Some(position.unrealized_pnl), settle_decimals, locale),
        roe: format_percent_change_in(position.roe_percent, locale.format()),
        liquidation_price: price(position.liquidation_price),
        margin: amount_text(position.margin, settle_decimals, locale),
        funding: signed_amount(position.funding, settle_decimals, locale),
    }
}

/// The margin summary's figures and how close its usage is to liquidation.
#[derive(Debug, Clone, PartialEq)]
pub struct MarginSummaryModel {
    pub equity: String,
    pub unrealized_pnl: Delta,
    pub maintenance_margin: String,
    pub available_balance: String,
    pub margin_usage: String,
    pub level: MarginLevel,
}

/// The figures of `snapshot`, its usage leveled against `thresholds`.
#[must_use]
pub fn margin_summary_model(
    snapshot: &MarginSummarySnapshot,
    thresholds: MarginThresholds,
    locale: Locale,
) -> MarginSummaryModel {
    let amount = |value| amount_text(Some(value), snapshot.settle_decimals, locale);
    MarginSummaryModel {
        equity: amount(snapshot.equity),
        unrealized_pnl: signed_amount(
            Some(snapshot.unrealized_pnl),
            snapshot.settle_decimals,
            locale,
        ),
        maintenance_margin: amount(snapshot.maintenance_margin),
        available_balance: amount(snapshot.available_balance),
        margin_usage: super::percent_text(Some(snapshot.margin_usage_percent), locale),
        level: margin_level(snapshot.margin_usage_percent, thresholds),
    }
}

/// The curve a performance chart draws for one metric and period.
#[derive(Debug, Clone, PartialEq)]
pub struct PerformanceModel {
    /// The dates in the period.
    pub dates: Vec<SharedString>,
    /// The metric's values on those dates.
    pub values: Vec<f64>,
    /// The account value's maximum drawdown in the period, its rows indexing `values`.
    pub drawdown: Option<DrawdownInterval>,
}

/// The points of `snapshot` in `period`, with `metric`'s values. The drawdown is always the account value's:
/// PNL is not a wealth series, so a PNL curve shades the same days. A date that does not parse leaves no
/// points: the period cannot be placed.
#[must_use]
pub fn performance_model(
    snapshot: &PerformanceSnapshot,
    metric: PerformanceMetric,
    period: PerformancePeriod,
) -> PerformanceModel {
    let dates: Result<Vec<Date>, _> = snapshot
        .points
        .iter()
        .map(|p| Date::from_iso(&p.date))
        .collect();
    let Ok(dates) = dates else {
        return PerformanceModel {
            dates: Vec::new(),
            values: Vec::new(),
            drawdown: None,
        };
    };
    let start = period_start(&dates, period.days());
    let points = &snapshot.points[start..];
    let account_values: Vec<f64> = points.iter().map(|p| p.account_value).collect();
    let drawdown = drawdown_interval(&dates[start..], &account_values)
        .ok()
        .flatten();
    PerformanceModel {
        dates: points.iter().map(|p| p.date.clone()).collect(),
        values: points
            .iter()
            .map(|p| match metric {
                PerformanceMetric::AccountValue => p.account_value,
                PerformanceMetric::Pnl => p.pnl,
            })
            .collect(),
        drawdown,
    }
}
