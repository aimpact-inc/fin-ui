//! Pure `f64` chart layout geometry shared by financial visualizations.
//!
//! All computations in this module are pure geometry with no NSH or rendering
//! dependencies. Degenerate or invalid inputs (non-finite numbers, empty
//! collections, zero totals, negative values where invalid, or cyclic graphs)
//! return [`LayoutError`] rather than panicking or producing `NaN`.

use std::fmt;

pub mod bonds;
pub mod columns;
pub mod derivatives;
pub mod donut;
pub mod heatmap;
pub mod ledger;
pub mod radar;
pub mod sankey;
pub mod scale;
pub mod supply;
pub mod treemap;
pub mod valuation_band;
pub mod waterfall;

pub use bonds::{
    AxisRange, BpsBand, DEFAULT_BPS_THRESHOLD, DualAxisBounds, RankBar, StackedBarLineLayout,
    StackedColumn, StackedSegment, bps_band, downsample_indices, dual_axis_bounds, padded_range,
    project_right_to_left, rank_bars, stacked_bar_line_layout,
};
pub use columns::{ColumnFloors, TableFit, two_lines};
pub use derivatives::{
    DrawdownInterval, MarginLevel, MarginThresholds, drawdown_interval, margin_level, period_start,
};
pub use donut::{DonutConfig, DonutSlice, donut_layout};
pub use heatmap::{
    HEAT_LEVELS, HeatGrid, HeatInk, HeatScale, HeatShade, HeatSide, Rgb, RowExtremes, VenueFunding,
    blend, contrast_ratio, correlation_grid, funding_grid, ink_on, relative_luminance,
    row_extremes, row_spread,
};
pub use ledger::{LedgerWidth, figures_per_line, ledger_widths, text_em};
pub use radar::{RadarConfig, RadarLayout, RadarSpoke, radar_axis_maxima, radar_layout};
pub use sankey::{
    SankeyConfig, SankeyLayout, SankeyLink, SankeyLinkInput, SankeyNode, sankey_layout,
};
pub use scale::{
    LinearScale, LogScale, NiceTicks, Scale, nice_linear_ticks, nice_log_ticks, nice_number,
};
pub use supply::{
    SupplyInput, SupplyLayout, SupplyTier, next_unlock, supply_layout, unlock_shares,
    unlocking_within,
};
pub use treemap::{TreemapRect, squarify};
pub use valuation_band::{EpsPoint, ValuationBandLayout, ValuationBandLine, valuation_bands};
pub use waterfall::{
    WaterfallBar, WaterfallBarKind, WaterfallLayout, WaterfallStep, waterfall_from_deltas,
    waterfall_layout,
};

/// A 2D point in `f64` coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    /// Creates a new 2D point.
    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

/// An axis-aligned rectangle in `f64` coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    /// Creates a new axis-aligned rectangle.
    #[must_use]
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Right edge `x + width`.
    #[must_use]
    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    /// Bottom edge `y + height`.
    #[must_use]
    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }

    /// Area `width * height`.
    #[must_use]
    pub fn area(&self) -> f64 {
        self.width * self.height
    }

    /// Center point `(x + width / 2, y + height / 2)`.
    #[must_use]
    pub fn center(&self) -> Point {
        Point::new(self.x + self.width * 0.5, self.y + self.height * 0.5)
    }
}

/// A 2D cubic Bézier curve defined by control points `p0`, `p1`, `p2`, `p3`.
///
/// Follows the standard Bernstein polynomial definition:
/// `B(t) = (1 - t)^3 p0 + 3 (1 - t)^2 t p1 + 3 (1 - t) t^2 p2 + t^3 p3`
/// for `t in [0, 1]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicBezier {
    pub p0: Point,
    pub p1: Point,
    pub p2: Point,
    pub p3: Point,
}

impl CubicBezier {
    /// Creates a new cubic Bézier curve from its four control points.
    #[must_use]
    pub const fn new(p0: Point, p1: Point, p2: Point, p3: Point) -> Self {
        Self { p0, p1, p2, p3 }
    }

    /// Evaluates the curve at parameter `t`.
    #[must_use]
    pub fn eval(&self, t: f64) -> Point {
        let u = 1.0 - t;
        let u2 = u * u;
        let t2 = t * t;
        let b0 = u2 * u;
        let b1 = 3.0 * u2 * t;
        let b2 = 3.0 * u * t2;
        let b3 = t2 * t;
        Point::new(
            b0 * self.p0.x + b1 * self.p1.x + b2 * self.p2.x + b3 * self.p3.x,
            b0 * self.p0.y + b1 * self.p1.y + b2 * self.p2.y + b3 * self.p3.y,
        )
    }
}

/// Error returned when a chart layout receives invalid or degenerate input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutError {
    /// A numeric parameter or computed quantity was `NaN` or infinite.
    NonFinite { field: &'static str },
    /// A required input collection was empty.
    EmptyInput { field: &'static str },
    /// A parameter violated a positivity, range, ordering, or geometric constraint.
    InvalidValue {
        field: &'static str,
        reason: &'static str,
    },
    /// The sum of weights or flow values was zero, making proportional layout undefined.
    ZeroTotal { field: &'static str },
    /// A domain or range had identical endpoints where a non-zero span is required.
    DegenerateSpan { field: &'static str },
    /// A graph topology was invalid (out-of-bounds node, self-loop, or cycle).
    InvalidGraph { reason: &'static str },
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFinite { field } => write!(f, "{field} must be finite"),
            Self::EmptyInput { field } => write!(f, "{field} must not be empty"),
            Self::InvalidValue { field, reason } => write!(f, "invalid {field}: {reason}"),
            Self::ZeroTotal { field } => write!(f, "total of {field} must be positive"),
            Self::DegenerateSpan { field } => write!(f, "{field} must have a non-zero span"),
            Self::InvalidGraph { reason } => write!(f, "invalid graph: {reason}"),
        }
    }
}

impl std::error::Error for LayoutError {}

pub(crate) fn normalize_zero(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

pub(crate) fn require_finite(v: f64, field: &'static str) -> Result<f64, LayoutError> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(LayoutError::NonFinite { field })
    }
}

pub(crate) fn validate_positive_rect(rect: Rect, field: &'static str) -> Result<(), LayoutError> {
    require_finite(rect.x, field)?;
    require_finite(rect.y, field)?;
    require_finite(rect.width, field)?;
    require_finite(rect.height, field)?;
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return Err(LayoutError::InvalidValue {
            field,
            reason: "width and height must be positive",
        });
    }
    if !(rect.x + rect.width).is_finite()
        || !(rect.y + rect.height).is_finite()
        || !(rect.width * rect.height).is_finite()
    {
        return Err(LayoutError::NonFinite { field });
    }
    Ok(())
}
