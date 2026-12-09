//! One trading session of a series.

/// One trading session, oldest first in a series. `open`, `high` and `low` are `None` when the source has only the
/// close: such a session draws its close only. `volume` is `None` when the source reports none.
#[derive(Debug, Clone, PartialEq)]
pub struct Bar {
    /// The session's date as the source writes it: `2026-12-04` in a trading-day series, a UTC timestamp
    /// (`2026-12-04T08:00:00Z`) in a continuous one.
    pub date: String,
    /// Session opening price in quote currency, if available.
    pub open: Option<f64>,
    /// Session highest price in quote currency, if available.
    pub high: Option<f64>,
    /// Session lowest price in quote currency, if available.
    pub low: Option<f64>,
    /// Session closing price in quote currency.
    pub close: f64,
    /// Session traded volume (shares/contracts), if available.
    pub volume: Option<f64>,
}

/// Which way a session moved, open to close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Closing price strictly above opening price.
    Up,
    /// Closing price strictly below opening price.
    Down,
    /// Closing price equal to opening price.
    Flat,
}

impl Bar {
    /// The session's move; `None` without an open.
    pub fn direction(&self) -> Option<Direction> {
        let open = self.open?;
        Some(if self.close > open {
            Direction::Up
        } else if self.close < open {
            Direction::Down
        } else {
            Direction::Flat
        })
    }

    /// Whether the session has a full candle: open, high and low.
    pub fn is_ohlc(&self) -> bool {
        self.open.is_some() && self.high.is_some() && self.low.is_some()
    }
}

/// Bars from columns as the view reads them: a `NaN` is a missing value. A row without a finite close is left out.
pub fn bars_from_columns(
    dates: &[String],
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    volume: &[f64],
) -> Vec<Bar> {
    kept_rows(close)
        .map(|i| Bar {
            date: dates.get(i).cloned().unwrap_or_default(),
            open: finite_at(open, i),
            high: finite_at(high, i),
            low: finite_at(low, i),
            close: close[i],
            volume: finite_at(volume, i),
        })
        .collect()
}

/// One more column of the same rows, aligned with [`bars_from_columns`]' bars: the rows it leaves out are left out
/// here too, and a `NaN` or a missing value is `None`.
pub fn series_from_columns(close: &[f64], values: &[f64]) -> Vec<Option<f64>> {
    kept_rows(close).map(|i| finite_at(values, i)).collect()
}

/// The rows that become bars: those with a finite close.
fn kept_rows(close: &[f64]) -> impl Iterator<Item = usize> + '_ {
    (0..close.len()).filter(|&i| close[i].is_finite())
}

fn finite_at(column: &[f64], i: usize) -> Option<f64> {
    column.get(i).copied().filter(|v| v.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nan_is_missing_and_a_row_without_close_is_left_out() {
        let dates = ["a", "b", "c"].map(String::from);
        let nan = f64::NAN;
        let bars = bars_from_columns(
            &dates,
            &[1.0, nan, 3.0],
            &[2.0, nan, 4.0],
            &[0.5, nan, 2.5],
            &[1.5, 2.0, nan],
            &[10.0, nan, 30.0],
        );
        assert_eq!(bars.len(), 2);
        assert!(bars[0].is_ohlc());
        assert_eq!(bars[0].direction(), Some(Direction::Up));
        assert_eq!(bars[1].open, None);
        assert_eq!(bars[1].direction(), None);
        assert_eq!(bars[1].volume, None);
        // An extra column keeps the bars' rows: the third row, without a close, is left out of both.
        assert_eq!(
            series_from_columns(&[1.5, 2.0, nan], &[0.1, nan, 0.3]),
            vec![Some(0.1), None]
        );
    }
}
