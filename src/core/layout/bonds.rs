//! Pure `f64` layout and geometry helpers for fixed-income charts and matrices.
//!
//! Covers four building blocks used by bond visualizations:
//! - Five-band discrete basis-point classification for credit spread heatmaps ([`bps_band`]).
//! - Endpoint-preserving series downsampling and synchronized dual-axis projection for
//!   price/yield time-series plots ([`downsample_indices`], [`padded_range`],
//!   [`dual_axis_bounds`], [`project_right_to_left`]).
//! - Cumulative stacked bar + overlay total line geometry ([`stacked_bar_line_layout`]).
//! - Peer ranking and normalized distribution bar ratios ([`rank_bars`]).

use super::{LayoutError, normalize_zero};

/// Default basis-point threshold separating moderate from strong credit spread moves.
pub const DEFAULT_BPS_THRESHOLD: f64 = 5.0;

/// Fallback relative half-span added around a non-zero flat constant series when `pad_ratio == 0`.
const FLAT_SPAN_FALLBACK_RATIO: f64 = 0.05;

/// Discrete 5-band classification of a basis-point spread or yield move for credit heatmaps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BpsBand {
    /// Strongly tighter / lower (`bps <= -threshold`).
    DeepTight,
    /// Moderately tighter / lower (`-threshold < bps < 0`).
    Tight,
    /// Unchanged (`bps == 0`).
    Flat,
    /// Moderately wider / higher (`0 < bps < threshold`).
    Wide,
    /// Strongly wider / higher (`bps >= threshold`).
    DeepWide,
}

/// Classifies a basis-point change into one of five diverging bands around `0.0`.
///
/// Returns `None` when `bps` is non-finite (`NaN` or infinite). When `threshold` is non-finite
/// or `<= 0.0`, [`DEFAULT_BPS_THRESHOLD`] (`5.0` bps) is used:
/// - `bps <= -threshold` → [`BpsBand::DeepTight`]
/// - `-threshold < bps < 0.0` → [`BpsBand::Tight`]
/// - `bps == 0.0` → [`BpsBand::Flat`]
/// - `0.0 < bps < threshold` → [`BpsBand::Wide`]
/// - `bps >= threshold` → [`BpsBand::DeepWide`]
#[must_use]
pub fn bps_band(bps: f64, threshold: f64) -> Option<BpsBand> {
    if !bps.is_finite() {
        return None;
    }
    let limit = if threshold.is_finite() && threshold > 0.0 {
        threshold
    } else {
        DEFAULT_BPS_THRESHOLD
    };
    Some(if bps <= -limit {
        BpsBand::DeepTight
    } else if bps < 0.0 {
        BpsBand::Tight
    } else if bps == 0.0 {
        BpsBand::Flat
    } else if bps < limit {
        BpsBand::Wide
    } else {
        BpsBand::DeepWide
    })
}

/// Selects at most `max_points` strictly increasing indices from `0..len`.
///
/// - Returns an empty vector when `len == 0` or `max_points == 0`.
/// - Returns `0..len` verbatim when `len <= max_points`.
/// - Returns `[0]` when `len > 1` and `max_points == 1`.
/// - When `len > max_points >= 2`, uniformly samples `max_points` distinct indices with
///   index `0` first and index `len - 1` last.
#[must_use]
pub fn downsample_indices(len: usize, max_points: usize) -> Vec<usize> {
    if len == 0 || max_points == 0 {
        return Vec::new();
    }
    if len <= max_points {
        return (0..len).collect();
    }
    if max_points == 1 {
        return vec![0];
    }

    let last = len - 1;
    let last_u = last as u128;
    let denom = (max_points - 1) as u128;
    let half = denom / 2;

    let mut indices = Vec::with_capacity(max_points);
    for k in 0..max_points {
        let idx = if k == 0 {
            0
        } else if k + 1 == max_points {
            last
        } else {
            let numer = (k as u128) * last_u + half;
            usize::try_from(numer / denom).unwrap_or(last)
        };
        indices.push(idx);
    }
    indices
}

