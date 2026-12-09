//! The regime quadrant: assets placed by open-interest change (x) and price change (y) on axes symmetric around zero,
//! sized by open interest.
//!
//! With y pointing up, the four quadrants read long build-up (top right), short covering (top left), short build-up
//! (bottom right) and long liquidation (bottom left).

use super::{DeadZone, Regime, regime};
use crate::core::layout::{
    LayoutError, Point, Rect, nice_linear_ticks, require_finite, validate_positive_rect,
};

/// One asset: its changes and its open interest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadrantInput {
    /// Open-interest change, on the x axis.
    pub open_interest_change: f64,
    /// Price change, on the y axis.
    pub price_change: f64,
    /// Open interest, at least 0: the point's area.
    pub open_interest: f64,
}

/// Where and how large the quadrant draws.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadrantConfig {
    /// The plot area.
    pub rect: Rect,
    /// The radius of the largest open interest.
    pub max_radius: f64,
    /// The least radius, so that a small open interest stays visible.
    pub min_radius: f64,
    /// About how many ticks each axis has, at least 2.
    pub target_ticks: usize,
    /// The changes too small to place an asset in a regime.
    pub dead_zone: DeadZone,
}

/// A placed asset.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadrantPoint {
    /// The point's center in the plot.
    pub center: Point,
    /// Its radius: `max_radius × √(open interest / largest open interest)`, at least `min_radius`.
    pub radius: f64,
    /// Its regime; `None` within the dead zone.
    pub regime: Option<Regime>,
}

/// The quadrant's axes and points.
#[derive(Debug, Clone, PartialEq)]
pub struct QuadrantLayout {
    rect: Rect,
    /// The x axis spans `[-x_extent, x_extent]`: a nice number at or above the largest open-interest change.
    pub x_extent: f64,
    /// The y axis spans `[-y_extent, y_extent]`: a nice number at or above the largest price change.
    pub y_extent: f64,
    /// The x axis ticks, from `-x_extent` to `x_extent`.
    pub x_ticks: Vec<f64>,
    /// The y axis ticks, from `-y_extent` to `y_extent`.
    pub y_ticks: Vec<f64>,
    /// The assets, in input order.
    pub points: Vec<QuadrantPoint>,
}

impl QuadrantLayout {
    /// The horizontal position of an open-interest change.
    ///
    /// Both positions divide halves, so an extent above `f64::MAX / 2` does not overflow.
    #[must_use]
    pub fn x_at(&self, change: f64) -> f64 {
        self.rect.x + (change / 2.0 + self.x_extent / 2.0) / self.x_extent * self.rect.width
    }

    /// The vertical position of a price change; a rise is above the middle.
    #[must_use]
    pub fn y_at(&self, change: f64) -> f64 {
        self.rect.y + (self.y_extent / 2.0 - change / 2.0) / self.y_extent * self.rect.height
    }

    /// Where both changes are zero.
    #[must_use]
    pub fn origin(&self) -> Point {
        Point::new(self.x_at(0.0), self.y_at(0.0))
    }
}

/// A symmetric nice axis over `[-largest, largest]`; one unit each way when every value is zero.
fn symmetric_axis(largest: f64, target_ticks: usize) -> Result<(f64, Vec<f64>), LayoutError> {
    let reach = if largest > 0.0 { largest } else { 1.0 };
    let nice = nice_linear_ticks(-reach, reach, target_ticks)?;
    Ok((nice.max.max(-nice.min), nice.ticks))
}

/// Places `assets` in `config.rect`.
pub fn quadrant_layout(
    assets: &[QuadrantInput],
    config: &QuadrantConfig,
) -> Result<QuadrantLayout, LayoutError> {
    validate_positive_rect(config.rect, "rect")?;
    let max_radius = require_finite(config.max_radius, "max_radius")?;
    let min_radius = require_finite(config.min_radius, "min_radius")?;
    if min_radius < 0.0 || max_radius < min_radius {
        return Err(LayoutError::InvalidValue {
            field: "radius",
            reason: "must satisfy 0 <= min_radius <= max_radius",
        });
    }
    for asset in assets {
        require_finite(asset.open_interest_change, "open_interest_change")?;
        require_finite(asset.price_change, "price_change")?;
        if require_finite(asset.open_interest, "open_interest")? < 0.0 {
            return Err(LayoutError::InvalidValue {
                field: "open_interest",
                reason: "must be at least 0",
            });
        }
    }
    let largest =
        |value: fn(&QuadrantInput) -> f64| assets.iter().map(value).fold(0.0_f64, f64::max);
    let (x_extent, x_ticks) = symmetric_axis(
        largest(|a| a.open_interest_change.abs()),
        config.target_ticks,
    )?;
    let (y_extent, y_ticks) =
        symmetric_axis(largest(|a| a.price_change.abs()), config.target_ticks)?;
    let largest_interest = largest(|a| a.open_interest);
    let mut layout = QuadrantLayout {
        rect: config.rect,
        x_extent,
        y_extent,
        x_ticks,
        y_ticks,
        points: Vec::with_capacity(assets.len()),
    };
    layout.points = assets
        .iter()
        .map(|a| QuadrantPoint {
            center: Point::new(
                layout.x_at(a.open_interest_change),
                layout.y_at(a.price_change),
            ),
            // Area, not radius, is proportional to open interest.
            radius: if largest_interest > 0.0 {
                (max_radius * (a.open_interest / largest_interest).sqrt()).max(min_radius)
            } else {
                min_radius
            },
            regime: regime(a.price_change, a.open_interest_change, config.dead_zone),
        })
        .collect();
    Ok(layout)
}
