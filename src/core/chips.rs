//! Cost-basis (chip) distribution: how holdings spread over the prices they were bought at, the share of them in
//! profit at the current price, and their average cost.
//!
//! [`Chips::new`] checks the levels first and rejects a distribution it cannot read honestly with a [`ChipError`]: it
//! never reorders levels, drops one, or fills in a missing share.

use std::fmt;

/// A price level of the distribution: a cost price and the holdings bought at it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CostLevel {
    /// The cost price.
    pub price: f64,
    /// The holdings at the price, in any unit shared by every level (a percent, a share count).
    pub share: f64,
}

/// Why a distribution cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipError {
    /// There are no levels.
    Empty,
    /// The current price is NaN, infinite, zero or negative.
    InvalidPrice,
    /// A level's price or share is NaN or infinite.
    NonFinite { index: usize },
    /// A level's price is zero or negative, or its share is negative.
    OutOfRange { index: usize },
    /// A level's price is not above the one before it. A repeated price counts.
    Unsorted { index: usize },
    /// Every share is zero: nothing is held.
    NoHoldings,
}

impl fmt::Display for ChipError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "the distribution has no levels"),
            Self::InvalidPrice => write!(f, "the current price is not finite and positive"),
            Self::NonFinite { index } => write!(f, "level {index} is not finite"),
            Self::OutOfRange { index } => {
                write!(
                    f,
                    "level {index} has a non-positive price or a negative share"
                )
            }
            Self::Unsorted { index } => write!(f, "level {index} is not above the one before"),
            Self::NoHoldings => write!(f, "every share is zero"),
        }
    }
}

impl std::error::Error for ChipError {}

/// A checked distribution, each level's share as a fraction of the holdings.
#[derive(Debug, Clone, PartialEq)]
pub struct Chips {
    /// The levels in ascending price, each share a fraction (`0..=1`) of the whole; the fractions sum to 1.
    pub levels: Vec<CostLevel>,
    /// The current price.
    pub price: f64,
    /// The fraction of the holdings bought below the current price (`0..=1`). A level at the current price exactly
    /// breaks even and is not counted.
    pub profitable: f64,
    /// The holdings' average cost: `Σ price × share / Σ share`.
    pub average_cost: f64,
    /// The largest level's fraction, which a bar scales to.
    pub max_share: f64,
}

impl Chips {
    /// Checks `levels` (ascending price) and the current `price`, and weighs each level by its share of the
    /// holdings. The shares need not sum to 100: each counts against their total. A current price outside the
    /// levels is valid and gives no holdings, or all of them, in profit.
    ///
    /// # Errors
    /// [`ChipError::Empty`] with no levels; [`ChipError::InvalidPrice`] for a current price that is not finite and
    /// positive; [`ChipError::NonFinite`], [`ChipError::OutOfRange`] or [`ChipError::Unsorted`] for the first bad
    /// level; [`ChipError::NoHoldings`] when every share is zero.
    pub fn new(levels: &[CostLevel], price: f64) -> Result<Self, ChipError> {
        if levels.is_empty() {
            return Err(ChipError::Empty);
        }
        if !(price.is_finite() && price > 0.0) {
            return Err(ChipError::InvalidPrice);
        }
        for (index, level) in levels.iter().enumerate() {
            if !(level.price.is_finite() && level.share.is_finite()) {
                return Err(ChipError::NonFinite { index });
            }
            if level.price <= 0.0 || level.share < 0.0 {
                return Err(ChipError::OutOfRange { index });
            }
            if index > 0 && level.price <= levels[index - 1].price {
                return Err(ChipError::Unsorted { index });
            }
        }
        let total: f64 = levels.iter().map(|l| l.share).sum();
        if total <= 0.0 {
            return Err(ChipError::NoHoldings);
        }
        let levels: Vec<CostLevel> = levels
            .iter()
            .map(|l| CostLevel {
                price: l.price,
                share: l.share / total,
            })
            .collect();
        let profitable = levels
            .iter()
            .filter(|l| l.price < price)
            .map(|l| l.share)
            .sum();
        let average_cost = levels.iter().map(|l| l.price * l.share).sum();
        let max_share = levels.iter().map(|l| l.share).fold(0.0, f64::max);
        Ok(Self {
            levels,
            price,
            profitable,
            average_cost,
            max_share,
        })
    }

    /// The price range a plot of the distribution spans: the levels and the current price, half a level's average
    /// step beyond each end, or 1% of the price for a single level.
    pub fn domain(&self) -> (f64, f64) {
        let (first, last) = (
            self.levels[0].price,
            self.levels[self.levels.len() - 1].price,
        );
        let half = if self.levels.len() > 1 {
            (last - first) / (self.levels.len() - 1) as f64 / 2.0
        } else {
            first * 0.01
        };
        (first.min(self.price) - half, last.max(self.price) + half)
    }

    /// Each level's band, in price units: twice its distance to the nearer of the midpoints to its neighbors or the
    /// edge of `domain`. Bands centered on their prices never overlap and stay inside `domain`, however unevenly the
    /// levels are spaced and wherever the current price is.
    pub fn bands(&self) -> Vec<f64> {
        let (low, high) = self.domain();
        let prices: Vec<f64> = self.levels.iter().map(|l| l.price).collect();
        let last = prices.len() - 1;
        (0..=last)
            .map(|i| {
                let below = if i == 0 {
                    prices[0] - low
                } else {
                    (prices[i] - prices[i - 1]) / 2.0
                };
                let above = if i == last {
                    high - prices[last]
                } else {
                    (prices[i + 1] - prices[i]) / 2.0
                };
                2.0 * below.min(above)
            })
            .collect()
    }
}
