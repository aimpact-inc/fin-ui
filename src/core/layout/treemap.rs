//! Squarified treemap layout (Bruls, Huizing, and van Wijk, 2000).

use super::{LayoutError, Rect, require_finite, validate_positive_rect};

/// One item's laid-out rectangle inside a squarified treemap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreemapRect {
    /// Original index of the item in the input `weights` slice.
    pub index: usize,
    /// Original non-negative weight of the item.
    pub value: f64,
    /// Positioned rectangle inside the target bounds.
    pub rect: Rect,
}

#[derive(Debug, Clone, Copy)]
struct WeightedItem {
    index: usize,
    value: f64,
    area: f64,
}

/// Partitions `bounds` into non-overlapping rectangles whose areas are proportional to
/// `weights`, minimizing worst-case rectangle aspect ratios.
///
/// Implements the squarified treemap algorithm from:
/// Mark Bruls, Kees Huizing, and Jarke J. van Wijk (2000), *"Squarified Treemaps"*,
/// in W. de Leeuw & R. van Liere (eds.), *Data Visualization 2000* (Eurographics /
/// IEEE TCVG Symposium on Visualization), Springer, Vienna, pp. 33–42.
///
/// Items with positive weights are sorted in descending order, grouped greedily into
/// strips along the shorter side of the remaining rectangle while the worst aspect ratio
/// `max((w^2 * r_max) / s^2, s^2 / (w^2 * r_min))` does not increase, and laid out to
/// tile `bounds` without overlap. Zero-weight items (when the total weight is positive)
/// receive zero-area rectangles. Results are returned in the original input index order
/// (`result[i].index == i`).
///
/// # Errors
///
/// Returns [`LayoutError`] if `bounds` has non-positive or non-finite dimensions,
/// `weights` is empty, any weight is non-finite or negative, or the total weight is zero
/// or overflows `f64`.
pub fn squarify(weights: &[f64], bounds: Rect) -> Result<Vec<TreemapRect>, LayoutError> {
    validate_positive_rect(bounds, "bounds")?;
    if weights.is_empty() {
        return Err(LayoutError::EmptyInput { field: "weights" });
    }

    let mut total = 0.0_f64;
    for &w in weights {
        require_finite(w, "weights")?;
        if w < 0.0 {
            return Err(LayoutError::InvalidValue {
                field: "weights",
                reason: "weights must be non-negative",
            });
        }
        total += w;
    }
    require_finite(total, "weights")?;
    if total == 0.0 {
        return Err(LayoutError::ZeroTotal { field: "weights" });
    }

    let total_area = bounds.area();
    let mut positive: Vec<WeightedItem> = Vec::with_capacity(weights.len());
    let mut zero_indices: Vec<usize> = Vec::new();

    for (index, &value) in weights.iter().enumerate() {
        if value > 0.0 {
            let area = (value / total) * total_area;
            positive.push(WeightedItem { index, value, area });
        } else {
            zero_indices.push(index);
        }
    }

    // Sort descending by weight with deterministic index tie-breaking.
    positive.sort_by(|a, b| {
        b.value
            .total_cmp(&a.value)
            .then_with(|| a.index.cmp(&b.index))
    });

    let mut out: Vec<TreemapRect> = Vec::with_capacity(weights.len());
    let mut rem = bounds;
    let mut row: Vec<WeightedItem> = Vec::new();
    let mut row_sum = 0.0_f64;

    for item in positive {
        if row.is_empty() {
            row.push(item);
            row_sum = item.area;
            continue;
        }

        let side = rem.width.min(rem.height);
        let cur_worst = worst_aspect_ratio(row[0].area, row[row.len() - 1].area, row_sum, side);
        let next_sum = row_sum + item.area;
        let next_worst = worst_aspect_ratio(row[0].area, item.area, next_sum, side);

        if next_worst <= cur_worst {
            row.push(item);
            row_sum = next_sum;
        } else {
            layout_row(&row, row_sum, &mut rem, false, &mut out);
            row.clear();
            row.push(item);
            row_sum = item.area;
        }
    }

    if !row.is_empty() {
        layout_row(&row, row_sum, &mut rem, true, &mut out);
    }

    for index in zero_indices {
        out.push(TreemapRect {
            index,
            value: 0.0,
            rect: Rect::new(rem.x, rem.y, 0.0, 0.0),
        });
    }

    out.sort_by_key(|r| r.index);
    Ok(out)
}

/// Equation (1) / Section 3 of Bruls, Huizing, van Wijk (2000):
/// worst aspect ratio of a strip of length `side` containing sorted areas with
/// maximum `r_max`, minimum `r_min`, and sum `sum`.
fn worst_aspect_ratio(r_max: f64, r_min: f64, sum: f64, side: f64) -> f64 {
    if side <= 0.0 || sum <= 0.0 || r_min <= 0.0 {
        return f64::INFINITY;
    }
    let w2 = side * side;
    let s2 = sum * sum;
    ((w2 * r_max) / s2).max(s2 / (w2 * r_min))
}

fn layout_row(
    row: &[WeightedItem],
    row_sum: f64,
    rem: &mut Rect,
    is_last: bool,
    out: &mut Vec<TreemapRect>,
) {
    if rem.width >= rem.height {
        // Place a vertical column along the left edge (length = rem.height).
        let strip_w = if is_last {
            rem.width
        } else if rem.height > 0.0 {
            (row_sum / rem.height).min(rem.width)
        } else {
            0.0
        };

        let mut cy = rem.y;
        let end_y = rem.y + rem.height;

        for (k, item) in row.iter().enumerate() {
            let remaining_h = (end_y - cy).max(0.0);
            let h = if k + 1 == row.len() {
                remaining_h
            } else if row_sum > 0.0 {
                (rem.height * (item.area / row_sum)).min(remaining_h)
            } else {
                0.0
            };
            out.push(TreemapRect {
                index: item.index,
                value: item.value,
                rect: Rect::new(rem.x, cy, strip_w, h),
            });
            cy += h;
        }

        rem.x += strip_w;
        rem.width = (rem.width - strip_w).max(0.0);
    } else {
        // Place a horizontal strip along the top edge (length = rem.width).
        let strip_h = if is_last {
            rem.height
        } else if rem.width > 0.0 {
            (row_sum / rem.width).min(rem.height)
        } else {
            0.0
        };

        let mut cx = rem.x;
        let end_x = rem.x + rem.width;

        for (k, item) in row.iter().enumerate() {
            let remaining_w = (end_x - cx).max(0.0);
            let w = if k + 1 == row.len() {
                remaining_w
            } else if row_sum > 0.0 {
                (rem.width * (item.area / row_sum)).min(remaining_w)
            } else {
                0.0
            };
            out.push(TreemapRect {
                index: item.index,
                value: item.value,
                rect: Rect::new(cx, rem.y, w, strip_h),
            });
            cx += w;
        }

        rem.y += strip_h;
        rem.height = (rem.height - strip_h).max(0.0);
    }
}
