//! Dated markers (corporate actions, signals) placed on the bar their date falls on.

use super::axis::{Session, UtcDateTime};

/// The index of the bar in `dates` (oldest first) that a marker dated `date` sits on; `None` when no bar matches,
/// so a marker before the first bar, after the last or in a gap draws nothing.
///
/// - [`Session::TradingDay`]: the bar whose `YYYY-MM-DD` date is `date` exactly; a closed day has no bar.
/// - [`Session::Continuous`]: a `YYYY-MM-DD` date is the first bar of that UTC day. A UTC timestamp
///   ([`UtcDateTime::parse`]) is the bar whose interval holds it: from the bar's own time up to one bar interval
///   later, the interval being the smallest step between consecutive bars. A lone bar has no interval and holds
///   its own time only.
#[must_use]
pub fn marker_bar<S: AsRef<str>>(dates: &[S], date: &str, session: Session) -> Option<usize> {
    match session {
        Session::TradingDay => dates.iter().position(|d| d.as_ref() == date),
        Session::Continuous => {
            let times: Vec<Option<i64>> = dates
                .iter()
                .map(|d| UtcDateTime::parse(d.as_ref()).map(|t| t.unix_seconds()))
                .collect();
            if let Some(day) = day_of(date) {
                return dates
                    .iter()
                    .zip(&times)
                    .position(|(d, t)| t.is_some() && d.as_ref().get(..10) == Some(day));
            }
            let at = UtcDateTime::parse(date)?.unix_seconds();
            let step = times
                .windows(2)
                .filter_map(|w| Some(w[1]? - w[0]?))
                .filter(|gap| *gap > 0)
                .min()
                .unwrap_or(1);
            times
                .iter()
                .position(|t| t.is_some_and(|t| t <= at && at < t + step))
        }
    }
}

/// `date` when it is a calendar date, `YYYY-MM-DD`, that exists.
fn day_of(date: &str) -> Option<&str> {
    (date.len() == 10)
        .then(|| UtcDateTime::parse(&format!("{date}T00:00:00Z")))
        .flatten()
        .map(|_| date)
}
