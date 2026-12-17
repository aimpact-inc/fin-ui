//! Radar (spider) chart geometry: one spoke per axis, evenly spaced clockwise from 12 o'clock, concentric ring
//! polygons for the grid, and each series as a polygon whose vertex on a spoke sits at its value over that axis's
//! maximum. A value outside `[0, max]` is clamped onto the spoke, and a missing (`NaN`) value sits at the center, so a
//! polygon always closes.

use std::f64::consts::{FRAC_PI_2, TAU};

use super::{LayoutError, Point, require_finite};

/// Configuration for [`radar_layout`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadarConfig {
    /// The center of the chart.
    pub center: Point,
    /// The distance from the center to the outer ring, at least 0.
    pub radius: f64,
    /// How many grid rings, evenly spaced out to `radius`; at least 1.
    pub rings: usize,
    /// The angle of the first spoke in radians (`-π / 2`, 12 o'clock in screen coordinates, by default).
    pub start_angle: f64,
}

impl RadarConfig {
    /// A configuration with the first spoke at 12 o'clock.
    #[must_use]
    pub const fn new(center: Point, radius: f64, rings: usize) -> Self {
        Self {
            center,
            radius,
            rings,
            start_angle: -FRAC_PI_2,
        }
    }
}

/// One spoke of a radar chart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadarSpoke {
    /// Its angle in radians; spokes go clockwise in screen coordinates.
    pub angle: f64,
    /// Where it meets the outer ring.
    pub end: Point,
}

impl RadarSpoke {
    /// The point `distance` beyond the outer ring along this spoke, where its label is anchored.
    #[must_use]
    pub fn label_anchor(&self, distance: f64) -> Point {
        Point::new(
            self.end.x + distance * self.angle.cos(),
            self.end.y + distance * self.angle.sin(),
        )
    }
}

/// The geometry of a radar chart.
#[derive(Debug, Clone, PartialEq)]
pub struct RadarLayout {
    /// The center of the chart.
    pub center: Point,
    /// The outer ring's radius.
    pub radius: f64,
    /// One spoke per axis, in axis order.
    pub spokes: Vec<RadarSpoke>,
    /// The grid rings, innermost first; each has one vertex per spoke.
    pub rings: Vec<Vec<Point>>,
    /// Each series' polygon, in series order; each has one vertex per spoke.
    pub series: Vec<Vec<Point>>,
}

/// Each axis's maximum: the one given when it is finite and positive, otherwise the largest finite value any series
/// has on that axis, or `1` when none is positive. `given` and every series are read by axis index; a series shorter
/// than the axes has no value on the rest.
#[must_use]
pub fn radar_axis_maxima(given: &[Option<f64>], series: &[Vec<f64>]) -> Vec<f64> {
    given
        .iter()
        .enumerate()
        .map(|(i, max)| match max {
            Some(m) if m.is_finite() && *m > 0.0 => *m,
            _ => {
                let largest = series
                    .iter()
                    .filter_map(|s| s.get(i).copied())
                    .filter(|v| v.is_finite())
                    .fold(0.0_f64, f64::max);
                if largest > 0.0 { largest } else { 1.0 }
            }
        })
        .collect()
}

/// Lays out a radar chart with one spoke per entry of `maxima`.
///
/// Spoke `i` points at `start_angle + i · 2π / n` for `n` axes. A series value `v` on axis `i` lies at distance
/// `radius · clamp(v / maxima[i], 0, 1)` from the center along spoke `i`; a `NaN` value lies at the center. Ring `k`
/// of `rings` (counting from 1) joins the points at `radius · k / rings` on every spoke.
///
/// # Errors
///
/// Returns [`LayoutError`] if there are fewer than 3 axes, a maximum is not finite and positive, the center, radius
/// or start angle is not finite, the radius is negative, `rings` is 0, a series does not have one value per axis, or
/// a series value is infinite.
pub fn radar_layout(
    maxima: &[f64],
    series: &[Vec<f64>],
    config: &RadarConfig,
) -> Result<RadarLayout, LayoutError> {
    if maxima.is_empty() {
        return Err(LayoutError::EmptyInput { field: "maxima" });
    }
    if maxima.len() < 3 {
        return Err(LayoutError::InvalidValue {
            field: "maxima",
            reason: "a radar chart needs at least 3 axes",
        });
    }
    for &m in maxima {
        require_finite(m, "maxima")?;
        if m <= 0.0 {
            return Err(LayoutError::InvalidValue {
                field: "maxima",
                reason: "every maximum must be positive",
            });
        }
    }
    let center = Point::new(
        require_finite(config.center.x, "config.center.x")?,
        require_finite(config.center.y, "config.center.y")?,
    );
    let radius = require_finite(config.radius, "config.radius")?;
    if radius < 0.0 {
        return Err(LayoutError::InvalidValue {
            field: "config.radius",
            reason: "must not be negative",
        });
    }
    let start = require_finite(config.start_angle, "config.start_angle")?;
    if config.rings == 0 {
        return Err(LayoutError::InvalidValue {
            field: "config.rings",
            reason: "at least one ring is needed",
        });
    }

    let n = maxima.len();
    #[allow(clippy::cast_precision_loss)]
    let step = TAU / n as f64;
    #[allow(clippy::cast_precision_loss)]
    let angles: Vec<f64> = (0..n).map(|i| start + step * i as f64).collect();
    let at = |angle: f64, distance: f64| {
        Point::new(
            center.x + distance * angle.cos(),
            center.y + distance * angle.sin(),
        )
    };

    let spokes = angles
        .iter()
        .map(|&angle| RadarSpoke {
            angle,
            end: at(angle, radius),
        })
        .collect();
    #[allow(clippy::cast_precision_loss)]
    let rings = (1..=config.rings)
        .map(|k| {
            let r = radius * k as f64 / config.rings as f64;
            angles.iter().map(|&a| at(a, r)).collect()
        })
        .collect();
    let series = series
        .iter()
        .map(|values| {
            if values.len() != n {
                return Err(LayoutError::InvalidValue {
                    field: "series",
                    reason: "each series needs one value per axis",
                });
            }
            values
                .iter()
                .zip(maxima)
                .zip(&angles)
                .map(|((&v, &max), &angle)| {
                    if v.is_infinite() {
                        return Err(LayoutError::NonFinite { field: "series" });
                    }
                    let share = if v.is_nan() {
                        0.0
                    } else {
                        (v / max).clamp(0.0, 1.0)
                    };
                    Ok(at(angle, radius * share))
                })
                .collect()
        })
        .collect::<Result<_, _>>()?;

    Ok(RadarLayout {
        center,
        radius,
        spokes,
        rings,
        series,
    })
}
