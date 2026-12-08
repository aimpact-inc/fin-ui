//! Equity valuation band (P/E band) geometry: `price(t) = EPS(t) × multiple`.

use super::{LayoutError, Point, normalize_zero, require_finite};

/// One earnings-per-share observation at time/x coordinate `t`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EpsPoint {
    pub t: f64,
    pub eps: f64,
}

impl EpsPoint {
    /// Creates a new `(t, eps)` observation.
    #[must_use]
    pub const fn new(t: f64, eps: f64) -> Self {
        Self { t, eps }
    }
}

/// One constant-multiple valuation band polyline `price(t) = EPS(t) × multiple`.
#[derive(Debug, Clone, PartialEq)]
pub struct ValuationBandLine {
    /// Valuation multiple (e.g. `15.0` for a 15× P/E line).
    pub multiple: f64,
    /// Polyline vertices `(t, implied_price)` matching the input `series` order.
    pub points: Vec<Point>,
}

/// Complete geometry of a valuation-band chart in `(t, price)` data coordinates.
#[derive(Debug, Clone, PartialEq)]
pub struct ValuationBandLayout {
    /// One band line per entry in `multiples`, preserving input multiple order.
    pub bands: Vec<ValuationBandLine>,
    /// Minimum implied price across all band points.
    pub min_price: f64,
    /// Maximum implied price across all band points.
    pub max_price: f64,
}

/// Computes implied-price valuation band polylines `price(t) = EPS(t) × multiple` over
/// an EPS time series for each requested valuation multiple.
///
/// Follows standard equity price-multiple valuation-band methodology
/// (Benjamin Graham & David Dodd, 1934, *Security Analysis*; CFA Institute *Equity Asset
/// Valuation*, price-to-earnings multiple identity `P_t = EPS_t × (P/E)`). Because P/E
/// multiples are not meaningful for negative earnings or non-positive multiples, negative
/// `eps` values and multiples `<= 0` are rejected with [`LayoutError::InvalidValue`].
/// Zero `eps` values are permitted and map to implied price `0.0`.
///
/// # Errors
///
/// Returns [`LayoutError`] if `series` or `multiples` is empty, any timestamp, EPS,
/// multiple, or computed implied price is non-finite, timestamps are not non-decreasing,
/// any `eps < 0.0`, or any `multiple <= 0.0`.
pub fn valuation_bands(
    series: &[EpsPoint],
    multiples: &[f64],
) -> Result<ValuationBandLayout, LayoutError> {
    if series.is_empty() {
        return Err(LayoutError::EmptyInput { field: "series" });
    }
    if multiples.is_empty() {
        return Err(LayoutError::EmptyInput { field: "multiples" });
    }

    let mut prev_t: Option<f64> = None;
    for p in series {
        require_finite(p.t, "series.t")?;
        require_finite(p.eps, "series.eps")?;
        if p.eps < 0.0 {
            return Err(LayoutError::InvalidValue {
                field: "series.eps",
                reason: "EPS must be non-negative for P/E valuation bands",
            });
        }
        if let Some(prev) = prev_t
            && p.t < prev
        {
            return Err(LayoutError::InvalidValue {
                field: "series.t",
                reason: "timestamps must be non-decreasing",
            });
        }
        prev_t = Some(p.t);
    }

    for &m in multiples {
        require_finite(m, "multiples")?;
        if m <= 0.0 {
            return Err(LayoutError::InvalidValue {
                field: "multiples",
                reason: "valuation multiples must be strictly positive",
            });
        }
    }

    let mut bands = Vec::with_capacity(multiples.len());
    let mut min_price = f64::INFINITY;
    let mut max_price = f64::NEG_INFINITY;

    for &multiple in multiples {
        let mut points = Vec::with_capacity(series.len());
        for p in series {
            let price = normalize_zero(require_finite(p.eps * multiple, "price")?);
            min_price = min_price.min(price);
            max_price = max_price.max(price);
            points.push(Point::new(normalize_zero(p.t), price));
        }
        bands.push(ValuationBandLine { multiple, points });
    }

    Ok(ValuationBandLayout {
        bands,
        min_price: normalize_zero(min_price),
        max_price: normalize_zero(max_price),
    })
}
