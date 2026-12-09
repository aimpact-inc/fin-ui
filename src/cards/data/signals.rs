//! What the signal components show of their snapshots.

use crate::base::Locale;
use crate::cards::labels::signals;
use crate::cards::spec::{RegimeSnapshot, SignalEntry, SignalSnapshot};
use crate::core::format::{Figure, Measure, NO_VALUE, format_figure};
use crate::core::signals::{QuadrantInput, Signal, bias_score, signal_age};

/// A signal's reading in its declared measure.
#[must_use]
pub fn signal_value_text(entry: &SignalEntry, locale: Locale) -> String {
    format_figure(
        Figure::new(entry.kind.measure(entry.unit), entry.value),
        locale.format(),
    )
}

/// How long before the snapshot's `as_of` a signal fired; blank when either timestamp is not a UTC timestamp or the
/// signal is dated after `as_of`.
#[must_use]
pub fn signal_age_text(entry: &SignalEntry, as_of: &str, locale: Locale) -> String {
    signal_age(&entry.fired_at, as_of)
        .map_or_else(|| NO_VALUE.to_owned(), |age| signals(locale).age(age))
}

/// The composite bias of the snapshot's signals; `None` when there are none, their weights sum to 0, or any signal
/// is out of range (a negative weight, a strength outside `1..=5`).
#[must_use]
pub fn snapshot_bias(snapshot: &SignalSnapshot) -> Option<f64> {
    let signals = snapshot
        .signals
        .iter()
        .map(|s| Signal::new(s.direction.into(), s.weight, s.strength))
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    bias_score(&signals)
}

/// A bias score as a signed whole number (`+42`, `−42`, `0`); blank when there is none.
#[must_use]
pub fn bias_text(score: Option<f64>, locale: Locale) -> String {
    let Some(score) = score else {
        return NO_VALUE.to_owned();
    };
    let whole = score.round() + 0.0;
    let text = format_figure(Figure::new(Measure::PerShare, Some(whole)), locale.format());
    if whole > 0.0 {
        format!("+{text}")
    } else {
        text
    }
}

/// The snapshot's assets as the quadrant layout takes them.
#[must_use]
pub fn regime_inputs(snapshot: &RegimeSnapshot) -> Vec<QuadrantInput> {
    snapshot
        .assets
        .iter()
        .map(|a| QuadrantInput {
            open_interest_change: a.open_interest_change_percent,
            price_change: a.price_change_percent,
            open_interest: a.open_interest,
        })
        .collect()
}