/// Inclusive vertical or horizontal data domain `[min, max]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AxisRange {
    /// Lower bound of the axis.
    pub min: f64,
    /// Upper bound of the axis.
    pub max: f64,
}

impl AxisRange {
    /// Creates a new axis range.
    #[must_use]
    pub const fn new(min: f64, max: f64) -> Self {
        Self { min, max }
    }

    /// Extent `max - min`.
    #[must_use]
    pub fn span(self) -> f64 {
        self.max - self.min
    }
}

/// Computes a padded `[min, max]` range over the finite elements of `values`.
///
/// `None` and non-finite (`NaN`, infinite) entries are ignored; returns `None` if no finite
/// value is present. Negative or non-finite `pad_ratio` values are clamped to `0.0`.
///
/// When all finite values are equal (a flat constant series), a symmetric non-zero half-span is
/// added around the constant value (`±1.0` around `0.0`, or `±(|v| * ratio)` otherwise) so
/// downstream scales and dual-axis projections always receive a non-degenerate domain.
#[must_use]
pub fn padded_range(values: &[Option<f64>], pad_ratio: f64) -> Option<AxisRange> {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    let mut any = false;

    for v in values.iter().flatten().copied() {
        if v.is_finite() {
            lo = lo.min(v);
            hi = hi.max(v);
            any = true;
        }
    }

    if !any {
        return None;
    }

    let pad = if pad_ratio.is_finite() && pad_ratio > 0.0 {
        pad_ratio
    } else {
        0.0
    };

    if lo == hi {
        let center = normalize_zero(lo);
        let half = if center == 0.0 {
            1.0
        } else {
            let ratio = if pad > 0.0 {
                pad
            } else {
                FLAT_SPAN_FALLBACK_RATIO
            };
            (center.abs() * ratio).max(f64::MIN_POSITIVE)
        };
        let min = center - half;
        let max = center + half;
        if min.is_finite() && max.is_finite() && min < max {
            return Some(AxisRange {
                min: normalize_zero(min),
                max: normalize_zero(max),
            });
        }
        return None;
    }

    let span = hi - lo;
    if !span.is_finite() {
        return Some(AxisRange {
            min: normalize_zero(lo),
            max: normalize_zero(hi),
        });
    }

    let margin = span * pad;
    let min = lo - margin;
    let max = hi + margin;
    if min.is_finite() && max.is_finite() {
        Some(AxisRange {
            min: normalize_zero(min),
            max: normalize_zero(max),
        })
    } else {
        Some(AxisRange {
            min: normalize_zero(lo),
            max: normalize_zero(hi),
        })
    }
}

/// Synchronized left- and right-axis bounds for a dual-axis bond chart (e.g. price on the left,
/// yield on the right).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DualAxisBounds {
    /// Left-axis data range (e.g. bond clean price).
    pub left: AxisRange,
    /// Right-axis data range (e.g. yield to maturity in percent).
    pub right: AxisRange,
}

/// Computes synchronized padded bounds for a dual-axis series pair.
///
/// Returns `None` if either `left` or `right` contains no finite values.
#[must_use]
pub fn dual_axis_bounds(
    left: &[Option<f64>],
    right: &[Option<f64>],
    pad_ratio: f64,
) -> Option<DualAxisBounds> {
    let left = padded_range(left, pad_ratio)?;
    let right = padded_range(right, pad_ratio)?;
    Some(DualAxisBounds { left, right })
}

