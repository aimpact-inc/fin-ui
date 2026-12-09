//! Heatmap math: a labelled grid of optional values, its color scale, per-row extremes and spread, and the ink a
//! cell's text takes on its fill.
//!
//! A missing cell (`None`) takes no part in any computation: it has no shade, never ties for an extreme and does not
//! widen a row's spread or the scale's domain.

use super::{LayoutError, require_finite};
use crate::core::funding::RateBasis;
use crate::core::stats::{CorrelationMatrix, StatsError};

/// The fill steps on each side of a scale. Level `0` is no fill; level `HEAT_LEVELS` is the strongest.
pub const HEAT_LEVELS: u8 = 4;

/// The opacity of the strongest fill. Below 1 so a fill stays a tint of the surface rather than a solid block.
const MAX_ALPHA: f64 = 0.8;

/// Decimal places kept for a correlation coefficient.
const CORRELATION_PLACES: i32 = 2;

/// Row and column labels with one optional value per cell, validated rectangular and finite.
#[derive(Debug, Clone, PartialEq)]
pub struct HeatGrid {
    rows: Vec<String>,
    columns: Vec<String>,
    values: Vec<Vec<Option<f64>>>,
}

impl HeatGrid {
    /// Builds a grid of `values[row][column]`.
    ///
    /// # Errors
    /// - [`LayoutError::EmptyInput`] if there are no rows or no columns.
    /// - [`LayoutError::InvalidValue`] if the number of value rows differs from `rows`, or a value row's length
    ///   differs from `columns`.
    /// - [`LayoutError::NonFinite`] if a present value is `NaN` or infinite.
    pub fn new(
        rows: Vec<String>,
        columns: Vec<String>,
        values: Vec<Vec<Option<f64>>>,
    ) -> Result<Self, LayoutError> {
        if rows.is_empty() {
            return Err(LayoutError::EmptyInput { field: "rows" });
        }
        if columns.is_empty() {
            return Err(LayoutError::EmptyInput { field: "columns" });
        }
        if values.len() != rows.len() {
            return Err(LayoutError::InvalidValue {
                field: "values",
                reason: "one value row per row label",
            });
        }
        for row in &values {
            if row.len() != columns.len() {
                return Err(LayoutError::InvalidValue {
                    field: "values",
                    reason: "one value per column label in every row",
                });
            }
            for v in row.iter().flatten() {
                require_finite(*v, "values")?;
            }
        }
        Ok(Self {
            rows,
            columns,
            values,
        })
    }

    /// The row labels, top to bottom.
    #[must_use]
    pub fn rows(&self) -> &[String] {
        &self.rows
    }

    /// The column labels, left to right.
    #[must_use]
    pub fn columns(&self) -> &[String] {
        &self.columns
    }

    /// The values, `values()[row][column]`.
    #[must_use]
    pub fn values(&self) -> &[Vec<Option<f64>>] {
        &self.values
    }

    /// Every present value, row by row.
    pub fn present(&self) -> impl Iterator<Item = f64> + '_ {
        self.values.iter().flatten().filter_map(|v| *v)
    }
}

/// The grid of a [`CorrelationMatrix`]: `labels` name both its rows and its columns, in the order the series were
/// given to [`crate::core::stats::correlation_matrix`]. Coefficients are kept to 2 decimal places, the precision a
/// correlation is read at; the diagonal stays exactly 1.
///
/// # Errors
/// - [`LayoutError::InvalidValue`] if `labels` does not name every series of `matrix`.
/// - Any error of [`HeatGrid::new`].
pub fn correlation_grid(
    matrix: &CorrelationMatrix,
    labels: &[String],
) -> Result<HeatGrid, LayoutError> {
    if labels.len() != matrix.len() {
        return Err(LayoutError::InvalidValue {
            field: "labels",
            reason: "one label per correlated series",
        });
    }
    let values = matrix
        .rows()
        .iter()
        .map(|row| {
            row.iter()
                .map(|&r| Some(round_to(r, CORRELATION_PLACES)))
                .collect()
        })
        .collect();
    HeatGrid::new(labels.to_vec(), labels.to_vec(), values)
}

