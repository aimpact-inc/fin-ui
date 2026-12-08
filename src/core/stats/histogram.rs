use super::{ReturnSeries, StatsError};

/// A single equal-width bin of a return distribution histogram.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HistogramBin {
    /// Lower edge of the bin (inclusive).
    pub lower: f64,
    /// Upper edge of the bin (exclusive for all bins except the final bin, which is inclusive).
    pub upper: f64,
    /// Number of observations falling in this bin.
    pub count: usize,
    /// Relative frequency (`count / total_count`).
    pub frequency: f64,
}

/// Equal-width histogram of a return series.
#[derive(Debug, Clone, PartialEq)]
pub struct Histogram {
    bins: Vec<HistogramBin>,
    total_count: usize,
    min: f64,
    max: f64,
}

impl Histogram {
    /// Returns the ordered histogram bins from minimum to maximum return.
    pub fn bins(&self) -> &[HistogramBin] {
        &self.bins
    }

    /// Returns the total number of observations binned.
    pub fn total_count(&self) -> usize {
        self.total_count
    }

    /// Returns the minimum observed return.
    pub fn min(&self) -> f64 {
        self.min
    }

    /// Returns the maximum observed return.
    pub fn max(&self) -> f64 {
        self.max
    }
}

/// Computes an equal-width histogram with `bin_count` bins spanning `[min(r), max(r)]`.
///
/// # Definition
/// Bin edges are `e_k = min + (k / B) * (max - min)` for `k = 0..B` with `e_B = max`.
/// Every bin `k < B - 1` covers the half-open interval `[e_k, e_{k+1})`, and the
/// final bin covers the closed interval `[e_{B-1}, e_B]`. This matches the
/// standard equal-width histogram convention (Scott, D. W., 1979, *Biometrika*,
/// 66(3), 605–610; NumPy `numpy.histogram`).
///
/// # Errors
/// - [`StatsError::InvalidParameter`] if `bin_count == 0`.
/// - [`StatsError::ZeroVariance`] if all returns are identical (`min == max`).
pub fn histogram(series: &ReturnSeries, bin_count: usize) -> Result<Histogram, StatsError> {
    if bin_count == 0 {
        return Err(StatsError::InvalidParameter {
            name: "bin_count",
            reason: "must be at least 1",
        });
    }

    let returns = series.returns();
    let mut min = returns[0];
    let mut max = returns[0];
    for &r in &returns[1..] {
        if r < min {
            min = r;
        }
        if r > max {
            max = r;
        }
    }

    let span = max - min;
    if span == 0.0 {
        return Err(StatsError::ZeroVariance {
            context: "histogram",
        });
    }
    if !span.is_finite() {
        return Err(StatsError::InvalidParameter {
            name: "returns",
            reason: "return range overflows f64",
        });
    }

    let mut edges = Vec::with_capacity(bin_count + 1);
    for k in 0..bin_count {
        edges.push(min + (k as f64 / bin_count as f64) * span);
    }
    edges.push(max);

    let mut counts = vec![0_usize; bin_count];
    for &r in returns {
        let idx = edges
            .partition_point(|&edge| edge <= r)
            .saturating_sub(1)
            .min(bin_count - 1);
        counts[idx] += 1;
    }

    let total_count = returns.len();
    let total_f = total_count as f64;
    let bins = counts
        .into_iter()
        .enumerate()
        .map(|(k, count)| HistogramBin {
            lower: edges[k],
            upper: edges[k + 1],
            count,
            frequency: count as f64 / total_f,
        })
        .collect();

    Ok(Histogram {
        bins,
        total_count,
        min,
        max,
    })
}