/// Affinely projects a right-axis `value` onto the left-axis coordinate space defined by `bounds`.
///
/// Maps `bounds.right.min` to `bounds.left.min` and `bounds.right.max` to `bounds.left.max`,
/// enabling a single-axis plot renderer to overlay both series while labeling left and right axes
/// independently. Returns `f64::NAN` if `value` or any bound endpoint is non-finite. If
/// `bounds.right` is degenerate (`min == max`), returns the midpoint of `bounds.left`.
#[must_use]
pub fn project_right_to_left(value: f64, bounds: DualAxisBounds) -> f64 {
    if !value.is_finite()
        || !bounds.left.min.is_finite()
        || !bounds.left.max.is_finite()
        || !bounds.right.min.is_finite()
        || !bounds.right.max.is_finite()
    {
        return f64::NAN;
    }

    let r_min = bounds.right.min;
    let r_max = bounds.right.max;
    let l_min = bounds.left.min;
    let l_max = bounds.left.max;

    if r_min == r_max {
        return normalize_zero(l_min * 0.5 + l_max * 0.5);
    }
    if value == r_min {
        return normalize_zero(l_min);
    }
    if value == r_max {
        return normalize_zero(l_max);
    }

    let r_span = r_max - r_min;
    let t = if r_span.is_finite() {
        (value - r_min) / r_span
    } else {
        (value * 0.5 - r_min * 0.5) / (r_max * 0.5 - r_min * 0.5)
    };

    let l_span = l_max - l_min;
    let out = if l_span.is_finite() {
        l_min + t * l_span
    } else {
        2.0 * (l_min * 0.5 + t * (l_max * 0.5 - l_min * 0.5))
    };
    normalize_zero(out)
}

/// One stacked bar segment within a single period column.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StackedSegment {
    /// Index of the originating series in `series_values`.
    pub series_index: usize,
    /// Lower cumulative y-coordinate of the segment.
    pub y0: f64,
    /// Upper cumulative y-coordinate of the segment (`y0 + value`).
    pub y1: f64,
    /// Positive magnitude of this segment.
    pub value: f64,
}

/// One period's stacked column geometry.
#[derive(Debug, Clone, PartialEq)]
pub struct StackedColumn {
    /// Zero-based period index (`0..period_count`).
    pub period_index: usize,
    /// Cumulative sum of all finite non-negative segment values in this period.
    pub total: f64,
    /// Positive-value stacked segments ordered by `series_index`.
    pub segments: Vec<StackedSegment>,
}

/// Complete stacked bar + overlay line layout in data coordinates.
#[derive(Debug, Clone, PartialEq)]
pub struct StackedBarLineLayout {
    /// One stacked column per period (`0..period_count`).
    pub columns: Vec<StackedColumn>,
    /// Maximum column total across all periods (`0.0` if all columns are empty).
    pub max_bar_total: f64,
    /// Range of finite overlay line values across `0..period_count` (`None` if no finite values).
    pub line_range: Option<AxisRange>,
}

/// Computes cumulative stacked bar columns and the overlay line range over `period_count` periods.
///
/// For each period `p` in `0..period_count`:
/// - Each series `s` contributes `series_values[s].get(p)` if present and finite.
/// - Non-finite segment values (`NaN`, infinite) and missing trailing entries in shorter series
///   are ignored gracefully without poisoning the stack.
/// - Zero values contribute nothing and emit no zero-height segment.
/// - Positive values stack cumulatively from `y0` to `y1 = y0 + value`.
/// - `line_range` is computed via [`padded_range`] with `pad_ratio = 0.0` over the first
///   `period_count` entries of `line_values`, giving exact `[min, max]` for varying lines and a
///   non-degenerate symmetric span for flat constant lines.
///
/// # Errors
/// - [`LayoutError::EmptyInput`] if `period_count == 0`.
/// - [`LayoutError::InvalidValue`] if any finite segment value within `0..period_count` is negative.
/// - [`LayoutError::NonFinite`] if a column's cumulative stack total overflows `f64`.
pub fn stacked_bar_line_layout(
    period_count: usize,
    series_values: &[&[f64]],
    line_values: &[Option<f64>],
) -> Result<StackedBarLineLayout, LayoutError> {
    if period_count == 0 {
        return Err(LayoutError::EmptyInput {
            field: "period_count",
        });
    }

    let mut columns = Vec::with_capacity(period_count);
    let mut max_bar_total = 0.0_f64;

    for period_index in 0..period_count {
        let mut segments = Vec::new();
        let mut running = 0.0_f64;

        for (series_index, series) in series_values.iter().enumerate() {
            let Some(&raw) = series.get(period_index) else {
                continue;
            };
            if !raw.is_finite() {
                continue;
            }
            if raw < 0.0 {
                return Err(LayoutError::InvalidValue {
                    field: "series_values",
                    reason: "stacked bar values must be non-negative",
                });
            }
            let value = normalize_zero(raw);
            if value == 0.0 {
                continue;
            }
            let y0 = running;
            let y1 = running + value;
            if !y1.is_finite() {
                return Err(LayoutError::NonFinite { field: "total" });
            }
            segments.push(StackedSegment {
                series_index,
                y0,
                y1,
                value,
            });
            running = y1;
        }

        let total = normalize_zero(running);
        max_bar_total = max_bar_total.max(total);
        columns.push(StackedColumn {
            period_index,
            total,
            segments,
        });
    }

    let line_slice = &line_values[..line_values.len().min(period_count)];
    let line_range = padded_range(line_slice, 0.0);

    Ok(StackedBarLineLayout {
        columns,
        max_bar_total,
        line_range,
    })
}