/// One venue's current funding of one asset: its rate per settlement in percent (`0.01` is 0.01%) and the hours
/// between the venue's settlements.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VenueFunding {
    pub rate_percent: f64,
    pub interval_hours: u16,
}

/// The grid of current funding by asset (`assets`, the rows) and venue (`venues`, the columns), each present rate
/// restated on `basis` so venues settling every 1, 4 or 8 hours compare, and kept to the places `basis` is read at
/// ([`RateBasis::places`]), so a row's spread is the difference of the rates as shown. A missing rate stays missing.
///
/// # Errors
/// - [`LayoutError::NonFinite`] if a rate is `NaN` or infinite.
/// - [`LayoutError::InvalidValue`] if an interval is 0 hours.
/// - Any error of [`HeatGrid::new`], such as a row without one cell per venue.
pub fn funding_grid(
    assets: Vec<String>,
    venues: Vec<String>,
    rates: &[Vec<Option<VenueFunding>>],
    basis: RateBasis,
) -> Result<HeatGrid, LayoutError> {
    let places = i32::from(basis.places());
    let restate = |cell: VenueFunding| {
        require_finite(cell.rate_percent, "rate_percent")?;
        basis
            .rate(cell.rate_percent, cell.interval_hours)
            .map(|rate| round_to(rate, places))
            .map_err(|error| match error {
                StatsError::InvalidParameter { name, reason } => LayoutError::InvalidValue {
                    field: name,
                    reason,
                },
                _ => LayoutError::InvalidValue {
                    field: "rates",
                    reason: "cannot be restated",
                },
            })
    };
    let values = rates
        .iter()
        .map(|row| {
            row.iter()
                .map(|cell| cell.map(restate).transpose())
                .collect()
        })
        .collect::<Result<_, _>>()?;
    HeatGrid::new(assets, venues, values)
}

/// Which side of a scale a shade is on: below or above a diverging scale's center. A sequential scale has one side,
/// [`HeatSide::High`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeatSide {
    Low,
    High,
}

/// A cell's fill: its side and its step, `0` (no fill) to [`HEAT_LEVELS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeatShade {
    pub side: HeatSide,
    pub level: u8,
}

impl HeatShade {
    /// The fill's opacity over the surface: `0` at level 0, rising evenly to the strongest at [`HEAT_LEVELS`].
    #[must_use]
    pub fn alpha(self) -> f64 {
        f64::from(self.level) / f64::from(HEAT_LEVELS) * MAX_ALPHA
    }
}

/// How values map to shades.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HeatScale {
    /// Signed distance from `center`, `extent` reaching the strongest shade on either side. Values within the first
    /// step of the center have no fill, so the eye skips what is near neutral.
    Diverging { center: f64, extent: f64 },
    /// Position between `min` and `max`. Every value has a fill, the least the first step, so a present value never
    /// looks like a missing cell.
    Sequential { min: f64, max: f64 },
}

