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

/// The highest and the lowest price among some bars: each with the index of the first bar that reached it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extremes {
    /// The bar with the highest high, and that high.
    pub high: (usize, f64),
    /// The bar with the lowest low, and that low.
    pub low: (usize, f64),
}

/// The highest high and lowest low of the bars in `range` (clipped to `bars`), a close-only bar counting its close;
/// `None` when the range holds no bar. On a tie the earlier bar wins.
#[must_use]
pub fn window_extremes(
    bars: &[super::bars::Bar],
    range: std::ops::Range<usize>,
) -> Option<Extremes> {
    let end = range.end.min(bars.len());
    let start = range.start.min(end);
    let mut out: Option<Extremes> = None;
    for (i, bar) in bars[start..end].iter().enumerate() {
        let index = start + i;
        let high = bar.high.unwrap_or(bar.close);
        let low = bar.low.unwrap_or(bar.close);
        if !(high.is_finite() && low.is_finite()) {
            continue;
        }
        match &mut out {
            None => {
                out = Some(Extremes {
                    high: (index, high),
                    low: (index, low),
                });
            }
            Some(e) => {
                if high > e.high.1 {
                    e.high = (index, high);
                }
                if low < e.low.1 {
                    e.low = (index, low);
                }
            }
        }
    }
    out
}

/// The first bar in `dates` (oldest first) dated on or after `date`: where an adjustment cutoff falls, with the
/// adjusted bars before it. `None` when no bar comes before it or none on or after it, so the line would have
/// nothing on one side, or when `date` does not parse.
///
/// - [`Session::TradingDay`]: `date` and the bars' dates are `YYYY-MM-DD`.
/// - [`Session::Continuous`]: `date` is a UTC timestamp or a `YYYY-MM-DD` date, which means midnight UTC.
#[must_use]
pub fn cutoff_bar<S: AsRef<str>>(dates: &[S], date: &str, session: Session) -> Option<usize> {
    let at = match session {
        Session::TradingDay => {
            day_of(date)?;
            dates.iter().position(|d| d.as_ref() >= date)?
        }
        Session::Continuous => {
            let at = match day_of(date) {
                Some(day) => UtcDateTime::parse(&format!("{day}T00:00:00Z"))?,
                None => UtcDateTime::parse(date)?,
            }
            .unix_seconds();
            dates.iter().position(|d| {
                UtcDateTime::parse(d.as_ref()).is_some_and(|t| t.unix_seconds() >= at)
            })?
        }
    };
    (at > 0).then_some(at)
}

#[cfg(test)]
mod tests {
    use super::super::bars::Bar;
    use super::*;

    fn bar(date: &str, high: Option<f64>, low: Option<f64>, close: f64) -> Bar {
        Bar {
            date: date.into(),
            open: high.map(|_| close),
            high,
            low,
            close,
            volume: None,
        }
    }

    #[test]
    fn extremes_take_the_first_bar_that_reached_them() {
        let bars = [
            bar("2026-12-01", Some(10.0), Some(8.0), 9.0),
            bar("2026-12-02", Some(12.0), Some(9.0), 11.0),
            bar("2026-12-03", Some(12.0), Some(7.5), 8.0),
            bar("2026-12-04", None, None, 13.0),
        ];
        let all = window_extremes(&bars, 0..4).unwrap();
        assert_eq!(all.high, (3, 13.0));
        assert_eq!(all.low, (2, 7.5));
        let first = window_extremes(&bars, 0..3).unwrap();
        assert_eq!(first.high, (1, 12.0));
        assert_eq!(window_extremes(&bars, 2..9).unwrap().high, (3, 13.0));
        assert_eq!(window_extremes(&bars, 4..9), None);
        assert_eq!(window_extremes(&[], 0..3), None);
    }

    #[test]
    fn a_cutoff_needs_bars_on_both_sides() {
        let days = ["2026-12-01", "2026-12-02", "2026-12-04"];
        let at = |d| cutoff_bar(&days, d, Session::TradingDay);
        assert_eq!(at("2026-12-02"), Some(1));
        // A closed day: the next session starts the unadjusted bars.
        assert_eq!(at("2026-12-03"), Some(2));
        assert_eq!(at("2026-12-01"), None);
        assert_eq!(at("2026-11-30"), None);
        assert_eq!(at("2026-12-05"), None);
        assert_eq!(at("soon"), None);

        let hours = [
            "2026-12-01T22:00:00Z",
            "2026-12-01T23:00:00Z",
            "2026-12-02T00:00:00Z",
            "2026-12-02T01:00:00Z",
        ];
        let at = |d| cutoff_bar(&hours, d, Session::Continuous);
        assert_eq!(at("2026-12-02"), Some(2));
        assert_eq!(at("2026-12-01T23:30:00Z"), Some(2));
        assert_eq!(at("2026-12-01T23:00:00Z"), Some(1));
        assert_eq!(at("2026-12-01T21:00:00Z"), None);
    }
}
