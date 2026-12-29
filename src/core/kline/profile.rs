//! The volume profile of a range of bars: how much traded at each price rather than on each day.

use std::ops::Range;

use super::bars::Bar;
use super::markers::window_extremes;

/// The rows a profile is cut into. Fixed, so its levels do not move when the chart is resized.
const ROWS: usize = 24;
/// The share of the volume the value area holds.
const VALUE_AREA: f64 = 0.7;

/// A band of prices and the volume traded in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProfileRow {
    /// The band's lowest price.
    pub low: f64,
    /// The band's highest price.
    pub high: f64,
    /// The volume traded in it.
    pub volume: f64,
}

/// The volume by price of a range of bars.
#[derive(Debug, Clone, PartialEq)]
pub struct VolumeProfile {
    /// Equal bands from the range's lowest low to its highest high, ascending.
    pub rows: Vec<ProfileRow>,
    /// The row with the most volume, the point of control; the lowest on a tie.
    pub control: usize,
    /// The rows around the point of control that together hold 70% of the volume.
    pub value_area: Range<usize>,
}

impl VolumeProfile {
    /// The middle price of the point of control.
    #[must_use]
    pub fn control_price(&self) -> f64 {
        let row = self.rows[self.control];
        f64::midpoint(row.low, row.high)
    }
}

/// The volume profile of `bars[range]`. A bar does not say at which prices it traded, so its volume is spread evenly
/// from its low to its high; a bar with its close only puts all of it at the close. `None` when no bar in the range
/// has a volume, or when they all traded at one price.
#[must_use]
pub fn volume_profile(bars: &[Bar], range: Range<usize>) -> Option<VolumeProfile> {
    let extremes = window_extremes(bars, range.clone())?;
    let (low, high) = (extremes.low.1, extremes.high.1);
    #[allow(clippy::cast_precision_loss)]
    let step = (high - low) / ROWS as f64;
    if !(step.is_finite() && step > 0.0) {
        return None;
    }
    #[allow(clippy::cast_precision_loss)]
    let edge = |i: usize| {
        if i == ROWS {
            high
        } else {
            low + step * i as f64
        }
    };
    let mut rows: Vec<ProfileRow> = (0..ROWS)
        .map(|i| ProfileRow {
            low: edge(i),
            high: edge(i + 1),
            volume: 0.0,
        })
        .collect();
    // The row holding `price`, which is inside the range.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let row_of = |price: f64| (((price - low) / step) as usize).min(ROWS - 1);

    for bar in &bars[range.start.min(bars.len())..range.end.min(bars.len())] {
        let Some(volume) = bar.volume.filter(|v| v.is_finite() && *v > 0.0) else {
            continue;
        };
        let (from, to) = (bar.low.unwrap_or(bar.close), bar.high.unwrap_or(bar.close));
        if !(from.is_finite() && to.is_finite()) {
            continue;
        }
        if to <= from {
            rows[row_of(from)].volume += volume;
            continue;
        }
        for row in &mut rows[row_of(from)..=row_of(to)] {
            let overlap = (to.min(row.high) - from.max(row.low)).max(0.0);
            row.volume += volume * overlap / (to - from);
        }
    }

    let total: f64 = rows.iter().map(|r| r.volume).sum();
    if total <= 0.0 {
        return None;
    }
    let mut control = 0;
    for (i, row) in rows.iter().enumerate() {
        if row.volume > rows[control].volume {
            control = i;
        }
    }
    // Grows from the point of control toward whichever neighbor traded more.
    let mut value_area = control..control + 1;
    let mut held = rows[control].volume;
    while held < total * VALUE_AREA {
        let below = value_area.start.checked_sub(1).map(|i| rows[i].volume);
        let above = rows.get(value_area.end).map(|r| r.volume);
        match (below, above) {
            (Some(b), a) if a.is_none_or(|a| b > a) => {
                value_area.start -= 1;
                held += b;
            }
            (_, Some(a)) => {
                value_area.end += 1;
                held += a;
            }
            _ => break,
        }
    }
    Some(VolumeProfile {
        rows,
        control,
        value_area,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(low: Option<f64>, high: Option<f64>, close: f64, volume: Option<f64>) -> Bar {
        Bar {
            date: String::new(),
            open: low.map(|_| close),
            high,
            low,
            close,
            volume,
        }
    }

    #[test]
    fn volume_spreads_over_each_bar_and_the_value_area_grows_from_the_busiest_price() {
        // 24 rows of 1 from 100 to 124.
        let bars = [
            bar(Some(100.0), Some(124.0), 110.0, Some(240.0)),
            bar(Some(110.0), Some(112.0), 111.0, Some(600.0)),
            bar(None, None, 112.5, Some(100.0)),
            bar(Some(105.0), Some(106.0), 105.5, None),
        ];
        let p = volume_profile(&bars, 0..4).unwrap();
        let volumes: Vec<f64> = p.rows.iter().map(|r| r.volume.round()).collect();
        // 10 a row from the first bar, 300 in each of two rows from the second, 100 at the third's close.
        assert_eq!(volumes[9..14], [10.0, 310.0, 310.0, 110.0, 10.0]);
        assert!((volumes.iter().sum::<f64>() - 940.0).abs() < 1e-6);
        // 70% of 940 is 658: the two busiest rows hold 620, and the third takes it past.
        assert_eq!((p.control, p.value_area.clone()), (10, 10..13));
        assert!((p.control_price() - 110.5).abs() < 1e-9);

        // Only the bars in the range count.
        let p = volume_profile(&bars, 0..1).unwrap();
        assert!((p.rows.iter().map(|r| r.volume).sum::<f64>() - 240.0).abs() < 1e-6);
        assert_eq!(volume_profile(&bars, 3..4), None);
        assert_eq!(volume_profile(&bars, 2..3), None);
    }
}