impl HeatScale {
    /// A diverging scale around `center`. `extent` fixes the half-span (a correlation's 1); without it the half-span
    /// is the farthest present value's distance from `center`, so both sides share one step size.
    ///
    /// # Errors
    /// - [`LayoutError::NonFinite`] if `center` or `extent` is not finite.
    /// - [`LayoutError::InvalidValue`] if `extent` is not positive.
    /// - [`LayoutError::EmptyInput`] if `extent` is `None` and `grid` has no present value.
    /// - [`LayoutError::DegenerateSpan`] if `extent` is `None` and every present value equals `center`.
    pub fn diverging(
        grid: &HeatGrid,
        center: f64,
        extent: Option<f64>,
    ) -> Result<Self, LayoutError> {
        require_finite(center, "center")?;
        let extent = match extent {
            Some(e) => {
                require_finite(e, "extent")?;
                if e <= 0.0 {
                    return Err(LayoutError::InvalidValue {
                        field: "extent",
                        reason: "must be positive",
                    });
                }
                e
            }
            None => {
                let far = grid
                    .present()
                    .map(|v| (v - center).abs())
                    .reduce(f64::max)
                    .ok_or(LayoutError::EmptyInput { field: "values" })?;
                if far == 0.0 {
                    return Err(LayoutError::DegenerateSpan { field: "values" });
                }
                require_finite(far, "extent")?
            }
        };
        Ok(Self::Diverging { center, extent })
    }

    /// A sequential scale from the least to the greatest present value.
    ///
    /// # Errors
    /// - [`LayoutError::EmptyInput`] if `grid` has no present value.
    /// - [`LayoutError::DegenerateSpan`] if every present value is equal.
    pub fn sequential(grid: &HeatGrid) -> Result<Self, LayoutError> {
        let mut values = grid.present();
        let first = values
            .next()
            .ok_or(LayoutError::EmptyInput { field: "values" })?;
        let (min, max) = values.fold((first, first), |(lo, hi), v| (lo.min(v), hi.max(v)));
        if min == max {
            return Err(LayoutError::DegenerateSpan { field: "values" });
        }
        require_finite(max - min, "values")?;
        Ok(Self::Sequential { min, max })
    }

    /// Where `value` falls: `-1..=1` around a diverging center, `0..=1` along a sequential span. A value beyond the
    /// scale's ends clamps to the nearer end.
    #[must_use]
    pub fn position(&self, value: f64) -> f64 {
        match *self {
            Self::Diverging { center, extent } => ((value - center) / extent).clamp(-1.0, 1.0),
            Self::Sequential { min, max } => ((value - min) / (max - min)).clamp(0.0, 1.0),
        }
    }

    /// The shade of `value`.
    #[must_use]
    pub fn shade(&self, value: f64) -> HeatShade {
        let t = self.position(value);
        match self {
            Self::Diverging { .. } => HeatShade {
                side: if t < 0.0 {
                    HeatSide::Low
                } else {
                    HeatSide::High
                },
                level: step(t.abs(), HEAT_LEVELS + 1),
            },
            Self::Sequential { .. } => HeatShade {
                side: HeatSide::High,
                level: step(t, HEAT_LEVELS) + 1,
            },
        }
    }

    /// The legend's swatches, low end to high end: every shade a cell can take.
    #[must_use]
    pub fn legend(&self) -> Vec<HeatShade> {
        let shade = |side, level| HeatShade { side, level };
        match self {
            Self::Diverging { .. } => (1..=HEAT_LEVELS)
                .rev()
                .map(|l| shade(HeatSide::Low, l))
                .chain(std::iter::once(shade(HeatSide::High, 0)))
                .chain((1..=HEAT_LEVELS).map(|l| shade(HeatSide::High, l)))
                .collect(),
            Self::Sequential { .. } => (1..=HEAT_LEVELS)
                .map(|l| shade(HeatSide::High, l))
                .collect(),
        }
    }

    /// The values the legend's ends and, for a diverging scale, its middle stand for.
    #[must_use]
    pub fn legend_values(&self) -> Vec<f64> {
        match *self {
            Self::Diverging { center, extent } => vec![center - extent, center, center + extent],
            Self::Sequential { min, max } => vec![min, max],
        }
    }
}

/// The bin of `t` in `0..=1` among `bins` equal bins, `0..bins`; `1` falls in the last.
fn step(t: f64, bins: u8) -> u8 {
    let n = f64::from(bins);
    // `t` is in 0..=1, so the product is in 0..=bins and the cast cannot truncate.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let bin = (t * n).floor().min(n - 1.0) as u8;
    bin
}

