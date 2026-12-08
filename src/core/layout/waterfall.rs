//! Waterfall (bridge) chart layout: running totals with start, subtotal, end, and per-step up/down bars.

use super::{LayoutError, normalize_zero, require_finite};

/// Input specification for one bar in a financial waterfall (bridge) chart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WaterfallStep {
    /// Starting baseline value at index 0; spans from `0.0` to `value` and initializes
    /// the running total.
    Start(f64),
    /// Incremental change applied to the running total; spans from `prev_total` to
    /// `prev_total + delta`.
    Delta(f64),
    /// Intermediate cumulative bar; spans from `0.0` to the current running total without
    /// modifying the running total.
    Subtotal,
    /// Final cumulative bar (valid only as the last step); spans from `0.0` to the
    /// current running total.
    End,
}

/// Visual classification of a laid-out waterfall bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterfallBarKind {
    Start,
    Up,
    Down,
    Flat,
    Subtotal,
    End,
}

/// Geometry and running-total metadata for one bar in a waterfall chart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterfallBar {
    /// Position of the bar in the input `steps` slice.
    pub index: usize,
    /// Semantic bar role (`Start`, `Up`, `Down`, `Flat`, `Subtotal`, or `End`).
    pub kind: WaterfallBarKind,
    /// Value represented by this bar (baseline for `Start`, signed delta for `Up`/`Down`/`Flat`,
    /// cumulative total for `Subtotal`/`End`).
    pub value: f64,
    /// Origin y-value of the bar (`0.0` for baseline/total bars; previous running total for deltas).
    pub start: f64,
    /// Terminal y-value of the bar (equals `running_total`).
    pub end: f64,
    /// Lower vertical extent `start.min(end)`.
    pub bottom: f64,
    /// Upper vertical extent `start.max(end)`.
    pub top: f64,
    /// Cumulative running total after this step (also the y-coordinate of the connector to the next bar).
    pub running_total: f64,
}

/// Complete vertical geometry of a waterfall chart in data coordinates.
#[derive(Debug, Clone, PartialEq)]
pub struct WaterfallLayout {
    pub bars: Vec<WaterfallBar>,
    /// Minimum vertical coordinate across all bars (`min(bar.bottom)`).
    pub min_value: f64,
    /// Maximum vertical coordinate across all bars (`max(bar.top)`).
    pub max_value: f64,
    /// Final cumulative running total after the last step.
    pub final_total: f64,
}

/// Computes running-total waterfall bars from a sequence of [`WaterfallStep`]s.
///
/// Follows the standard corporate-finance bridge / waterfall convention (variance bridge
/// analysis):
/// - Baseline (`Start`), `Subtotal`, and `End` bars anchor at `0.0` and extend to the
///   running total `T_k`, spanning `[min(0, T_k), max(0, T_k)]`.
/// - Incremental `Delta(d_k)` bars float from `T_{k-1}` to `T_k = T_{k-1} + d_k`, spanning
///   `[min(T_{k-1}, T_k), max(T_{k-1}, T_k)]` and classified as `Up` (`d_k > 0`),
///   `Down` (`d_k < 0`), or `Flat` (`d_k == 0`).
///
/// Signed (positive, zero, and negative) starts, deltas, and running totals are supported,
/// including steps that cross zero.
///
/// # Errors
///
/// Returns [`LayoutError`] if `steps` is empty, any value or intermediate running total is
/// non-finite, `Start` appears after index `0`, or `End` appears before the final index.
pub fn waterfall_layout(steps: &[WaterfallStep]) -> Result<WaterfallLayout, LayoutError> {
    if steps.is_empty() {
        return Err(LayoutError::EmptyInput { field: "steps" });
    }

    let mut bars = Vec::with_capacity(steps.len());
    let mut running = 0.0_f64;
    let mut min_value = f64::INFINITY;
    let mut max_value = f64::NEG_INFINITY;

    for (index, &step) in steps.iter().enumerate() {
        let bar = match step {
            WaterfallStep::Start(v) => {
                if index != 0 {
                    return Err(LayoutError::InvalidValue {
                        field: "steps",
                        reason: "Start step is only valid at index 0",
                    });
                }
                let v = normalize_zero(require_finite(v, "start")?);
                running = v;
                WaterfallBar {
                    index,
                    kind: WaterfallBarKind::Start,
                    value: v,
                    start: 0.0,
                    end: v,
                    bottom: 0.0_f64.min(v),
                    top: 0.0_f64.max(v),
                    running_total: running,
                }
            }
            WaterfallStep::Delta(d) => {
                let d = normalize_zero(require_finite(d, "delta")?);
                let prev = running;
                let next = normalize_zero(require_finite(prev + d, "running_total")?);
                let kind = if d > 0.0 {
                    WaterfallBarKind::Up
                } else if d < 0.0 {
                    WaterfallBarKind::Down
                } else {
                    WaterfallBarKind::Flat
                };
                running = next;
                WaterfallBar {
                    index,
                    kind,
                    value: d,
                    start: prev,
                    end: next,
                    bottom: prev.min(next),
                    top: prev.max(next),
                    running_total: running,
                }
            }
            WaterfallStep::Subtotal => WaterfallBar {
                index,
                kind: WaterfallBarKind::Subtotal,
                value: running,
                start: 0.0,
                end: running,
                bottom: 0.0_f64.min(running),
                top: 0.0_f64.max(running),
                running_total: running,
            },
            WaterfallStep::End => {
                if index + 1 != steps.len() {
                    return Err(LayoutError::InvalidValue {
                        field: "steps",
                        reason: "End step is only valid as the final step",
                    });
                }
                WaterfallBar {
                    index,
                    kind: WaterfallBarKind::End,
                    value: running,
                    start: 0.0,
                    end: running,
                    bottom: 0.0_f64.min(running),
                    top: 0.0_f64.max(running),
                    running_total: running,
                }
            }
        };

        min_value = min_value.min(bar.bottom);
        max_value = max_value.max(bar.top);
        bars.push(bar);
    }

    Ok(WaterfallLayout {
        bars,
        min_value: normalize_zero(min_value),
        max_value: normalize_zero(max_value),
        final_total: normalize_zero(running),
    })
}

/// Convenience builder for the common `[Start(start), Delta(d_0), ..., Delta(d_{n-1}), End]`
/// bridge layout. Delegates directly to [`waterfall_layout`].
pub fn waterfall_from_deltas(start: f64, deltas: &[f64]) -> Result<WaterfallLayout, LayoutError> {
    let mut steps = Vec::with_capacity(deltas.len() + 2);
    steps.push(WaterfallStep::Start(start));
    for &d in deltas {
        steps.push(WaterfallStep::Delta(d));
    }
    steps.push(WaterfallStep::End);
    waterfall_layout(&steps)
}
