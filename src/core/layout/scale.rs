//! Linear and logarithmic axis scales with Heckbert "nice" tick generation.

use super::{LayoutError, normalize_zero, require_finite};

/// Common interface for 1D continuous chart scales mapping data domain to visual range.
pub trait Scale {
    /// Input data domain `(d0, d1)`.
    fn domain(&self) -> (f64, f64);

    /// Output visual range `(r0, r1)`.
    fn range(&self) -> (f64, f64);

    /// Maps a domain value into the output range.
    fn map(&self, value: f64) -> Result<f64, LayoutError>;

    /// Inverts a range position back into the data domain.
    fn invert(&self, position: f64) -> Result<f64, LayoutError>;

    /// Generates human-readable axis ticks within the scale's domain.
    fn ticks(&self, target_ticks: usize) -> Result<Vec<f64>, LayoutError>;
}

/// Result of Heckbert loose-label tick generation over a linear interval.
#[derive(Debug, Clone, PartialEq)]
pub struct NiceTicks {
    /// Lower nice bound (`<= min(domain)`), or `min(domain)` itself when the nice bound lies past `-f64::MAX`.
    pub min: f64,
    /// Upper nice bound (`>= max(domain)`), or `max(domain)` itself when the nice bound lies past `f64::MAX`.
    pub max: f64,
    /// Step spacing of the form `{1, 2, 5} × 10^k` (`0.0` when `min == max`).
    pub step: f64,
    /// Tick values from `min` to `max` (reversed when input `min > max`).
    pub ticks: Vec<f64>,
}

/// Computes a "nice" number approximately equal to `value`, with mantissa in `{1, 2, 5}`
/// (or `10`, i.e., `1 × 10^(k+1)`).
///
/// Implements `nicenum(x, round)` from Paul S. Heckbert (1990), *"Nice Numbers for Graph
/// Labels"*, in Andrew S. Glassner (ed.), *Graphics Gems*, Academic Press, pp. 61–63.
///
/// - When `round` is `true`, rounds `value` to the nearest nice number using thresholds
///   `1.5`, `3.0`, and `7.0` (used for tick spacing).
/// - When `round` is `false`, takes the ceiling nice number using thresholds `1.0`, `2.0`,
///   and `5.0` (used for nice range extents).
pub fn nice_number(value: f64, round: bool) -> Result<f64, LayoutError> {
    require_finite(value, "value")?;
    if value <= 0.0 {
        return Err(LayoutError::InvalidValue {
            field: "value",
            reason: "must be positive",
        });
    }
    let (mantissa, exp) = nice_step_components(value, round);
    let result = scaled_decimal(i128::from(mantissa), exp);
    require_finite(result, "nice_number")
}

/// Generates "loose" nice axis bounds and tick marks with spacing `d ∈ {1, 2, 5} × 10^k`.
///
/// Implements `loose_label(min, max, ntick)` from Paul S. Heckbert (1990), *"Nice Numbers
/// for Graph Labels"*, in Andrew S. Glassner (ed.), *Graphics Gems*, Academic Press,
/// pp. 61–63:
/// - `range = nicenum(hi - lo, false)`
/// - `step = nicenum(range / (target_ticks - 1), true)`
/// - `nice_min = floor(lo / step) * step`
/// - `nice_max = ceil(hi / step) * step`
///
/// Any two finite endpoints have ticks, even when `hi - lo` overflows f64: a step past `f64::MAX` steps down the
/// `1/2/5` ladder, and a loose bound past `±f64::MAX` is replaced by the domain's own end.
///
/// When `min == max`, returns a single tick `[min]` with `step = 0.0`.
/// When `min > max`, `ticks` are returned in descending order while `NiceTicks::min <= NiceTicks::max`.
pub fn nice_linear_ticks(
    min: f64,
    max: f64,
    target_ticks: usize,
) -> Result<NiceTicks, LayoutError> {
    require_finite(min, "min")?;
    require_finite(max, "max")?;
    if target_ticks < 2 {
        return Err(LayoutError::InvalidValue {
            field: "target_ticks",
            reason: "must be at least 2",
        });
    }

    if min == max {
        let v = normalize_zero(min);
        return Ok(NiceTicks {
            min: v,
            max: v,
            step: 0.0,
            ticks: vec![v],
        });
    }

    let reversed = min > max;
    let (lo, hi) = if reversed { (max, min) } else { (min, max) };
    let (step_m, step_k) = heckbert_step(lo, hi, target_ticks);
    let step = scaled_decimal(i128::from(step_m), step_k);
    if step <= 0.0 {
        return Err(LayoutError::NonFinite { field: "step" });
    }

    let mut ticks = generate_step_ticks(lo, hi, step_m, step_k, step, true)?;
    let nice_min = ticks.first().copied().unwrap_or(lo);
    let nice_max = ticks.last().copied().unwrap_or(hi);
    if reversed {
        ticks.reverse();
    }

    Ok(NiceTicks {
        min: nice_min,
        max: nice_max,
        step,
        ticks,
    })
}

