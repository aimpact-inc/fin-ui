//! HK warrant and CBBC payoff, scenario, residual-settlement and distance-to-call bucket math.
//!
//! Pure computation with no NSH dependency, ported from aiphabee's
//! `derivative-payoff-model.ts` and `derivatives-analytics.tsx`. All monetary values are per
//! derivative unit in the derivative's trading currency; no pricing model, funding cost or
//! bid/ask spread is applied.

/// Kind of HK-listed structured derivative.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarrantKind {
    /// Call warrant (expiry payoff = `max(S - K, 0) * entitlement`).
    CallWarrant,
    /// Put warrant (expiry payoff = `max(K - S, 0) * entitlement`).
    PutWarrant,
    /// Bull CBBC (knocked out when underlying reaches or falls below `call_level`).
    BullCbbc,
    /// Bear CBBC (knocked out when underlying reaches or rises above `call_level`).
    BearCbbc,
}

impl WarrantKind {
    const fn is_cbbc(self) -> bool {
        matches!(self, Self::BullCbbc | Self::BearCbbc)
    }
}

/// Contractual and current-quote terms for a warrant or CBBC payoff calculation.
///
/// Field mapping from aiphabee's `PayoffTerms` (`derivative-payoff-model.ts`):
/// - `kind` ← `kind`
/// - `price` ← `price` (current price per unit, cost basis for P&L)
/// - `strike` ← `strike`
/// - `call_level` ← `callLevel` (CBBC mandatory call level; required for CBBCs)
/// - `entitlement` ← `conversionRatio` (entitlement per unit, e.g. `0.0001` for a 10,000:1 CBBC)
/// - `underlying_price` ← `underlyingPrice` (underlying price the scenario starts from)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PayoffTerms {
    /// Derivative kind.
    pub kind: WarrantKind,
    /// Current price per derivative unit, used as cost basis for P&L.
    pub price: f64,
    /// Strike price or level.
    pub strike: f64,
    /// Mandatory call level for CBBCs (`None` for warrants).
    pub call_level: Option<f64>,
    /// Underlying entitlement per derivative unit (`0.0001` for a 10,000:1 ratio).
    pub entitlement: f64,
    /// Current underlying price or level from which scenarios move.
    pub underlying_price: f64,
}

/// Valuation horizon for [`value_at`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Horizon {
    /// Immediate delta-1 parity move from the current quote (CBBCs only).
    Now,
    /// At expiry (intrinsic value for warrants; delta-1 parity move for CBBCs).
    Expiry,
}

/// Outcome of a deterministic percentage-move scenario on the underlying.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scenario {
    /// Derivative stays live (or warrant evaluated at expiry).
    Live {
        /// Underlying price or level after the move.
        underlying: f64,
        /// Derivative value per unit.
        value: f64,
        /// Percentage P&L relative to `PayoffTerms::price` (`(value / price - 1) * 100`).
        pnl_percent: f64,
    },
    /// CBBC reached its mandatory call level (worst-case P&L is `-100%`).
    Called {
        /// Underlying price or level after the move.
        underlying: f64,
        /// Maximum possible residual value per unit ([`max_residual_value`]).
        residual_max: f64,
        /// Best-case percentage P&L relative to `PayoffTerms::price`
        /// (`(residual_max / price - 1) * 100`).
        pnl_percent_best: f64,
    },
}

/// One CBBC observation for distance-to-call risk bucketing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RiskPoint {
    /// `true` for a bull CBBC, `false` for a bear CBBC.
    pub bull: bool,
    /// Distance from the underlying to the call level, in percent (e.g. `1.5` for `1.5%`).
    pub distance_percent: f64,
    /// Gearing ratio.
    pub gearing: f64,
    /// Trading turnover in the reporting currency (e.g. HKD).
    pub turnover: f64,
}