/// One ranked bar entry for peer comparison or rating distribution views.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RankBar {
    /// Original index of this item in the input `values` slice.
    pub index: usize,
    /// One-based rank in sorted order (tied finite values share a competition rank).
    pub rank: usize,
    /// Finite numeric value (`None` for missing or non-finite inputs).
    pub value: Option<f64>,
    /// Normalized bar width ratio in `0.0..=1.0` relative to the largest finite magnitude.
    pub ratio: f64,
}

/// Ranks `values` and computes normalized `0.0..=1.0` width ratios against maximum magnitude.
///
/// - Finite values are sorted ascending when `ascending == true` or descending when
///   `ascending == false`, breaking ties by original input `index` ascending.
/// - Missing (`None`) and non-finite (`NaN`, infinite) values are normalized to `value: None`,
///   placed last in original index order, and assigned `ratio: 0.0`.
/// - Ranks are 1-based competition ranks: tied finite values receive the same rank, and the next
///   distinct value receives its 1-based sorted position.
/// - Ratios divide `|value|` by the maximum `|value|` across all finite inputs (`0.0` when all
///   finite values are `0.0`).
#[must_use]
pub fn rank_bars(values: &[Option<f64>], ascending: bool) -> Vec<RankBar> {
    if values.is_empty() {
        return Vec::new();
    }

    let mut entries: Vec<(usize, Option<f64>)> = values
        .iter()
        .enumerate()
        .map(|(index, v)| {
            let finite = v.filter(|x| x.is_finite()).map(normalize_zero);
            (index, finite)
        })
        .collect();

    entries.sort_by(|&(idx_a, val_a), &(idx_b, val_b)| match (val_a, val_b) {
        (Some(a), Some(b)) => {
            let ord = if ascending {
                a.total_cmp(&b)
            } else {
                b.total_cmp(&a)
            };
            ord.then_with(|| idx_a.cmp(&idx_b))
        }
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => idx_a.cmp(&idx_b),
    });

    let max_abs = entries
        .iter()
        .filter_map(|&(_, v)| v.map(f64::abs))
        .fold(0.0_f64, f64::max);

    let mut out = Vec::with_capacity(entries.len());
    let mut prev_finite: Option<f64> = None;
    let mut prev_rank = 0_usize;

    for (pos, (index, value)) in entries.into_iter().enumerate() {
        let rank = match value {
            Some(v) => {
                if prev_finite == Some(v) {
                    prev_rank
                } else {
                    let r = pos + 1;
                    prev_finite = Some(v);
                    prev_rank = r;
                    r
                }
            }
            None => {
                prev_finite = None;
                pos + 1
            }
        };
        let ratio = match value {
            Some(v) if max_abs > 0.0 => normalize_zero((v.abs() / max_abs).clamp(0.0, 1.0)),
            _ => 0.0,
        };
        out.push(RankBar {
            index,
            rank,
            value,
            ratio,
        });
    }

    out
}
