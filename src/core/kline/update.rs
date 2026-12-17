//! How a new copy of a bar series relates to the one on screen, so the chart can keep the reader's place.
//!
//! A live chart gets a new series on every tick: the last bar changes, a new bar is appended, or a page of older
//! bars arrives at the front. [`SeriesChange::between`] tells those apart from a new series (another symbol or
//! period), and [`crate::core::kline::Viewport::follow`] moves the viewport to match.

/// How a new series relates to the previous one, judged by the bars' dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeriesChange {
    /// The same bars, by date. Values may have changed, such as the last bar's close on a tick.
    Same,
    /// The old bars are still there, in order and contiguous, with `prepended` older bars in front and `appended`
    /// newer bars after them (either may be zero, not both).
    Extended {
        /// Older bars added in front, such as a loaded page of history.
        prepended: usize,
        /// Newer bars added after the last old one, such as a new session opening.
        appended: usize,
    },
    /// Anything else: a first series, another symbol or period, or a gap in the old bars. The view starts over.
    Replaced,
}

impl SeriesChange {
    /// Compares the dates of the previous series `old` with those of the new series `new`, both oldest first.
    ///
    /// The old bars count as kept when their first and last dates sit in `new` exactly `old.len() - 1` apart and
    /// every date in between matches. A series that dropped bars from either end counts as [`SeriesChange::Replaced`].
    pub fn between<A: AsRef<str>, B: AsRef<str>>(old: &[A], new: &[B]) -> Self {
        let (Some(first), Some(last)) = (old.first(), old.last()) else {
            return Self::Replaced;
        };
        if new.len() < old.len() {
            return Self::Replaced;
        }
        // Newer bars are added more often than older ones, so look for the old first date from the front only as far
        // as the length difference allows.
        let slack = new.len() - old.len();
        let Some(prepended) = new[..=slack]
            .iter()
            .position(|d| d.as_ref() == first.as_ref())
        else {
            return Self::Replaced;
        };
        let end = prepended + old.len() - 1;
        if new[end].as_ref() != last.as_ref() {
            return Self::Replaced;
        }
        let kept = old
            .iter()
            .zip(&new[prepended..=end])
            .all(|(a, b)| a.as_ref() == b.as_ref());
        if !kept {
            return Self::Replaced;
        }
        let appended = new.len() - 1 - end;
        if prepended == 0 && appended == 0 {
            Self::Same
        } else {
            Self::Extended {
                prepended,
                appended,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dates(range: std::ops::Range<u32>) -> Vec<String> {
        range.map(|d| format!("2026-01-{d:02}")).collect()
    }

    #[test]
    fn same_dates_are_the_same_series() {
        assert_eq!(
            SeriesChange::between(&dates(1..10), &dates(1..10)),
            SeriesChange::Same
        );
    }

    #[test]
    fn appended_and_prepended_bars_are_counted() {
        assert_eq!(
            SeriesChange::between(&dates(5..10), &dates(5..12)),
            SeriesChange::Extended {
                prepended: 0,
                appended: 2
            }
        );
        assert_eq!(
            SeriesChange::between(&dates(5..10), &dates(1..10)),
            SeriesChange::Extended {
                prepended: 4,
                appended: 0
            }
        );
        assert_eq!(
            SeriesChange::between(&dates(5..10), &dates(2..13)),
            SeriesChange::Extended {
                prepended: 3,
                appended: 3
            }
        );
    }

    #[test]
    fn anything_else_is_a_new_series() {
        let empty: Vec<String> = Vec::new();
        assert_eq!(
            SeriesChange::between(&empty, &dates(1..5)),
            SeriesChange::Replaced
        );
        // A window that slid forward and dropped its oldest bars.
        assert_eq!(
            SeriesChange::between(&dates(1..10), &dates(3..12)),
            SeriesChange::Replaced
        );
        // Another series with no dates in common.
        assert_eq!(
            SeriesChange::between(&dates(1..10), &dates(11..30)),
            SeriesChange::Replaced
        );
        // A bar missing in the middle.
        let mut gap = dates(1..10);
        gap.remove(4);
        gap.push("2026-01-10".into());
        assert_eq!(
            SeriesChange::between(&dates(1..10), &gap),
            SeriesChange::Replaced
        );
        assert_eq!(
            SeriesChange::between(&dates(1..10), &empty),
            SeriesChange::Replaced
        );
    }
}
