//! Donut / pie chart angular arc layout with configurable inter-slice gap angles.

use std::f64::consts::{FRAC_PI_2, TAU};

use super::{LayoutError, require_finite};

/// Configuration for [`donut_layout`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DonutConfig {
    /// Starting angle of the first slice in radians (default `-π / 2`, 12 o'clock in screen coordinates).
    pub start_angle: f64,
    /// Angular separation in radians placed between every pair of adjacent positive slices (default `0.0`).
    pub gap_angle: f64,
}

impl DonutConfig {
    /// Creates a new donut configuration with explicit start and gap angles in radians.
    #[must_use]
    pub const fn new(start_angle: f64, gap_angle: f64) -> Self {
        Self {
            start_angle,
            gap_angle,
        }
    }
}

impl Default for DonutConfig {
    fn default() -> Self {
        Self {
            start_angle: -FRAC_PI_2,
            gap_angle: 0.0,
        }
    }
}

/// Angular geometry for one slice of a donut or pie chart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DonutSlice {
    /// Original index of the slice in the input `values` slice.
    pub index: usize,
    /// Original non-negative value of the slice.
    pub value: f64,
    /// Share of the total (`value / sum(values)`), in `[0.0, 1.0]`.
    pub fraction: f64,
    /// Starting angle in radians.
    pub start_angle: f64,
    /// Ending angle in radians (`end_angle >= start_angle`).
    pub end_angle: f64,
    /// Midpoint angle `(start_angle + end_angle) / 2.0` in radians.
    pub mid_angle: f64,
}

impl DonutSlice {
    /// Angular span `end_angle - start_angle` in radians.
    #[must_use]
    pub fn sweep(&self) -> f64 {
        self.end_angle - self.start_angle
    }
}

/// Computes proportional arc start and end angles in radians for a donut or pie chart.
///
/// Follows the standard polar proportional-sector convention (William Playfair, 1801,
/// *The Statistical Breviary*; full circle `2π` radians) extended with proportional gap
/// allocation:
/// - Let `k` be the number of strictly positive values (`v_i > 0`) and `S = Σ v_i`.
/// - When `k == 1`, there are no boundaries between distinct slices, so the single positive
///   slice spans the entire circle `[start_angle, start_angle + 2π]` regardless of `gap_angle`.
/// - When `k >= 2`, `k` gaps of width `gap_angle` separate all adjacent positive slices
///   (including the wrap-around boundary from the last positive slice back to the first),
///   leaving net angular sweep `Θ = 2π - k * gap_angle > 0`. Each positive slice receives
///   exact proportional sweep `Δθ_i = Θ * (v_i / S)` so relative arc lengths always equal
///   `v_i / v_j` and tiny slices never collapse to negative angles.
/// - Zero-value slices (when `S > 0`) receive zero-sweep arcs (`start_angle == end_angle`)
///   and do not introduce extra gaps.
///
/// # Errors
///
/// Returns [`LayoutError`] if `config.start_angle` or `config.gap_angle` is non-finite,
/// `config.gap_angle < 0.0`, `values` is empty, any value is non-finite or negative, the
/// total is zero or overflows `f64`, or `k * gap_angle >= 2π` for `k >= 2`.
pub fn donut_layout(values: &[f64], config: DonutConfig) -> Result<Vec<DonutSlice>, LayoutError> {
    require_finite(config.start_angle, "start_angle")?;
    require_finite(config.start_angle + TAU, "start_angle")?;
    require_finite(config.gap_angle, "gap_angle")?;
    if config.gap_angle < 0.0 {
        return Err(LayoutError::InvalidValue {
            field: "gap_angle",
            reason: "must be non-negative",
        });
    }
    if values.is_empty() {
        return Err(LayoutError::EmptyInput { field: "values" });
    }

    let mut total = 0.0_f64;
    let mut positive_count = 0_usize;
    for &v in values {
        require_finite(v, "values")?;
        if v < 0.0 {
            return Err(LayoutError::InvalidValue {
                field: "values",
                reason: "values must be non-negative",
            });
        }
        if v > 0.0 {
            positive_count += 1;
            total += v;
        }
    }
    require_finite(total, "values")?;
    if total == 0.0 {
        return Err(LayoutError::ZeroTotal { field: "values" });
    }

    let (effective_gap, net_sweep) = if positive_count == 1 {
        (0.0, TAU)
    } else {
        let total_gap = (positive_count as f64) * config.gap_angle;
        if !total_gap.is_finite() || total_gap >= TAU {
            return Err(LayoutError::InvalidValue {
                field: "gap_angle",
                reason: "total gap angle equals or exceeds 2*pi",
            });
        }
        (config.gap_angle, TAU - total_gap)
    };

    let mut slices = Vec::with_capacity(values.len());
    let mut cursor = config.start_angle;
    let mut pos_seen = 0_usize;

    for (index, &value) in values.iter().enumerate() {
        if value > 0.0 {
            pos_seen += 1;
            let fraction = value / total;
            let start_angle = cursor;
            let end_angle = if pos_seen == positive_count {
                let target_end = config.start_angle + TAU - effective_gap;
                target_end.max(start_angle)
            } else {
                start_angle + net_sweep * fraction
            };
            let mid_angle = (start_angle + end_angle) * 0.5;
            slices.push(DonutSlice {
                index,
                value,
                fraction,
                start_angle,
                end_angle,
                mid_angle,
            });
            cursor = end_angle + effective_gap;
        } else {
            let angle = if pos_seen == 0 {
                config.start_angle
            } else {
                cursor - effective_gap * 0.5
            };
            slices.push(DonutSlice {
                index,
                value: 0.0,
                fraction: 0.0,
                start_angle: angle,
                end_angle: angle,
                mid_angle: angle,
            });
        }
    }

    Ok(slices)
}
