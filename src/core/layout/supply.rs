//! Token supply: how a token's supply splits into circulating, unlocking within a window and locked, and what it is
//! worth at market and fully diluted.

use super::LayoutError;
use crate::core::stats::Date;

/// A token's reported supply and price. Every figure is optional; a missing one leaves the tiers that need it out.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SupplyInput {
    /// Price per token in the quote asset.
    pub price: Option<f64>,
    /// Tokens in circulation.
    pub circulating: Option<f64>,
    /// Tokens issued so far, circulating and locked.
    pub total: Option<f64>,
    /// Tokens that can ever exist; absent when supply is uncapped.
    pub max: Option<f64>,
    /// Locked tokens scheduled to unlock within the window ([`unlocking_within`]).
    pub unlocking: Option<f64>,
}

/// One tier of the supply: its amount and its percent of the diluted supply.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SupplyTier {
    /// Tokens in the tier.
    pub amount: f64,
    /// Percent (`43.5` is 43.5%) of the max supply, or of the total supply when uncapped; `None` when neither is
    /// known or it is zero.
    pub percent: Option<f64>,
}

/// The supply split into tiers, with the token's market and fully diluted value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SupplyLayout {
    /// Circulating tokens.
    pub circulating: Option<SupplyTier>,
    /// Locked tokens that unlock within the window.
    pub unlocking: Option<SupplyTier>,
    /// Issued tokens neither circulating nor unlocking within the window: total − circulating − unlocking.
    pub locked: Option<SupplyTier>,
    /// Price × circulating.
    pub market_cap: Option<f64>,
    /// Price × max supply, or × total supply when uncapped.
    pub fully_diluted_value: Option<f64>,
}

/// `value` when it is finite and not negative.
fn amount(value: Option<f64>, field: &'static str) -> Result<Option<f64>, LayoutError> {
    match value {
        Some(v) if !v.is_finite() => Err(LayoutError::NonFinite { field }),
        Some(v) if v < 0.0 => Err(LayoutError::InvalidValue {
            field,
            reason: "must not be negative",
        }),
        _ => Ok(value),
    }
}

/// Splits `input` into tiers over the diluted supply (max, or total when uncapped), the share the bar draws; the
/// track past the issued tiers is supply not yet issued.
///
/// # Errors
/// - [`LayoutError::NonFinite`] or [`LayoutError::InvalidValue`] for a negative or non-finite figure.
/// - [`LayoutError::InvalidValue`] for inconsistent tiers: circulating above total or max, total above max, or
///   more unlocking within the window than is locked. Inconsistent figures are rejected, never repaired.
pub fn supply_layout(input: SupplyInput) -> Result<SupplyLayout, LayoutError> {
    let price = amount(input.price, "price")?;
    let circulating = amount(input.circulating, "circulating")?;
    let total = amount(input.total, "total")?;
    let max = amount(input.max, "max")?;
    let unlocking = amount(input.unlocking, "unlocking")?;
    let above = |low: Option<f64>, high: Option<f64>| low.zip(high).is_some_and(|(l, h)| l > h);
    if above(circulating, total) || above(circulating, max) {
        return Err(LayoutError::InvalidValue {
            field: "circulating",
            reason: "exceeds total or max supply",
        });
    }
    if above(total, max) {
        return Err(LayoutError::InvalidValue {
            field: "total",
            reason: "exceeds max supply",
        });
    }
    let issued = total.or(max);
    if above(unlocking.map(|u| circulating.unwrap_or(0.0) + u), issued) {
        return Err(LayoutError::InvalidValue {
            field: "unlocking",
            reason: "exceeds locked supply",
        });
    }
    let diluted = max.or(total);
    let tier = |amount: f64| SupplyTier {
        amount,
        percent: diluted.filter(|d| *d > 0.0).map(|d| amount / d * 100.0),
    };
    // Checked above: circulating + unlocking <= total, so the difference is never negative.
    let locked = total
        .zip(circulating)
        .map(|(t, c)| t - (c + unlocking.unwrap_or(0.0)));
    Ok(SupplyLayout {
        circulating: circulating.map(tier),
        unlocking: unlocking.map(tier),
        locked: locked.map(tier),
        market_cap: price.zip(circulating).map(|(p, c)| p * c),
        fully_diluted_value: price.zip(diluted).map(|(p, d)| p * d),
    })
}

/// The tokens of `unlocks` (date, amount) that unlock after `as_of` and at most `days` days later.
///
/// # Errors
/// [`LayoutError::NonFinite`] or [`LayoutError::InvalidValue`] for a negative or non-finite amount, in or out of
/// the window.
pub fn unlocking_within(
    as_of: Date,
    days: u32,
    unlocks: &[(Date, f64)],
) -> Result<f64, LayoutError> {
    unlocks.iter().try_fold(0.0, |sum, &(date, value)| {
        amount(Some(value), "unlocks.amount")?;
        let ahead = as_of.days_until(date);
        Ok(if ahead > 0 && ahead <= i64::from(days) {
            sum + value
        } else {
            sum
        })
    })
}

/// The index of the first of `unlocks` (dates in schedule order) after `as_of`, the next unlock: the same "after"
/// [`unlocking_within`] counts from. `None` when every unlock is on or before `as_of`.
#[must_use]
pub fn next_unlock(as_of: Date, unlocks: &[Date]) -> Option<usize> {
    unlocks.iter().position(|&date| as_of.days_until(date) > 0)
}

/// Each unlock's percent of the circulating supply (`2.5` is 2.5%); `None` for every row when circulating is
/// unknown or zero.
///
/// # Errors
/// [`LayoutError::NonFinite`] or [`LayoutError::InvalidValue`] for a negative or non-finite amount or circulating
/// supply.
pub fn unlock_shares(
    circulating: Option<f64>,
    amounts: &[f64],
) -> Result<Vec<Option<f64>>, LayoutError> {
    let circulating = amount(circulating, "circulating")?.filter(|c| *c > 0.0);
    amounts
        .iter()
        .map(|&value| {
            amount(Some(value), "unlocks.amount")?;
            Ok(circulating.map(|c| value / c * 100.0))
        })
        .collect()
}