/// Generates human-readable tick marks for a positive logarithmic interval `[min, max]`.
///
/// For base 10, selects the nicest decade subdivision from powers of 10 (`1 × 10^k`),
/// Heckbert-style `1/2/5 × 10^k` sub-ticks, or integer decade ticks `1..9 × 10^k` whose
/// count best matches `target_ticks`. When the span spans many decades, strides integer
/// exponents using Heckbert (1990) nice numbers. When the span is narrower than a single
/// decade (common on log-scaled financial price axes), falls back to Heckbert linear
/// `1/2/5 × 10^k` ticks within `[min, max]`.
///
/// When `min == max`, returns `[min]`. When `min > max`, returns ticks in descending order.
pub fn nice_log_ticks(
    min: f64,
    max: f64,
    base: f64,
    target_ticks: usize,
) -> Result<Vec<f64>, LayoutError> {
    require_finite(min, "min")?;
    require_finite(max, "max")?;
    require_finite(base, "base")?;
    if min <= 0.0 || max <= 0.0 {
        return Err(LayoutError::InvalidValue {
            field: "domain",
            reason: "logarithmic domain endpoints must be strictly positive",
        });
    }
    if base <= 1.0 {
        return Err(LayoutError::InvalidValue {
            field: "base",
            reason: "logarithm base must be greater than 1",
        });
    }
    if target_ticks < 2 {
        return Err(LayoutError::InvalidValue {
            field: "target_ticks",
            reason: "must be at least 2",
        });
    }

    if min == max {
        return Ok(vec![min]);
    }

    let reversed = min > max;
    let (lo, hi) = if reversed { (max, min) } else { (min, max) };

    let ln_base = base.ln();
    let is_base_10 = (base - 10.0).abs() <= 1e-12;
    let e_min = (lo.ln() / ln_base).floor() as i32;
    let e_max = (hi.ln() / ln_base).ceil() as i32;
    let scan_min = e_min.saturating_sub(1);
    let scan_max = e_max.saturating_add(1);

    let pow_base = |exp: i32| -> f64 {
        if is_base_10 {
            scaled_decimal(1, exp)
        } else {
            base.powi(exp)
        }
    };

    let exponent_span = f64::from(e_max) - f64::from(e_min);
    let mut ticks = if exponent_span >= (target_ticks as f64) {
        // Multi-decade span: stride integer exponents via Heckbert nice step >= 1.
        let exp_nice = nice_linear_ticks(f64::from(e_min), f64::from(e_max), target_ticks)?;
        let stride = (exp_nice.step.round() as i32).max(1);
        let first_exp = div_ceil_i32(e_min, stride) * stride;
        let mut out = Vec::new();
        let mut e = first_exp;
        while e <= e_max {
            let v = pow_base(e);
            if v.is_finite() && v >= lo && v <= hi {
                out.push(v);
            }
            match e.checked_add(stride) {
                Some(next) => e = next,
                None => break,
            }
        }
        out
    } else if is_base_10 {
        let candidates: &[&[u8]] = &[&[1], &[1, 2, 5], &[1, 2, 3, 4, 5, 6, 7, 8, 9]];
        let mut best: Vec<f64> = Vec::new();
        let mut best_diff = usize::MAX;

        for &multipliers in candidates {
            let mut candidate = Vec::new();
            for exp in scan_min..=scan_max {
                for &m in multipliers {
                    let v = scaled_decimal(i128::from(m), exp);
                    if v.is_finite() && v >= lo && v <= hi {
                        candidate.push(v);
                    }
                }
            }
            if candidate.len() >= 2 {
                let diff = candidate.len().abs_diff(target_ticks);
                if diff < best_diff {
                    best_diff = diff;
                    best = candidate;
                }
            }
        }
        best
    } else {
        let mut out = Vec::new();
        for exp in scan_min..=scan_max {
            let v = pow_base(exp);
            if v.is_finite() && v >= lo && v <= hi {
                out.push(v);
            }
        }
        out
    };

    if ticks.len() < 2 {
        // Narrow sub-decade span: use Heckbert linear nice ticks within [lo, hi].
        let linear = ticks_inside_domain(lo, hi, target_ticks)?;
        ticks = linear.into_iter().filter(|&v| v > 0.0).collect();
    }

    if reversed {
        ticks.reverse();
    }
    Ok(ticks)
}

