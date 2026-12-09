//! Order-book depth: the cumulative size of each side, the mid price and spread, the fill summary of a level, and
//! the price bands of estimated liquidations inside a visible price range.
//!
//! Every function checks the book first and rejects a book it cannot read honestly with a [`BookError`]: it never
//! reorders levels, drops one, or fills in a missing side's prices.

use std::fmt;

/// A price level: a price and the size resting at it, in the base asset.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Level {
    /// Price in the quote asset.
    pub price: f64,
    /// Size in the base asset.
    pub quantity: f64,
}

/// A side of the book.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Buy orders, best (highest price) first.
    Bid,
    /// Sell orders, best (lowest price) first.
    Ask,
}

/// Why a book cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookError {
    /// Neither side has a level.
    Empty,
    /// A level's price or size is NaN or infinite.
    NonFinite { side: Side, index: usize },
    /// A level's price or size is zero or negative.
    NonPositive { side: Side, index: usize },
    /// A level is not strictly worse than the one before it: a bid at or above the previous bid, an ask at or below
    /// the previous ask. A repeated price counts.
    Unsorted { side: Side, index: usize },
    /// The best bid is at or above the best ask (a crossed or locked book).
    Crossed,
    /// A liquidation band's bounds are not finite with `low < high`, or its size is not finite and non-negative.
    InvalidBand { index: usize },
}

impl fmt::Display for BookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "the book has no levels"),
            Self::NonFinite { side, index } => write!(f, "{side:?} level {index} is not finite"),
            Self::NonPositive { side, index } => {
                write!(f, "{side:?} level {index} is not positive")
            }
            Self::Unsorted { side, index } => {
                write!(f, "{side:?} level {index} is not worse than the one before")
            }
            Self::Crossed => write!(f, "the best bid is at or above the best ask"),
            Self::InvalidBand { index } => write!(f, "liquidation band {index} is invalid"),
        }
    }
}

impl std::error::Error for BookError {}

/// A level with the size of every level up to it on its side, best first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DepthLevel {
    /// Price in the quote asset.
    pub price: f64,
    /// Size at this level, in the base asset.
    pub quantity: f64,
    /// Size from the best level through this one, in the base asset.
    pub cum_base: f64,
    /// Value from the best level through this one (`Σ price × size`), in the quote asset.
    pub cum_quote: f64,
}

impl DepthLevel {
    /// The average price a market order that fills every level through this one pays: `cum_quote / cum_base`.
    #[must_use]
    pub fn average_price(&self) -> f64 {
        self.cum_quote / self.cum_base
    }
}

/// What filling a side through one of its levels comes to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowSummary {
    /// The side of the level.
    pub side: Side,
    /// The level's price.
    pub price: f64,
    /// `(price - mid) / mid`, negative for a bid; `None` when one side is empty and the book has no mid.
    pub distance: Option<f64>,
    /// The average fill price through the level.
    pub average_price: f64,
    /// The size through the level, in the base asset.
    pub cum_base: f64,
    /// The value through the level, in the quote asset.
    pub cum_quote: f64,
}

/// A checked book with each side's cumulative depth.
#[derive(Debug, Clone, PartialEq)]
pub struct Depth {
    /// Bids, best (highest) first.
    pub bids: Vec<DepthLevel>,
    /// Asks, best (lowest) first.
    pub asks: Vec<DepthLevel>,
}

impl Depth {
    /// Checks `bids` (best first, descending) and `asks` (best first, ascending) and sums each side from its best
    /// level outward. One side may be empty; then the book has no mid or spread.
    ///
    /// # Errors
    /// [`BookError::Empty`] when both sides are empty; [`BookError::NonFinite`], [`BookError::NonPositive`] or
    /// [`BookError::Unsorted`] for the first bad level of a side, bids checked first; [`BookError::Crossed`] when the
    /// best bid is at or above the best ask.
    pub fn new(bids: &[Level], asks: &[Level]) -> Result<Self, BookError> {
        if bids.is_empty() && asks.is_empty() {
            return Err(BookError::Empty);
        }
        let bids = accumulate(Side::Bid, bids)?;
        let asks = accumulate(Side::Ask, asks)?;
        if let (Some(bid), Some(ask)) = (bids.first(), asks.first())
            && bid.price >= ask.price
        {
            return Err(BookError::Crossed);
        }
        Ok(Self { bids, asks })
    }

