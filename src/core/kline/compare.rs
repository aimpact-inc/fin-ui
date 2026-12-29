//! Other instruments' closes drawn over a chart's bars, each as its change since the first bar on screen.

use std::ops::Range;

use super::bars::Bar;

/// The close of another series at each of `bars`: that of its last point on or before the bar's date, so a day the
/// other market was shut keeps its last close. `None` before the series starts and after its last point.
///
/// `points` are `(date, close)` ascending, their dates written as the bars' are. A close that is not a finite
/// number above zero counts as missing.
#[must_use]
pub fn compare_closes<S: AsRef<str>>(bars: &[Bar], points: &[(S, f64)]) -> Vec<Option<f64>> {
    let points: Vec<(&str, f64)> = points
        .iter()
        .filter(|(_, v)| v.is_finite() && *v > 0.0)
        .map(|(d, v)| (d.as_ref(), *v))
        .collect();
    let last = points.last().map_or("", |p| p.0);
    bars.iter()
        .map(|bar| {
            let date = bar.date.as_str();
            let after = points.partition_point(|p| p.0 <= date);
            (date <= last && after > 0).then(|| points[after - 1].1)
        })
        .collect()
}

/// `closes` over the `visible` bars as prices of the bars' own instrument had it moved alike: the first visible bar's
/// close, changed as `closes` changed since its own first visible value. On a percent axis, which reads from that
/// same close, each line then stands at its own change. Every value outside `visible` is `None`.
pub(super) fn rebased(
    bars: &[Bar],
    visible: &Range<usize>,
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    let start = bars.get(visible.start).map(|b| b.close);
    let first = visible
        .clone()
        .find_map(|i| closes.get(i).copied().flatten());
    let (Some(start), Some(first)) = (start.filter(|v| v.is_finite() && *v > 0.0), first) else {
        return vec![None; closes.len()];
    };
    closes
        .iter()
        .enumerate()
        .map(|(i, v)| {
            v.filter(|_| visible.contains(&i))
                .map(|v| start * v / first)
        })
        .collect()
}