/// A linear 1D scale mapping `domain = (d0, d1)` affinely onto `range = (r0, r1)`.
///
/// Mapping formula:
/// `map(x) = r0 + ((x - d0) / (d1 - d0)) * (r1 - r0)`
///
/// Inverse formula:
/// `invert(y) = d0 + ((y - r0) / (r1 - r0)) * (d1 - d0)`
///
/// Both ascending (`d0 < d1`) and descending (`d0 > d1`, or screen-space inverted Y
/// `r0 > r1`) intervals are supported.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinearScale {
    domain: (f64, f64),
    range: (f64, f64),
}

impl LinearScale {
    /// Creates a new linear scale after validating finite, non-degenerate endpoints.
    ///
    /// The domain endpoints may lie more than `f64::MAX` apart; `map` and `invert` then work on their halves.
    pub fn new(domain: (f64, f64), range: (f64, f64)) -> Result<Self, LayoutError> {
        require_finite(domain.0, "domain.0")?;
        require_finite(domain.1, "domain.1")?;
        require_finite(range.0, "range.0")?;
        require_finite(range.1, "range.1")?;
        if domain.0 == domain.1 {
            return Err(LayoutError::DegenerateSpan { field: "domain" });
        }
        if range.0 == range.1 {
            return Err(LayoutError::DegenerateSpan { field: "range" });
        }
        if !(range.1 - range.0).is_finite() {
            return Err(LayoutError::InvalidValue {
                field: "range",
                reason: "span overflows f64",
            });
        }
        Ok(Self { domain, range })
    }

    /// Returns a copy of this scale whose domain is expanded to Heckbert (1990) nice bounds,
    /// preserving domain direction.
    pub fn nice(&self, target_ticks: usize) -> Result<Self, LayoutError> {
        let nice = nice_linear_ticks(self.domain.0, self.domain.1, target_ticks)?;
        let new_domain = if self.domain.0 <= self.domain.1 {
            (nice.min, nice.max)
        } else {
            (nice.max, nice.min)
        };
        Self::new(new_domain, self.range)
    }

    /// Input data domain `(d0, d1)`.
    #[must_use]
    pub const fn domain(&self) -> (f64, f64) {
        self.domain
    }

    /// Output visual range `(r0, r1)`.
    #[must_use]
    pub const fn range(&self) -> (f64, f64) {
        self.range
    }

    /// Maps a finite domain value to the range.
    pub fn map(&self, value: f64) -> Result<f64, LayoutError> {
        require_finite(value, "value")?;
        if value == self.domain.0 {
            return Ok(normalize_zero(self.range.0));
        }
        if value == self.domain.1 {
            return Ok(normalize_zero(self.range.1));
        }
        let (d0, d1) = self.domain;
        let span = d1 - d0;
        let t = if span.is_finite() {
            (value - d0) / span
        } else {
            // The same ratio on halves, whose difference is finite. Halving only here keeps subnormal domains exact.
            (value / 2.0 - d0 / 2.0) / (d1 / 2.0 - d0 / 2.0)
        };
        let out = self.range.0 + t * (self.range.1 - self.range.0);
        require_finite(out, "mapped_value").map(normalize_zero)
    }

