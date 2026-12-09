//! Text of the chip distribution: the checked distribution and its profitable share and average cost.

use super::{computed_percent_text, crypto_price_text};
use crate::base::Locale;
use crate::cards::spec::ChipDistributionSnapshot;
use crate::core::chips::{ChipError, Chips, CostLevel};

/// A distribution as the chart draws it, with its figures written out.
#[derive(Debug, Clone, PartialEq)]
pub struct ChipModel {
    /// The checked distribution.
    pub chips: Chips,
    /// The share of the holdings in profit (`62.40%`).
    pub profitable: String,
    /// The average cost, to the snapshot's significant digits (`9.84`).
    pub average_cost: String,
    /// The current price.
    pub price: String,
}

/// The checked distribution of `snapshot` and its figures.
///
/// # Errors
/// The [`ChipError`] of no levels, a level or current price not finite and in range, levels out of order, or levels
/// that are all zero.
pub fn chip_model(
    snapshot: &ChipDistributionSnapshot,
    locale: Locale,
) -> Result<ChipModel, ChipError> {
    let levels: Vec<CostLevel> = snapshot
        .levels
        .iter()
        .map(|l| CostLevel {
            price: l.price,
            share: l.percent,
        })
        .collect();
    let chips = Chips::new(&levels, snapshot.price)?;
    Ok(ChipModel {
        profitable: computed_percent_text(chips.profitable * 100.0, locale),
        average_cost: crypto_price_text(Some(chips.average_cost), snapshot.price_digits, locale),
        price: crypto_price_text(Some(chips.price), snapshot.price_digits, locale),
        chips,
    })
}
