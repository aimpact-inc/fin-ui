use super::series::validate_aligned;
use super::{ReturnSeries, StatsError};

/// Result of an Ordinary Least Squares (OLS) multi-factor regression with intercept:
/// `r_t = intercept + sum_j beta_j * f_{t,j} + epsilon_t`.
#[derive(Debug, Clone, PartialEq)]
pub struct OlsResult {
    /// Estimated intercept (`alpha`, per-period).
    pub intercept: f64,
    /// Estimated factor loadings (`beta_1 .. beta_k`), aligned with the input factor slice.
    pub betas: Vec<f64>,
    /// Coefficient of determination (`R^2 = 1 - SSR / SST`).
    pub r_squared: f64,
    /// Adjusted coefficient of determination (`1 - (1 - R^2) * (n - 1) / (n - k - 1)`).
    pub adjusted_r_squared: f64,
    /// Unbiased residual standard error (`sqrt(SSR / (n - k - 1))`).
    pub residual_std_error: f64,
    /// Classical OLS standard error of the intercept.
    pub intercept_std_error: f64,
    /// Classical OLS standard errors of each factor loading.
    pub beta_std_errors: Vec<f64>,
    /// Regression residuals (`y_t - y_hat_t`) for each observation.
    pub residuals: Vec<f64>,
    /// Degrees of freedom (`n - k - 1`).
    pub degrees_of_freedom: usize,
}

impl OlsResult {
    /// Returns the t-statistic for the intercept (`intercept / intercept_std_error`),
    /// or `None` if `intercept_std_error == 0.0` (exact noiseless fit).
    pub fn intercept_t_stat(&self) -> Option<f64> {
        if self.intercept_std_error > 0.0 {
            Some(self.intercept / self.intercept_std_error)
        } else {
            None
        }
    }

    /// Returns the t-statistics for each factor loading, or `None` where the
    /// corresponding standard error is zero.
    pub fn beta_t_stats(&self) -> Vec<Option<f64>> {
        self.betas
            .iter()
            .zip(self.beta_std_errors.iter())
            .map(|(&beta, &se)| if se > 0.0 { Some(beta / se) } else { None })
            .collect()
    }
}