    /// Inverts a finite range position back into the domain.
    pub fn invert(&self, position: f64) -> Result<f64, LayoutError> {
        require_finite(position, "position")?;
        if position == self.range.0 {
            return Ok(normalize_zero(self.domain.0));
        }
        if position == self.range.1 {
            return Ok(normalize_zero(self.domain.1));
        }
        let u = (position - self.range.0) / (self.range.1 - self.range.0);
        let (d0, d1) = self.domain;
        let span = d1 - d0;
        let out = if span.is_finite() {
            d0 + u * span
        } else {
            2.0 * (d0 / 2.0 + u * (d1 / 2.0 - d0 / 2.0))
        };
        require_finite(out, "inverted_value").map(normalize_zero)
    }

    /// Returns nice `1/2/5 × 10^k` ticks contained within `[min(d0, d1), max(d0, d1)]`,
    /// ordered in the direction of `domain`.
    pub fn ticks(&self, target_ticks: usize) -> Result<Vec<f64>, LayoutError> {
        let reversed = self.domain.0 > self.domain.1;
        let (lo, hi) = if reversed {
            (self.domain.1, self.domain.0)
        } else {
            (self.domain.0, self.domain.1)
        };
        let mut ticks = ticks_inside_domain(lo, hi, target_ticks)?;
        if reversed {
            ticks.reverse();
        }
        Ok(ticks)
    }
}

impl Scale for LinearScale {
    fn domain(&self) -> (f64, f64) {
        LinearScale::domain(self)
    }

    fn range(&self) -> (f64, f64) {
        LinearScale::range(self)
    }

    fn map(&self, value: f64) -> Result<f64, LayoutError> {
        LinearScale::map(self, value)
    }

    fn invert(&self, position: f64) -> Result<f64, LayoutError> {
        LinearScale::invert(self, position)
    }

    fn ticks(&self, target_ticks: usize) -> Result<Vec<f64>, LayoutError> {
        LinearScale::ticks(self, target_ticks)
    }
}

/// A logarithmic 1D scale mapping strictly positive `domain = (d0, d1)` onto `range = (r0, r1)`.
///
/// Mapping formula (independent of base `b > 1`):
/// `map(x) = r0 + ((ln(x) - ln(d0)) / (ln(d1) - ln(d0))) * (r1 - r0)` for `x > 0`.
///
/// Inverse formula:
/// `invert(y) = exp(ln(d0) + ((y - r0) / (r1 - r0)) * (ln(d1) - ln(d0)))`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogScale {
    domain: (f64, f64),
    range: (f64, f64),
    base: f64,
    ln_d0: f64,
    ln_d1: f64,
}

impl LogScale {
    /// Creates a new base-10 logarithmic scale.
    pub fn new(domain: (f64, f64), range: (f64, f64)) -> Result<Self, LayoutError> {
        Self::with_base(domain, range, 10.0)
    }

    /// Creates a new logarithmic scale with a custom `base > 1.0`.
    pub fn with_base(
        domain: (f64, f64),
        range: (f64, f64),
        base: f64,
    ) -> Result<Self, LayoutError> {
        require_finite(domain.0, "domain.0")?;
        require_finite(domain.1, "domain.1")?;
        require_finite(range.0, "range.0")?;
        require_finite(range.1, "range.1")?;
        require_finite(base, "base")?;

        if domain.0 <= 0.0 || domain.1 <= 0.0 {
            return Err(LayoutError::InvalidValue {
                field: "domain",
                reason: "logarithmic domain endpoints must be strictly positive",
            });
        }
        if domain.0 == domain.1 {
            return Err(LayoutError::DegenerateSpan { field: "domain" });
        }
        if range.0 == range.1 {
            return Err(LayoutError::DegenerateSpan { field: "range" });
        }
        if !(range.1 - range.0).is_finite() {
            return Err(LayoutError::InvalidValue {
                field: "range",
                reason: "span overflows f64",
            });
        }
        if base <= 1.0 {
            return Err(LayoutError::InvalidValue {
                field: "base",
                reason: "logarithm base must be greater than 1",
            });
        }

        let ln_d0 = domain.0.ln();
        let ln_d1 = domain.1.ln();
        if !ln_d0.is_finite() || !ln_d1.is_finite() || !(ln_d1 - ln_d0).is_finite() {
            return Err(LayoutError::NonFinite { field: "domain" });
        }

        Ok(Self {
            domain,
            range,
            base,
            ln_d0,
            ln_d1,
        })
    }

