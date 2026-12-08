use super::metrics::mean_slice;
use super::series::validate_aligned;
use super::{ReturnSeries, StatsError};

/// Symmetric pairwise Pearson correlation matrix over a slice of aligned return series.
#[derive(Debug, Clone, PartialEq)]
pub struct CorrelationMatrix {
    values: Vec<Vec<f64>>,
}

impl CorrelationMatrix {
    /// Returns the dimension `M` of the `M x M` matrix.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Returns `true` if the matrix is empty.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Returns the correlation entry `(i, j)`, or `None` if out of bounds.
    pub fn get(&self, i: usize, j: usize) -> Option<f64> {
        self.values.get(i).and_then(|row| row.get(j)).copied()
    }

    /// Returns the matrix rows as slices.
    pub fn rows(&self) -> &[Vec<f64>] {
        &self.values
    }
}

/// Computes the CAPM beta of `series` relative to `benchmark`.
///
/// # Definition
/// `beta = Cov(r, b) / Var(b) = sum((r_t - r_bar)(b_t - b_bar)) / sum((b_t - b_bar)^2)`.
/// Note that Bessel's factor `1 / (N - 1)` cancels identically between covariance
/// and benchmark variance.
///
/// Citation: Sharpe, W. F. (1964), "Capital Asset Prices: A Theory of Market
/// Equilibrium under Conditions of Risk", *Journal of Finance*, 19(3), 425–442.
///
/// # Errors
/// - [`StatsError::MismatchedLengths`] or [`StatsError::MismatchedDates`] if the
///   two series are not date-aligned.
/// - [`StatsError::InsufficientData`] if fewer than 2 observations are present.
/// - [`StatsError::ZeroVariance`] if `benchmark` has zero variance.
pub fn beta(series: &ReturnSeries, benchmark: &ReturnSeries) -> Result<f64, StatsError> {
    validate_aligned(series, benchmark)?;
    let r = series.returns();
    let b = benchmark.returns();
    if r.len() < 2 {
        return Err(StatsError::InsufficientData {
            required: 2,
            actual: r.len(),
        });
    }
    let mean_r = mean_slice(r);
    let mean_b = mean_slice(b);
    let mut sum_rb = 0.0_f64;
    let mut sum_bb = 0.0_f64;
    for (&ri, &bi) in r.iter().zip(b.iter()) {
        let dr = ri - mean_r;
        let db = bi - mean_b;
        sum_rb += dr * db;
        sum_bb += db * db;
    }
    if sum_bb == 0.0 {
        return Err(StatsError::ZeroVariance {
            context: "beta_benchmark",
        });
    }
    Ok(sum_rb / sum_bb)
}

/// Computes the Pearson product-moment correlation between two aligned return series.
///
/// # Definition
/// `rho = sum((r_t - r_bar)(b_t - b_bar)) / (sqrt(sum((r_t - r_bar)^2)) * sqrt(sum((b_t - b_bar)^2)))`,
/// clamped to `[-1.0, 1.0]` to guard against 1-ULP floating-point overshoot.
///
/// Citation: Pearson, K. (1895), "Notes on Regression and Inheritance in the Case
/// of Two Parents", *Proceedings of the Royal Society of London*, 58, 240–242.
///
/// # Errors
/// - [`StatsError::MismatchedLengths`] or [`StatsError::MismatchedDates`] if the
///   two series are not date-aligned.
/// - [`StatsError::InsufficientData`] if fewer than 2 observations are present.
/// - [`StatsError::ZeroVariance`] if either series has zero variance.
pub fn correlation(series: &ReturnSeries, benchmark: &ReturnSeries) -> Result<f64, StatsError> {
    validate_aligned(series, benchmark)?;
    let r = series.returns();
    let b = benchmark.returns();
    if r.len() < 2 {
        return Err(StatsError::InsufficientData {
            required: 2,
            actual: r.len(),
        });
    }
    let mean_r = mean_slice(r);
    let mean_b = mean_slice(b);
    let mut sum_rr = 0.0_f64;
    let mut sum_bb = 0.0_f64;
    let mut sum_rb = 0.0_f64;
    for (&ri, &bi) in r.iter().zip(b.iter()) {
        let dr = ri - mean_r;
        let db = bi - mean_b;
        sum_rr += dr * dr;
        sum_bb += db * db;
        sum_rb += dr * db;
    }
    if sum_rr == 0.0 {
        return Err(StatsError::ZeroVariance {
            context: "correlation_lhs",
        });
    }
    if sum_bb == 0.0 {
        return Err(StatsError::ZeroVariance {
            context: "correlation_rhs",
        });
    }
    Ok((sum_rb / (sum_rr.sqrt() * sum_bb.sqrt())).clamp(-1.0, 1.0))
}

/// Computes the symmetric `M x M` Pearson correlation matrix across `series`.
///
/// # Definition
/// Entry `(i, j)` is the Pearson correlation between `series[i]` and `series[j]`
/// (Pearson 1895), with exact `1.0` on the diagonal and symmetry `M[i][j] == M[j][i]`.
///
/// # Errors
/// - [`StatsError::EmptySeries`] if `series` is empty.
/// - [`StatsError::MismatchedLengths`] or [`StatsError::MismatchedDates`] if any
///   two series do not share identical dates.
/// - [`StatsError::InsufficientData`] if the series have fewer than 2 observations.
/// - [`StatsError::ZeroVariance`] if any series has zero variance.
pub fn correlation_matrix(series: &[&ReturnSeries]) -> Result<CorrelationMatrix, StatsError> {
    if series.is_empty() {
        return Err(StatsError::EmptySeries);
    }
    let reference = series[0];
    if reference.len() < 2 {
        return Err(StatsError::InsufficientData {
            required: 2,
            actual: reference.len(),
        });
    }
    for s in &series[1..] {
        validate_aligned(reference, s)?;
    }

    let m = series.len();
    let n = reference.len();
    let mut centered: Vec<Vec<f64>> = Vec::with_capacity(m);
    let mut norms: Vec<f64> = Vec::with_capacity(m);

    for s in series {
        let r = s.returns();
        let mean = mean_slice(r);
        let mut c = Vec::with_capacity(n);
        let mut sum_sq = 0.0_f64;
        for &x in r {
            let d = x - mean;
            c.push(d);
            sum_sq += d * d;
        }
        let norm = sum_sq.sqrt();
        if norm == 0.0 {
            return Err(StatsError::ZeroVariance {
                context: "correlation_matrix",
            });
        }
        centered.push(c);
        norms.push(norm);
    }

    let mut values = vec![vec![0.0_f64; m]; m];
    for i in 0..m {
        values[i][i] = 1.0;
        for j in (i + 1)..m {
            let dot: f64 = centered[i]
                .iter()
                .zip(centered[j].iter())
                .map(|(&a, &b)| a * b)
                .sum();
            let corr = (dot / (norms[i] * norms[j])).clamp(-1.0, 1.0);
            values[i][j] = corr;
            values[j][i] = corr;
        }
    }

    Ok(CorrelationMatrix { values })
}