/// Regresses `returns` on `factors` with an intercept via Ordinary Least Squares.
///
/// # Definition
/// Solves the linear least-squares problem
/// `min_{alpha, beta} sum_{t=1}^n (r_t - alpha - sum_{j=1}^k beta_j f_{t,j})^2`
/// using Householder QR factorization (`X = Q R`, `R theta = Q^T y`) to preserve
/// numerical conditioning without forming the normal-equation matrix `X^T X`.
/// Coefficient standard errors are computed from `sigma_hat^2 * diag((R^T R)^{-1})`.
///
/// Citations:
/// - Golub, G. H. & Van Loan, C. F. (2013), *Matrix Computations* (4th ed.), Ch. 5
///   (Householder QR for linear least squares).
/// - Fama, E. F. & French, K. R. (1993), "Common risk factors in the returns on
///   stocks and bonds", *Journal of Financial Economics*, 33(1), 3–56.
///
/// # Errors
/// - [`StatsError::EmptySeries`] if `factors` is empty.
/// - [`StatsError::MismatchedLengths`] or [`StatsError::MismatchedDates`] if any
///   factor series is not aligned with `returns`.
/// - [`StatsError::InsufficientData`] if `n <= factors.len() + 1` (requires at
///   least one residual degree of freedom).
/// - [`StatsError::ZeroVariance`] if `returns` has zero variance (`SST == 0`).
/// - [`StatsError::SingularMatrix`] if the design matrix is rank-deficient or
///   factors are collinear (including a constant factor).
pub fn ols_factor_exposures(
    returns: &ReturnSeries,
    factors: &[&ReturnSeries],
) -> Result<OlsResult, StatsError> {
    if factors.is_empty() {
        return Err(StatsError::EmptySeries);
    }
    for factor in factors {
        validate_aligned(returns, factor)?;
    }

    let n = returns.len();
    let k = factors.len();
    let p = k + 1; // intercept + k factors
    if n <= p {
        return Err(StatsError::InsufficientData {
            required: p + 1,
            actual: n,
        });
    }

    let y = returns.returns();
    let mean_y = y.iter().sum::<f64>() / (n as f64);
    let sst: f64 = y.iter().map(|&yi| (yi - mean_y).powi(2)).sum();
    if sst == 0.0 {
        return Err(StatsError::ZeroVariance {
            context: "ols_target",
        });
    }

    // Build column-major design matrix A (n x p): col 0 = intercept (1.0), cols 1..=k = factors.
    let mut cols: Vec<Vec<f64>> = Vec::with_capacity(p);
    cols.push(vec![1.0_f64; n]);
    for factor in factors {
        cols.push(factor.returns().to_vec());
    }

    // Record original column L2 norms for scale-invariant rank detection.
    let col_norms: Vec<f64> = cols
        .iter()
        .map(|col| col.iter().map(|&v| v * v).sum::<f64>().sqrt())
        .collect();
    if col_norms
        .iter()
        .any(|&norm| norm == 0.0 || !norm.is_finite())
    {
        return Err(StatsError::SingularMatrix);
    }

    let mut qty = y.to_vec();

    // In-place Householder QR decomposition.
    for j in 0..p {
        let mut norm_sq = 0.0_f64;
        for &val in &cols[j][j..n] {
            norm_sq += val * val;
        }
        let norm = norm_sq.sqrt();
        if norm == 0.0 || !norm.is_finite() {
            return Err(StatsError::SingularMatrix);
        }

        let head = cols[j][j];
        let alpha = -norm.copysign(head);
        let v0 = head - alpha;
        let v_norm_sq = v0 * v0 + (norm_sq - head * head);
        if v_norm_sq == 0.0 || !v_norm_sq.is_finite() {
            return Err(StatsError::SingularMatrix);
        }

        // Store R[j, j] = alpha; v[0] = v0, v[m] = cols[j][j + m] for m >= 1.
        let mut v = Vec::with_capacity(n - j);
        v.push(v0);
        v.extend_from_slice(&cols[j][(j + 1)..n]);

        cols[j][j] = alpha;
        for entry in &mut cols[j][(j + 1)..n] {
            *entry = 0.0;
        }

        let two_over_v2 = 2.0 / v_norm_sq;

        // Reflect remaining columns j+1..p.
        for col in cols.iter_mut().skip(j + 1) {
            let mut dot = 0.0_f64;
            for (m, &vm) in v.iter().enumerate() {
                dot += vm * col[j + m];
            }
            let scale = two_over_v2 * dot;
            for (m, &vm) in v.iter().enumerate() {
                col[j + m] -= scale * vm;
            }
        }

        // Reflect RHS vector qty.
        let mut dot = 0.0_f64;
        for (m, &vm) in v.iter().enumerate() {
            dot += vm * qty[j + m];
        }
        let scale = two_over_v2 * dot;
        for (m, &vm) in v.iter().enumerate() {
            qty[j + m] -= scale * vm;
        }
    }

    // Scale-invariant rank check on diagonal of R.
    let rank_tol = (n.max(p) as f64) * 1e-12;
    for j in 0..p {
        let diag = cols[j][j].abs();
        if !diag.is_finite() || diag <= col_norms[j] * rank_tol {
            return Err(StatsError::SingularMatrix);
        }
    }

    // Back-substitution for theta: R * theta = qty[0..p].
    let mut theta = vec![0.0_f64; p];
    for j in (0..p).rev() {
        let mut rhs = qty[j];
        for c in (j + 1)..p {
            rhs -= cols[c][j] * theta[c];
        }
        theta[j] = rhs / cols[j][j];
        if !theta[j].is_finite() {
            return Err(StatsError::SingularMatrix);
        }
    }

    let intercept = theta[0];
    let betas = theta[1..].to_vec();

    // Compute residuals directly against original observations.
    let mut residuals = Vec::with_capacity(n);
    let mut ssr = 0.0_f64;
    for (i, &yi) in y.iter().enumerate() {
        let mut y_hat = intercept;
        for (j, factor) in factors.iter().enumerate() {
            y_hat += betas[j] * factor.returns()[i];
        }
        let resid = yi - y_hat;
        residuals.push(resid);
        ssr += resid * resid;
    }

    let dof = n - p;
    let r_squared = (1.0 - ssr / sst).clamp(0.0, 1.0);
    let adjusted_r_squared = 1.0 - (1.0 - r_squared) * ((n - 1) as f64) / (dof as f64);
    let residual_std_error = (ssr / (dof as f64)).sqrt();

    // Compute diag((X^T X)^{-1}) = diag(R^{-1} (R^{-1})^T) via triangular inversion of R.
    let mut r_inv_row_norm_sq = vec![0.0_f64; p];
    let mut u = vec![0.0_f64; p];
    for m in 0..p {
        u[m] = 1.0 / cols[m][m];
        for j in (0..m).rev() {
            let mut sum = 0.0_f64;
            for c in (j + 1)..=m {
                sum += cols[c][j] * u[c];
            }
            u[j] = -sum / cols[j][j];
        }
        for j in 0..=m {
            r_inv_row_norm_sq[j] += u[j] * u[j];
        }
    }

    let intercept_std_error = residual_std_error * r_inv_row_norm_sq[0].sqrt();
    let beta_std_errors = r_inv_row_norm_sq[1..]
        .iter()
        .map(|&v| residual_std_error * v.sqrt())
        .collect();

    Ok(OlsResult {
        intercept,
        betas,
        r_squared,
        adjusted_r_squared,
        residual_std_error,
        intercept_std_error,
        beta_std_errors,
        residuals,
        degrees_of_freedom: dof,
    })
}