    /// Returns a copy of this scale with domain snapped outward to integer powers of `base`,
    /// preserving domain direction.
    pub fn nice(&self) -> Result<Self, LayoutError> {
        let reversed = self.domain.0 > self.domain.1;
        let (lo, hi) = if reversed {
            (self.domain.1, self.domain.0)
        } else {
            (self.domain.0, self.domain.1)
        };
        let ln_base = self.base.ln();
        let mut e_min = (lo.ln() / ln_base).floor() as i32;
        let mut e_max = (hi.ln() / ln_base).ceil() as i32;
        let is_base_10 = (self.base - 10.0).abs() <= 1e-12;
        let pow_base = |exp: i32| {
            if is_base_10 {
                scaled_decimal(1, exp)
            } else {
                self.base.powi(exp)
            }
        };
        while pow_base(e_min) > lo {
            e_min = e_min.saturating_sub(1);
        }
        while pow_base(e_max) < hi {
            e_max = e_max.saturating_add(1);
        }
        if e_min == e_max {
            e_max = e_max.saturating_add(1);
        }
        let nice_lo = pow_base(e_min);
        let nice_hi = pow_base(e_max);
        let new_domain = if reversed {
            (nice_hi, nice_lo)
        } else {
            (nice_lo, nice_hi)
        };
        Self::with_base(new_domain, self.range, self.base)
    }

    /// Input data domain `(d0, d1)`.
    #[must_use]
    pub const fn domain(&self) -> (f64, f64) {
        self.domain
    }

    /// Output visual range `(r0, r1)`.
    #[must_use]
    pub const fn range(&self) -> (f64, f64) {
        self.range
    }

    /// Logarithm base used for tick generation and `nice()`.
    #[must_use]
    pub const fn base(&self) -> f64 {
        self.base
    }

    /// Maps a strictly positive finite domain value into the range.
    pub fn map(&self, value: f64) -> Result<f64, LayoutError> {
        require_finite(value, "value")?;
        if value <= 0.0 {
            return Err(LayoutError::InvalidValue {
                field: "value",
                reason: "logarithmic input value must be strictly positive",
            });
        }
        if value == self.domain.0 {
            return Ok(normalize_zero(self.range.0));
        }
        if value == self.domain.1 {
            return Ok(normalize_zero(self.range.1));
        }
        let t = (value.ln() - self.ln_d0) / (self.ln_d1 - self.ln_d0);
        let out = self.range.0 + t * (self.range.1 - self.range.0);
        require_finite(out, "mapped_value").map(normalize_zero)
    }

    /// Inverts a finite range position back into a strictly positive domain value.
    pub fn invert(&self, position: f64) -> Result<f64, LayoutError> {
        require_finite(position, "position")?;
        if position == self.range.0 {
            return Ok(self.domain.0);
        }
        if position == self.range.1 {
            return Ok(self.domain.1);
        }
        let u = (position - self.range.0) / (self.range.1 - self.range.0);
        let ln_val = self.ln_d0 + u * (self.ln_d1 - self.ln_d0);
        if !ln_val.is_finite() {
            return Err(LayoutError::NonFinite {
                field: "inverted_value",
            });
        }
        let val = ln_val.exp();
        if !val.is_finite() {
            return Err(LayoutError::NonFinite {
                field: "inverted_value",
            });
        }
        if val <= 0.0 {
            return Err(LayoutError::InvalidValue {
                field: "position",
                reason: "inverted value underflowed to zero",
            });
        }
        Ok(val)
    }

    /// Returns nice logarithmic ticks within the scale's domain.
    pub fn ticks(&self, target_ticks: usize) -> Result<Vec<f64>, LayoutError> {
        nice_log_ticks(self.domain.0, self.domain.1, self.base, target_ticks)
    }
}

impl Scale for LogScale {
    fn domain(&self) -> (f64, f64) {
        LogScale::domain(self)
    }

