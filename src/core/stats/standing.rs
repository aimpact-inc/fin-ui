use super::StatsError;

/// Checks that `window` is non-empty, that its values are finite, and that `value` is finite.
fn validate(window: &[f64], value: f64) -> Result<(), StatsError> {
    if window.is_empty() {
        return Err(StatsError::EmptySeries);
    }
    if let Some(index) = window.iter().position(|v| !v.is_finite()) {
        return Err(StatsError::NonFiniteValue { index });
    }
    if !value.is_finite() {
        return Err(StatsError::InvalidParameter {
            name: "value",
            reason: "must be finite",
        });
    }
    Ok(())
}

/// The percentile rank of `value` in `window`, in `[0, 100]`: the share of the window below it plus half the share
/// equal to it (the mid-rank definition, so a value equal to every observation ranks 50 and the ranks of a window's
/// own values are symmetric).
///
/// # Errors
/// - [`StatsError::EmptySeries`] if `window` is empty.
/// - [`StatsError::NonFiniteValue`] if an observation is `NaN` or infinite.
/// - [`StatsError::InvalidParameter`] if `value` is not finite.
pub fn percentile_rank(window: &[f64], value: f64) -> Result<f64, StatsError> {
    validate(window, value)?;
    let below = window.iter().filter(|&&v| v < value).count() as f64;
    let equal = window.iter().filter(|&&v| v == value).count() as f64;
    Ok(100.0 * (below + 0.5 * equal) / window.len() as f64)
}

/// The z-score of `value` against `window`: its distance from the window's mean in sample standard deviations
/// (`ddof = 1`, as the volatility statistics use).
///
/// # Errors
/// - [`StatsError::EmptySeries`] if `window` is empty.
/// - [`StatsError::NonFiniteValue`] if an observation is `NaN` or infinite.
/// - [`StatsError::InvalidParameter`] if `value` is not finite.
/// - [`StatsError::InsufficientData`] if `window` has fewer than 2 observations.
/// - [`StatsError::ZeroVariance`] if every observation is the same.
pub fn z_score(window: &[f64], value: f64) -> Result<f64, StatsError> {
    validate(window, value)?;
    let n = window.len();
    if n < 2 {
        return Err(StatsError::InsufficientData {
            required: 2,
            actual: n,
        });
    }
    // Equal observations, not a zero computed variance: their mean carries rounding error (ninety 0.01s sum to
    // 0.9000000000000006), which would leave a spread of ~1e-18 and a z-score in the trillions.
    if window.iter().all(|&v| v == window[0]) {
        return Err(StatsError::ZeroVariance { context: "z_score" });
    }
    let mean = window.iter().sum::<f64>() / n as f64;
    let variance = window.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1) as f64;
    Ok((value - mean) / variance.sqrt())
}