    /// The levels of `side`, best first.
    #[must_use]
    pub fn side(&self, side: Side) -> &[DepthLevel] {
        match side {
            Side::Bid => &self.bids,
            Side::Ask => &self.asks,
        }
    }

    /// The midpoint of the best bid and the best ask; `None` when a side is empty.
    #[must_use]
    pub fn mid(&self) -> Option<f64> {
        let (bid, ask) = self.best()?;
        Some(bid.midpoint(ask))
    }

    /// The best ask minus the best bid; `None` when a side is empty.
    #[must_use]
    pub fn spread(&self) -> Option<f64> {
        let (bid, ask) = self.best()?;
        Some(ask - bid)
    }

    /// The largest cumulative size of either side, in the base asset.
    #[must_use]
    pub fn max_cum_base(&self) -> f64 {
        self.max_cum_base_within(usize::MAX)
    }

    /// The size of `side` from its best level through its `shown` nearest, in the base asset; `None` when the side
    /// is empty or `shown` is zero.
    #[must_use]
    pub fn cum_base_within(&self, side: Side, shown: usize) -> Option<f64> {
        let levels = self.side(side);
        Some(levels[levels.len().min(shown).checked_sub(1)?].cum_base)
    }

    /// The larger of the two sides' sizes through their `shown` nearest levels, in the base asset; `0` when neither
    /// has a level shown.
    #[must_use]
    pub fn max_cum_base_within(&self, shown: usize) -> f64 {
        [Side::Bid, Side::Ask]
            .into_iter()
            .filter_map(|side| self.cum_base_within(side, shown))
            .fold(0.0, f64::max)
    }

    /// The rows of a price ladder, top to bottom, at most `shown` a side: the asks from the farthest shown in to the
    /// best, then the bids from the best out, each with its side and its index on that side.
    #[must_use]
    pub fn ladder(&self, shown: usize) -> Vec<(Side, usize)> {
        let asks = (0..self.asks.len().min(shown))
            .rev()
            .map(|i| (Side::Ask, i));
        let bids = (0..self.bids.len().min(shown)).map(|i| (Side::Bid, i));
        asks.chain(bids).collect()
    }

    /// The fill summary of the level `index` of `side` (`0` is the best); `None` past the side's levels.
    #[must_use]
    pub fn summary(&self, side: Side, index: usize) -> Option<RowSummary> {
        let level = self.side(side).get(index)?;
        Some(RowSummary {
            side,
            price: level.price,
            distance: self.mid().map(|mid| (level.price - mid) / mid),
            average_price: level.average_price(),
            cum_base: level.cum_base,
            cum_quote: level.cum_quote,
        })
    }

    /// The outline of `side`'s depth as `(price, cumulative size)` vertices in ascending price, each step drawn as
    /// two vertices at the same price so straight segments between them trace it. Selling into the bids down to a
    /// price fills every bid at or above it, so the bid outline steps down at each bid going up; buying the asks up
    /// to a price fills every ask at or below it, so the ask outline steps up at each ask.
    #[must_use]
    pub fn outline(&self, side: Side) -> Vec<(f64, f64)> {
        let levels = self.side(side);
        let mut points = Vec::with_capacity(levels.len() * 2);
        match side {
            Side::Bid => {
                for (i, level) in levels.iter().enumerate().rev() {
                    points.push((level.price, level.cum_base));
                    if let Some(inner) = i.checked_sub(1).map(|j| levels[j]) {
                        points.push((level.price, inner.cum_base));
                    }
                }
            }
            Side::Ask => {
                for (i, level) in levels.iter().enumerate() {
                    if let Some(inner) = i.checked_sub(1).map(|j| levels[j]) {
                        points.push((level.price, inner.cum_base));
                    }
                    points.push((level.price, level.cum_base));
                }
            }
        }
        points
    }