    fn range(&self) -> (f64, f64) {
        LogScale::range(self)
    }

    fn map(&self, value: f64) -> Result<f64, LayoutError> {
        LogScale::map(self, value)
    }

    fn invert(&self, position: f64) -> Result<f64, LayoutError> {
        LogScale::invert(self, position)
    }

    fn ticks(&self, target_ticks: usize) -> Result<Vec<f64>, LayoutError> {
        LogScale::ticks(self, target_ticks)
    }
}

/// Decomposes Heckbert's `nicenum(x, round)` into `(mantissa, exp)` with `mantissa ∈ {1, 2, 5}`.
fn nice_step_components(value: f64, round: bool) -> (u8, i32) {
    let exp = value.log10().floor() as i32;
    let frac = if exp >= 0 {
        if exp <= 308 {
            value / 10_f64.powi(exp)
        } else {
            (value / 1e300) / 10_f64.powi(exp - 300)
        }
    } else if -exp <= 308 {
        value * 10_f64.powi(-exp)
    } else {
        (value * 1e300) * 10_f64.powi(-exp - 300)
    };

    let (m, exp_adj) = if round {
        if frac < 1.5 {
            (1, 0)
        } else if frac < 3.0 {
            (2, 0)
        } else if frac < 7.0 {
            (5, 0)
        } else {
            (1, 1)
        }
    } else if frac <= 1.0 {
        (1, 0)
    } else if frac <= 2.0 {
        (2, 0)
    } else if frac <= 5.0 {
        (5, 0)
    } else {
        (1, 1)
    };

    (m, exp + exp_adj)
}

/// Heckbert's `nicenum(hi - lo, round)` as `(mantissa, exp)`, for `lo < hi`.
///
/// Two finite endpoints can lie more than `f64::MAX` apart; that span is read as ten times `hi/10 - lo/10`, which is
/// always finite.
fn span_step_components(lo: f64, hi: f64, round: bool) -> (u8, i32) {
    let span = hi - lo;
    if span.is_finite() {
        return nice_step_components(span, round);
    }
    let (m, k) = nice_step_components(hi / 10.0 - lo / 10.0, round);
    (m, k + 1)
}

/// Heckbert's tick step over `[lo, hi]`, `nicenum(nicenum(hi - lo, false) / (target_ticks - 1), true)`, as
/// `(mantissa, exp)` whose value `mantissa × 10^exp` is finite.
///
/// The nice range stays in its decimal parts, so a range past `f64::MAX` still divides. A step past `f64::MAX` (a
/// domain near `±f64::MAX` over few ticks) steps down the `1/2/5` ladder to the largest finite one.
fn heckbert_step(lo: f64, hi: f64, target_ticks: usize) -> (u8, i32) {
    let (range_m, range_k) = span_step_components(lo, hi, false);
    let (m, k) = nice_step_components(f64::from(range_m) / ((target_ticks - 1) as f64), true);
    let (mut m, mut k) = (m, k + range_k);
    while !scaled_decimal(i128::from(m), k).is_finite() {
        (m, k) = step_down(m, k);
    }
    (m, k)
}

fn step_down(mantissa: u8, exp: i32) -> (u8, i32) {
    match mantissa {
        5 => (2, exp),
        2 => (1, exp),
        _ => (5, exp - 1),
    }
}

/// Computes `coeff * 10^exp` with minimal floating-point rounding error.
fn scaled_decimal(coeff: i128, exp: i32) -> f64 {
    if coeff == 0 {
        return 0.0;
    }
    let c = coeff as f64;
    let v = if exp >= 0 {
        if exp <= 308 {
            c * 10_f64.powi(exp)
        } else {
            c * 1e300 * 10_f64.powi(exp - 300)
        }
    } else if -exp <= 308 {
        c / 10_f64.powi(-exp)
    } else {
        (c / 1e300) / 10_f64.powi(-exp - 300)
    };
    normalize_zero(v)
}

