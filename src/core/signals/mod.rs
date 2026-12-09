//! Signal math for crypto positioning views: the composite bias of app-defined signals, the price × open-interest
//! regime, a signal's age, and the [`quadrant`] layout. Every rule and weight comes from the caller; the only built-in
//! numbers are defaults (a zero dead zone).

pub mod quadrant;

pub use quadrant::{QuadrantConfig, QuadrantInput, QuadrantLayout, QuadrantPoint, quadrant_layout};

use std::fmt;

use crate::core::kline::UtcDateTime;

/// The highest step of a signal's strength.
pub const STRENGTH_STEPS: u32 = 5;

/// Which side a signal points to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignalDirection {
    /// Toward a rise: counts `+1`.
    Long,
    /// Toward a fall: counts `-1`.
    Short,
}

impl SignalDirection {
    const fn sign(self) -> f64 {
        match self {
            Self::Long => 1.0,
            Self::Short => -1.0,
        }
    }
}

/// Why a signal or dead zone was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalError {
    /// A weight must be finite and at least 0.
    Weight,
    /// A strength must be a step in `1..=STRENGTH_STEPS`.
    Strength,
    /// A dead zone must be finite and at least 0.
    DeadZone,
}

impl fmt::Display for SignalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Weight => f.write_str("weight must be finite and at least 0"),
            Self::Strength => write!(f, "strength must be in 1..={STRENGTH_STEPS}"),
            Self::DeadZone => f.write_str("dead zone must be finite and at least 0"),
        }
    }
}

impl std::error::Error for SignalError {}

/// A fired signal as the bias score reads it: its side, the app's weight for it, and its strength step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Signal {
    direction: SignalDirection,
    weight: f64,
    strength: u32,
}

impl Signal {
    /// A signal with `weight >= 0` (finite) and `strength` in `1..=STRENGTH_STEPS`.
    pub fn new(
        direction: SignalDirection,
        weight: f64,
        strength: u32,
    ) -> Result<Self, SignalError> {
        if !weight.is_finite() || weight < 0.0 {
            return Err(SignalError::Weight);
        }
        if !(1..=STRENGTH_STEPS).contains(&strength) {
            return Err(SignalError::Strength);
        }
        Ok(Self {
            direction,
            weight,
            strength,
        })
    }
}

/// The composite bias of `signals` in `[-100, 100]`: `-100` when every weighted signal is short at full strength,
/// `100` when every one is long at full strength.
///
/// `score = 100 × Σ(dᵢ · wᵢ · sᵢ / STRENGTH_STEPS) / Σ wᵢ`, with `dᵢ = +1` for long and `-1` for short, `wᵢ` the
/// weight and `sᵢ` the strength step. Dividing by the total weight makes the score independent of the weights' scale
/// and of how many signals there are. `None` when there is no signal or the weights sum to 0: no evidence is not a
/// neutral bias.
#[must_use]
pub fn bias_score(signals: &[Signal]) -> Option<f64> {
    let total: f64 = signals.iter().map(|s| s.weight).sum();
    if total <= 0.0 || !total.is_finite() {
        return None;
    }
    let net: f64 = signals
        .iter()
        .map(|s| s.direction.sign() * s.weight * f64::from(s.strength) / f64::from(STRENGTH_STEPS))
        .sum();
    let score = 100.0 * net / total;
    // Rounding can step a hair past the bounds; -0.0 reads as 0.
    Some(score.clamp(-100.0, 100.0) + 0.0)
}

/// Where an asset sits by its price change and open-interest change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Regime {
    /// Price up, open interest up.
    LongBuildUp,
    /// Price up, open interest down.
    ShortCovering,
    /// Price down, open interest up.
    ShortBuildUp,
    /// Price down, open interest down.
    LongLiquidation,
}

/// The changes too small to place an asset in a regime, in the changes' own units. Zero by default, so only an
/// exactly unchanged price or open interest is neutral.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DeadZone {
    price: f64,
    open_interest: f64,
}

impl DeadZone {
    /// A dead zone of `|price change| <= price` and `|open-interest change| <= open_interest`, both finite and at
    /// least 0.
    pub fn new(price: f64, open_interest: f64) -> Result<Self, SignalError> {
        let valid = |v: f64| v.is_finite() && v >= 0.0;
        if valid(price) && valid(open_interest) {
            Ok(Self {
                price,
                open_interest,
            })
        } else {
            Err(SignalError::DeadZone)
        }
    }
}

/// The regime of a price change and an open-interest change; `None` (neutral) when either is within `dead_zone` or
/// not finite.
#[must_use]
pub fn regime(price_change: f64, open_interest_change: f64, dead_zone: DeadZone) -> Option<Regime> {
    let moved = |v: f64, zone: f64| v.is_finite() && v.abs() > zone;
    if !moved(price_change, dead_zone.price)
        || !moved(open_interest_change, dead_zone.open_interest)
    {
        return None;
    }
    Some(match (price_change > 0.0, open_interest_change > 0.0) {
        (true, true) => Regime::LongBuildUp,
        (true, false) => Regime::ShortCovering,
        (false, true) => Regime::ShortBuildUp,
        (false, false) => Regime::LongLiquidation,
    })
}

/// How long ago a signal fired, in its largest whole unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Age {
    /// Under a minute.
    JustNow,
    /// Whole minutes, `1..60`.
    Minutes(u32),
    /// Whole hours, `1..24`.
    Hours(u32),
    /// Whole days, from 1.
    Days(u32),
}

/// The age at `as_of` of a signal fired `at`, both UTC timestamps ([`UtcDateTime::parse`]). `None` when either does
/// not parse or `at` is after `as_of`.
#[must_use]
pub fn signal_age(at: &str, as_of: &str) -> Option<Age> {
    let at = UtcDateTime::parse(at)?.unix_seconds();
    let as_of = UtcDateTime::parse(as_of)?.unix_seconds();
    let seconds = u64::try_from(as_of - at).ok()?;
    let whole = |unit: u64| u32::try_from(seconds / unit).unwrap_or(u32::MAX);
    Some(match seconds {
        0..60 => Age::JustNow,
        60..3_600 => Age::Minutes(whole(60)),
        3_600..86_400 => Age::Hours(whole(3_600)),
        _ => Age::Days(whole(86_400)),
    })
}
