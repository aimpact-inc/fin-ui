//! Text of the token supply views: the supply tiers and values, and the unlock schedule's rows.

use nsh_core::prelude::*;

use super::{amount_text, computed_percent_text, count_text, currency_text, percent_text};
use crate::base::Locale;
use crate::cards::labels::supply;
use crate::cards::spec::{EventType, KLineMarker, TokenSupplySnapshot};
use crate::core::layout::{
    LayoutError, SupplyInput, SupplyTier, next_unlock, supply_layout, unlock_shares,
    unlocking_within,
};
use crate::core::stats::Date;

/// Which tier of the supply a bar segment shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupplyTierKind {
    Circulating,
    Unlocking,
    Locked,
}

/// A tier as the bar and its legend show it.
#[derive(Debug, Clone, PartialEq)]
pub struct SupplyTierText {
    pub kind: SupplyTierKind,
    pub label: String,
    /// Tokens in the tier.
    pub amount: String,
    /// Its percent of the diluted supply; the blank mark when that is unknown.
    pub percent: String,
    /// The share of the bar it fills, in percent; `None` draws no segment.
    pub fill: Option<f64>,
}

/// The supply card's tiers, in bar order, and its figures: values in the quote asset, supplies in tokens. A missing
/// figure reads as nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct SupplyModel {
    pub tiers: Vec<SupplyTierText>,
    pub market_cap: Option<String>,
    pub fully_diluted_value: Option<String>,
    pub total: Option<String>,
    pub max: Option<String>,
}

fn date(iso: &str) -> Result<Date, LayoutError> {
    Date::from_iso(iso).map_err(|_| LayoutError::InvalidValue {
        field: "date",
        reason: "must be an ISO date",
    })
}

/// The tiers and figures of `snapshot`, unlocking counted over the `window_days` days after its date.
///
/// # Errors
/// The [`LayoutError`] of inconsistent tiers ([`supply_layout`]), a negative unlock or a date that does not parse.
pub fn supply_model(
    snapshot: &TokenSupplySnapshot,
    window_days: u16,
    locale: Locale,
) -> Result<SupplyModel, LayoutError> {
    let unlocking = match &snapshot.unlocks {
        Some(unlocks) => {
            let dated = unlocks
                .iter()
                .map(|u| Ok((date(&u.date)?, u.amount)))
                .collect::<Result<Vec<_>, LayoutError>>()?;
            Some(unlocking_within(
                date(&snapshot.as_of)?,
                u32::from(window_days),
                &dated,
            )?)
        }
        None => None,
    };
    let layout = supply_layout(SupplyInput {
        price: snapshot.price,
        circulating: snapshot.circulating,
        total: snapshot.total,
        max: snapshot.max,
        unlocking,
    })?;
    let words = supply(locale);
    let tokens = |value: f64| amount_text(Some(value), snapshot.decimals, locale);
    let value = |value: f64| currency_text(Some(value), locale);
    let window = window_days.to_string();
    let tiers = [
        (
            SupplyTierKind::Circulating,
            words.circulating.to_owned(),
            layout.circulating,
        ),
        (
            SupplyTierKind::Unlocking,
            (words.unlocking)(&window),
            layout.unlocking,
        ),
        (
            SupplyTierKind::Locked,
            words.locked.to_owned(),
            layout.locked,
        ),
    ]
    .into_iter()
    .filter_map(|(kind, label, tier)| {
        tier.map(|SupplyTier { amount, percent }| SupplyTierText {
            kind,
            label,
            amount: tokens(amount),
            percent: percent.map_or_else(
                || percent_text(None, locale),
                |p| computed_percent_text(p, locale),
            ),
            fill: percent,
        })
    })
    .collect();
    Ok(SupplyModel {
        tiers,
        market_cap: layout.market_cap.map(value),
        fully_diluted_value: layout.fully_diluted_value.map(value),
        total: snapshot.total.map(tokens),
        max: snapshot.max.map(tokens),
    })
}

/// An unlock's cells, in column order.
#[derive(Debug, Clone, PartialEq)]
pub struct UnlockRow {
    pub date: SharedString,
    pub recipient: SharedString,
    pub amount: String,
    /// Its percent of the circulating supply; the blank mark when circulating is unknown or zero.
    pub share: String,
}

/// The rows of `snapshot`'s unlock schedule, in its order; none when it has no schedule.
///
/// # Errors
/// The [`LayoutError`] of a negative or non-finite amount or circulating supply ([`unlock_shares`]).
pub fn unlock_rows(
    snapshot: &TokenSupplySnapshot,
    locale: Locale,
) -> Result<Vec<UnlockRow>, LayoutError> {
    let unlocks = snapshot.unlocks.as_deref().unwrap_or_default();
    let amounts: Vec<f64> = unlocks.iter().map(|u| u.amount).collect();
    let shares = unlock_shares(snapshot.circulating, &amounts)?;
    Ok(unlocks
        .iter()
        .zip(shares)
        .map(|(unlock, share)| UnlockRow {
            date: unlock.date.clone(),
            recipient: unlock.recipient.clone(),
            amount: amount_text(Some(unlock.amount), snapshot.decimals, locale),
            share: share.map_or_else(
                || percent_text(None, locale),
                |s| computed_percent_text(s, locale),
            ),
        })
        .collect())
}

/// The next unlock of `snapshot` as a K-line marker: a lock-up expiry on the first unlock date after its `as_of`
/// ([`next_unlock`]), labeled with every token released that day (`Unlock 92.65M ARB`). `None` without a schedule or
/// with nothing ahead.
///
/// # Errors
/// [`LayoutError::InvalidValue`] for a date that does not parse.
pub fn unlock_marker(
    snapshot: &TokenSupplySnapshot,
    locale: Locale,
) -> Result<Option<KLineMarker>, LayoutError> {
    let unlocks = snapshot.unlocks.as_deref().unwrap_or_default();
    let dates = unlocks
        .iter()
        .map(|u| date(&u.date))
        .collect::<Result<Vec<_>, _>>()?;
    let Some(next) = next_unlock(date(&snapshot.as_of)?, &dates) else {
        return Ok(None);
    };
    let day = &unlocks[next].date;
    let amount: f64 = unlocks
        .iter()
        .filter(|u| u.date == *day)
        .map(|u| u.amount)
        .sum();
    Ok(Some(KLineMarker {
        date: day.clone(),
        event: Some(EventType::Lockup),
        signal: None,
        risk: None,
        label: Some(
            format!(
                "{} {} {}",
                supply(locale).unlock,
                count_text(Some(amount), locale),
                snapshot.symbol
            )
            .into(),
        ),
    }))
}