/// Summary statistics for one half-open `[label_from, label_to)` distance-to-call bucket
/// (`label_to == None` denotes the open-ended top bucket `≥ label_from`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DistanceBucket {
    /// Inclusive lower distance-to-call bound in percent.
    pub label_from: f64,
    /// Exclusive upper distance-to-call bound in percent, or `None` for `≥10%`.
    pub label_to: Option<f64>,
    /// Number of bull CBBCs in the bucket.
    pub bull_count: usize,
    /// Number of bear CBBCs in the bucket.
    pub bear_count: usize,
    /// Sum of bull turnover in the bucket.
    pub bull_turnover: f64,
    /// Sum of bear turnover in the bucket.
    pub bear_turnover: f64,
    /// Median gearing across all points in the bucket (`None` when the bucket is empty).
    pub median_gearing: Option<f64>,
    /// Bucket turnover as a percentage (`0..=100`) of total turnover across all input points
    /// (`None` when total turnover is `<= 0`).
    pub turnover_share_percent: Option<f64>,
}

const DISTANCE_BUCKET_EDGES: [(f64, Option<f64>); 6] = [
    (0.0, Some(1.0)),
    (1.0, Some(2.0)),
    (2.0, Some(3.0)),
    (3.0, Some(5.0)),
    (5.0, Some(10.0)),
    (10.0, None),
];

/// Returns `true` when `t` has finite positive `price`, `strike`, `entitlement` and
/// `underlying_price`, plus a finite positive `call_level` for CBBCs.
#[must_use]
pub fn is_payoff_computable(t: &PayoffTerms) -> bool {
    let positive = |v: f64| v.is_finite() && v > 0.0;
    if !positive(t.price)
        || !positive(t.strike)
        || !positive(t.entitlement)
        || !positive(t.underlying_price)
    {
        return false;
    }
    !t.kind.is_cbbc() || t.call_level.is_some_and(positive)
}

/// Returns `true` when `underlying` has reached or crossed a CBBC's call level
/// (`underlying <= call_level` for a bull, `underlying >= call_level` for a bear).
/// Always `false` for warrants or when `call_level` is `None`.
#[must_use]
pub fn is_called_at(t: &PayoffTerms, underlying: f64) -> bool {
    let Some(call_level) = t.call_level else {
        return false;
    };
    match t.kind {
        WarrantKind::BullCbbc => underlying <= call_level,
        WarrantKind::BearCbbc => underlying >= call_level,
        WarrantKind::CallWarrant | WarrantKind::PutWarrant => false,
    }
}

/// Largest residual value per unit an R-class CBBC can return once called:
/// `|call_level - strike| * entitlement`. Returns `0.0` for warrants or when `call_level` is `None`.
#[must_use]
pub fn max_residual_value(t: &PayoffTerms) -> f64 {
    if !t.kind.is_cbbc() {
        return 0.0;
    }
    let Some(call_level) = t.call_level else {
        return 0.0;
    };
    (call_level - t.strike).abs() * t.entitlement
}

/// Derivative value per unit at `underlying` for `horizon`.
///
/// While live, CBBCs move one-for-one with the underlying through `entitlement`
/// (`max(0, price ± (underlying - underlying_price) * entitlement)`) for both horizons.
/// Warrants at [`Horizon::Expiry`] return intrinsic value `max(0, ±(underlying - strike)) * entitlement`.
/// Returns `None` for warrants at [`Horizon::Now`], which need a pricing model rather than
/// deterministic intrinsic math.
#[must_use]
pub fn value_at(t: &PayoffTerms, underlying: f64, horizon: Horizon) -> Option<f64> {
    match t.kind {
        WarrantKind::BullCbbc => {
            let signed = underlying - t.underlying_price;
            Some((t.price + signed * t.entitlement).max(0.0))
        }
        WarrantKind::BearCbbc => {
            let signed = t.underlying_price - underlying;
            Some((t.price + signed * t.entitlement).max(0.0))
        }
        WarrantKind::CallWarrant => match horizon {
            Horizon::Expiry => Some((underlying - t.strike).max(0.0) * t.entitlement),
            Horizon::Now => None,
        },
        WarrantKind::PutWarrant => match horizon {
            Horizon::Expiry => Some((t.strike - underlying).max(0.0) * t.entitlement),
            Horizon::Now => None,
        },
    }
}