    /// Every level in ascending price: the bids from the worst to the best, then the asks from the best to the
    /// worst, each with its side and its index on that side.
    #[must_use]
    pub fn ascending(&self) -> Vec<(Side, usize, f64)> {
        let bids = (0..self.bids.len())
            .rev()
            .map(|i| (Side::Bid, i, self.bids[i].price));
        let asks = (0..self.asks.len()).map(|i| (Side::Ask, i, self.asks[i].price));
        bids.chain(asks).collect()
    }

    fn best(&self) -> Option<(f64, f64)> {
        Some((self.bids.first()?.price, self.asks.first()?.price))
    }
}

fn accumulate(side: Side, levels: &[Level]) -> Result<Vec<DepthLevel>, BookError> {
    let mut out: Vec<DepthLevel> = Vec::with_capacity(levels.len());
    for (index, level) in levels.iter().enumerate() {
        if !(level.price.is_finite() && level.quantity.is_finite()) {
            return Err(BookError::NonFinite { side, index });
        }
        if level.price <= 0.0 || level.quantity <= 0.0 {
            return Err(BookError::NonPositive { side, index });
        }
        let (cum_base, cum_quote) = match out.last() {
            Some(prev) => {
                let worse = match side {
                    Side::Bid => level.price < prev.price,
                    Side::Ask => level.price > prev.price,
                };
                if !worse {
                    return Err(BookError::Unsorted { side, index });
                }
                (prev.cum_base, prev.cum_quote)
            }
            None => (0.0, 0.0),
        };
        out.push(DepthLevel {
            price: level.price,
            quantity: level.quantity,
            cum_base: cum_base + level.quantity,
            cum_quote: cum_quote + level.price * level.quantity,
        });
    }
    Ok(out)
}

/// A price range where positions are estimated to be liquidated, and their estimated size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PriceBand {
    /// Lower price bound.
    pub low: f64,
    /// Upper price bound.
    pub high: f64,
    /// Estimated size liquidated inside the range.
    pub size: f64,
}

/// A liquidation band as drawn inside a visible price range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisibleBand {
    /// Index of the band in the input.
    pub index: usize,
    /// Lower bound, raised to the range's low when it lies below it.
    pub low: f64,
    /// Upper bound, lowered to the range's high when it lies above it.
    pub high: f64,
    /// The band's estimated size.
    pub size: f64,
    /// The size over the largest size of every band, visible or not (`0..=1`; `0` when every size is zero), so a
    /// band's intensity stays the same while the range moves.
    pub weight: f64,
}

/// The bands that overlap the price range `low..=high`, clipped to it, in input order. No bands, or none inside
/// the range, gives none.
///
/// # Errors
/// [`BookError::InvalidBand`] for the first band whose bounds are not finite with `low < high` or whose size is not
/// finite and non-negative.
pub fn visible_bands(
    bands: &[PriceBand],
    low: f64,
    high: f64,
) -> Result<Vec<VisibleBand>, BookError> {
    if let Some(index) = bands.iter().position(|b| {
        !(b.low.is_finite() && b.high.is_finite() && b.low < b.high)
            || !(b.size.is_finite() && b.size >= 0.0)
    }) {
        return Err(BookError::InvalidBand { index });
    }
    let largest = bands.iter().map(|b| b.size).fold(0.0, f64::max);
    Ok(bands
        .iter()
        .enumerate()
        .filter(|(_, b)| b.high > low && b.low < high)
        .map(|(index, b)| VisibleBand {
            index,
            low: b.low.max(low),
            high: b.high.min(high),
            size: b.size,
            weight: if largest > 0.0 { b.size / largest } else { 0.0 },
        })
        .collect())
}
