use nsh_core::prelude::*;

use super::{EventType, SignalSide};

/// A dated note on a K-line chart: a corporate action (ex-dividend, split, lock-up expiry) or a signal.
///
/// It sits on the bar its date falls on and draws nothing when no bar matches. With `signal` it is a signal: an
/// arrow under a long bar's low or over a short bar's high. Otherwise it is an event: a dot over the bar.
///
/// A token unlock maps to a lock-up expiry: the next one is the first entry of
/// [`TokenSupplySnapshot::unlocks`](super::TokenSupplySnapshot::unlocks) dated after its `asOf`, as
/// `{ date: unlock.date, event: "lockup", label }`; Rust callers get it from
/// [`unlock_marker`](crate::cards::data::unlock_marker).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct KLineMarker {
    /// The bar's date: `YYYY-MM-DD`, or for a continuous session a UTC timestamp (`2026-12-04T08:00:00Z`) or a date,
    /// which is the first bar of that UTC day.
    pub date: SharedString,
    /// The corporate action, for an event; `other` when missing.
    #[prop(skip_none)]
    pub event: Option<EventType>,
    /// The side a signal points to; makes the marker a signal.
    #[prop(skip_none)]
    pub signal: Option<SignalSide>,
    /// Short text beside the marker, in the app's language (`Div 0.85`, `Split 4:1`).
    #[prop(skip_none)]
    pub label: Option<SharedString>,
}