/// Evaluates the scenario where the underlying moves by `move_percent` percent
/// (e.g. `1.0` for `+1%`, `-2.0` for `-2%`).
///
/// CBBCs use [`Horizon::Now`] while live and become [`Scenario::Called`] at or beyond
/// `call_level`; warrants are evaluated at [`Horizon::Expiry`].
#[must_use]
pub fn scenario(t: &PayoffTerms, move_percent: f64) -> Scenario {
    let underlying = t.underlying_price * (1.0 + move_percent / 100.0);
    if is_called_at(t, underlying) {
        let residual_max = max_residual_value(t);
        return Scenario::Called {
            underlying,
            residual_max,
            pnl_percent_best: (residual_max / t.price - 1.0) * 100.0,
        };
    }
    let horizon = if t.kind.is_cbbc() {
        Horizon::Now
    } else {
        Horizon::Expiry
    };
    let value =
        value_at(t, underlying, horizon).expect("a CBBC has a value now and a warrant at expiry");
    Scenario::Live {
        underlying,
        value,
        pnl_percent: (value / t.price - 1.0) * 100.0,
    }
}

/// Underlying points required for a 1% move in a CBBC's price: `(price * 0.01) / entitlement`.
/// Returns `None` for warrants.
#[must_use]
pub fn points_per_percent(t: &PayoffTerms) -> Option<f64> {
    if !t.kind.is_cbbc() {
        return None;
    }
    Some((t.price * 0.01) / t.entitlement)
}

/// Warrant break-even underlying level at expiry: `strike + price / entitlement` for calls,
/// `strike - price / entitlement` for puts. Returns `None` for CBBCs.
#[must_use]
pub fn warrant_break_even(t: &PayoffTerms) -> Option<f64> {
    match t.kind {
        WarrantKind::CallWarrant => Some(t.strike + t.price / t.entitlement),
        WarrantKind::PutWarrant => Some(t.strike - t.price / t.entitlement),
        WarrantKind::BullCbbc | WarrantKind::BearCbbc => None,
    }
}

/// Underlying settlement level implied by a called CBBC's published residual value:
/// `strike + residual / entitlement` for a bull, `strike - residual / entitlement` for a bear.
///
/// Returns `None` for warrants or unless `residual` and `entitlement` are both positive.
#[must_use]
pub fn implied_settlement_level(
    kind: WarrantKind,
    strike: f64,
    entitlement: f64,
    residual: f64,
) -> Option<f64> {
    if !(residual > 0.0 && entitlement > 0.0) {
        return None;
    }
    let points = residual / entitlement;
    match kind {
        WarrantKind::BullCbbc => Some(strike + points),
        WarrantKind::BearCbbc => Some(strike - points),
        WarrantKind::CallWarrant | WarrantKind::PutWarrant => None,
    }
}

/// Groups CBBC risk points into six half-open distance-to-call buckets in percent:
/// `[0, 1)`, `[1, 2)`, `[2, 3)`, `[3, 5)`, `[5, 10)`, `[10, ∞)`.
#[must_use]
pub fn distance_buckets(points: &[RiskPoint]) -> Vec<DistanceBucket> {
    let total_turnover: f64 = points.iter().map(|p| p.turnover).sum();
    DISTANCE_BUCKET_EDGES
        .iter()
        .map(|&(label_from, label_to)| {
            let upper = label_to.unwrap_or(f64::INFINITY);
            let mut bull_count = 0usize;
            let mut bear_count = 0usize;
            let mut bull_turnover = 0.0;
            let mut bear_turnover = 0.0;
            let mut gearings = Vec::new();

            for p in points {
                if p.distance_percent >= label_from && p.distance_percent < upper {
                    if p.bull {
                        bull_count += 1;
                        bull_turnover += p.turnover;
                    } else {
                        bear_count += 1;
                        bear_turnover += p.turnover;
                    }
                    gearings.push(p.gearing);
                }
            }

            let turnover_share_percent = if total_turnover > 0.0 {
                Some(((bull_turnover + bear_turnover) / total_turnover) * 100.0)
            } else {
                None
            };

            DistanceBucket {
                label_from,
                label_to,
                bull_count,
                bear_count,
                bull_turnover,
                bear_turnover,
                median_gearing: median(&gearings),
                turnover_share_percent,
            }
        })
        .collect()
}

/// Arithmetic median of `values` (average of the two middle values when even).
/// Returns `None` when `values` is empty.
#[must_use]
pub fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mid = sorted.len() / 2;
    Some(if sorted.len().is_multiple_of(2) {
        (sorted[mid - 1] + sorted[mid]) / 2.0
    } else {
        sorted[mid]
    })
}