/// The cells of a row holding its greatest and its least value. Every tied cell is listed. A row whose present values
/// are all equal, or that has none, has no extremes: nothing in it stands out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RowExtremes {
    /// Column indices of the greatest value.
    pub max: Vec<usize>,
    /// Column indices of the least value.
    pub min: Vec<usize>,
}

/// The extremes of one grid row.
#[must_use]
pub fn row_extremes(row: &[Option<f64>]) -> RowExtremes {
    let Some((lo, hi)) = present_range(row) else {
        return RowExtremes::default();
    };
    if lo == hi {
        return RowExtremes::default();
    }
    let at = |target: f64| {
        row.iter()
            .enumerate()
            .filter(|(_, v)| **v == Some(target))
            .map(|(i, _)| i)
            .collect()
    };
    RowExtremes {
        max: at(hi),
        min: at(lo),
    }
}

/// A row's spread, its greatest minus its least present value, such as the funding gap across venues. `None` with
/// fewer than two present values, where there is nothing to spread across. The difference keeps the precision of its
/// two operands, so `0.0125 - (-0.01)` is `0.0225`, not binary noise.
#[must_use]
pub fn row_spread(row: &[Option<f64>]) -> Option<f64> {
    if row.iter().flatten().count() < 2 {
        return None;
    }
    let (lo, hi) = present_range(row)?;
    let places = decimal_places(lo).max(decimal_places(hi));
    Some(round_to(hi - lo, places))
}

fn present_range(row: &[Option<f64>]) -> Option<(f64, f64)> {
    row.iter().flatten().fold(None, |acc, &v| match acc {
        None => Some((v, v)),
        Some((lo, hi)) => Some((f64::min(lo, v), f64::max(hi, v))),
    })
}

/// The digits after the decimal point in `v`'s shortest round-trip form (Rust writes no exponent).
fn decimal_places(v: f64) -> i32 {
    let shown = v.to_string();
    let places = shown.split_once('.').map_or(0, |(_, frac)| frac.len());
    i32::try_from(places).unwrap_or(i32::MAX)
}

/// `v` rounded half away from zero to `places` decimals. Past 15 places, or where scaling would leave the exactly
/// representable range, `v` is returned as is: rounding there cannot remove noise without adding its own.
fn round_to(v: f64, places: i32) -> f64 {
    if places > 15 {
        return v;
    }
    let scale = 10_f64.powi(places);
    let scaled = v * scale;
    if !scaled.is_finite() || scaled.abs() >= 2_f64.powi(53) {
        return v;
    }
    scaled.round() / scale
}

/// The text color on a fill: dark or light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeatInk {
    /// Black text, on a light fill.
    Dark,
    /// White text, on a dark fill.
    Light,
}

/// An sRGB color, each channel `0..=1`.
pub type Rgb = [f64; 3];

/// `top` at opacity `alpha` over the opaque `bottom`: the opaque color a translucent fill shows on its surface.
#[must_use]
pub fn blend(top: Rgb, bottom: Rgb, alpha: f64) -> Rgb {
    let a = alpha.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| top[i] * a + bottom[i] * (1.0 - a))
}

/// WCAG 2.x relative luminance of an sRGB color.
#[must_use]
pub fn relative_luminance(c: Rgb) -> f64 {
    let lin = |v: f64| {
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
}

/// WCAG 2.x contrast ratio of two colors, `1..=21`.
#[must_use]
pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The ink that reads best on `fill`: whichever of black and white contrasts more with it. One of the two always
/// reaches at least 4.58:1, so cell text meets WCAG AA for small text on any fill, in any theme.
#[must_use]
pub fn ink_on(fill: Rgb) -> HeatInk {
    if contrast_ratio(fill, [0.0; 3]) >= contrast_ratio(fill, [1.0; 3]) {
        HeatInk::Dark
    } else {
        HeatInk::Light
    }
}