/// Generates ticks spaced by `step_m * 10^step_k` covering `[lo, hi]` either loosely
/// (`loose = true`: `first <= lo && last >= hi`) or strictly inside (`loose = false`:
/// `lo <= t <= hi`).
fn generate_step_ticks(
    lo: f64,
    hi: f64,
    step_m: u8,
    step_k: i32,
    step: f64,
    loose: bool,
) -> Result<Vec<f64>, LayoutError> {
    let q_min = if loose {
        (lo / step).floor()
    } else {
        (lo / step).ceil()
    };
    let q_max = if loose {
        (hi / step).ceil()
    } else {
        (hi / step).floor()
    };

    if q_min.abs() < 1e15 && q_max.abs() < 1e15 {
        let m = i128::from(step_m);
        let mut i_min = q_min as i128;
        let mut i_max = q_max as i128;

        if loose {
            while scaled_decimal((i_min + 1) * m, step_k) <= lo {
                i_min += 1;
            }
            while scaled_decimal(i_min * m, step_k) > lo {
                i_min -= 1;
            }
            while scaled_decimal((i_max - 1) * m, step_k) >= hi {
                i_max -= 1;
            }
            while scaled_decimal(i_max * m, step_k) < hi {
                i_max += 1;
            }
        } else {
            while scaled_decimal((i_min - 1) * m, step_k) >= lo {
                i_min -= 1;
            }
            while scaled_decimal(i_min * m, step_k) < lo {
                i_min += 1;
            }
            while scaled_decimal((i_max + 1) * m, step_k) <= hi {
                i_max += 1;
            }
            while scaled_decimal(i_max * m, step_k) > hi {
                i_max -= 1;
            }
        }

        if i_min > i_max {
            return Ok(Vec::new());
        }

        let count = (i_max - i_min + 1) as usize;
        let mut ticks = Vec::with_capacity(count);
        for i in i_min..=i_max {
            let mut v = scaled_decimal(i * m, step_k);
            if loose && !v.is_finite() {
                // A loose end past ±f64::MAX has no value; the domain's own end stands in for it.
                if i == i_min {
                    v = lo;
                } else if i == i_max {
                    v = hi;
                }
            }
            if !v.is_finite() {
                return Err(LayoutError::NonFinite { field: "ticks" });
            }
            if ticks.last().copied() != Some(v) {
                ticks.push(v);
            }
        }
        return Ok(ticks);
    }

    // Extreme-magnitude fallback where |lo / step| exceeds f64 integer precision (2^53).
    let mut ticks = Vec::new();
    let mut v = normalize_zero(q_min * step);
    let end = q_max * step;
    while v <= end + step * 0.5 && ticks.len() < 10_000 {
        if !v.is_finite() {
            return Err(LayoutError::NonFinite { field: "ticks" });
        }
        let include = loose || (v >= lo && v <= hi);
        if include && ticks.last().copied() != Some(v) {
            ticks.push(v);
        }
        let next = normalize_zero(v + step);
        if next <= v {
            break;
        }
        v = next;
    }
    Ok(ticks)
}

/// Generates nice `1/2/5 × 10^k` ticks strictly inside `[lo, hi]`, stepping down in the
/// `1/2/5 × 10^k` sequence if the initial Heckbert step leaves no tick inside `[lo, hi]`.
fn ticks_inside_domain(lo: f64, hi: f64, target_ticks: usize) -> Result<Vec<f64>, LayoutError> {
    if target_ticks < 2 {
        return Err(LayoutError::InvalidValue {
            field: "target_ticks",
            reason: "must be at least 2",
        });
    }
    if lo >= hi {
        return Err(LayoutError::DegenerateSpan { field: "domain" });
    }

    let (mut step_m, mut step_k) = heckbert_step(lo, hi, target_ticks);

    for _ in 0..4 {
        let step = scaled_decimal(i128::from(step_m), step_k);
        if !step.is_finite() || step <= 0.0 {
            break;
        }
        let ticks = generate_step_ticks(lo, hi, step_m, step_k, step, false)?;
        if !ticks.is_empty() {
            return Ok(ticks);
        }
        (step_m, step_k) = step_down(step_m, step_k);
    }

    Ok(vec![normalize_zero(lo), normalize_zero(hi)])
}

fn div_ceil_i32(a: i32, b: i32) -> i32 {
    let q = a / b;
    let r = a % b;
    if r > 0 { q + 1 } else { q }
}
