//! The KLineChart `10.1.1` built-in indicators past the first seven, computed as KLineChart computes them.
//!
//! Each returns its lines aligned 1:1 with `bars`, `None` while the window fills, in the order
//! [`IndicatorName::line_label`] names them. A bar without a high or a low reads its close there, and one without
//! an open reads its close, as KLineChart's `KLineData` contract requires every price.
//!
//! ## Price overlays
//!
//! - **SMA(`n`, `m`)**: seeded at `i == n - 1` with the mean of the first `n` closes, then
//!   `sma = (close * m + sma * (n - m + 1)) / (n + 1)` (KLineChart's own recurrence).
//! - **BBI(`p1..p4`)**: the mean of the moving averages of the close over each period, from the longest period on.
//! - **SAR(`start`, `step`, `max`)**: Wilder's parabolic stop and reverse with acceleration `start / 100`, raised by
//!   `step / 100` at each new extreme up to `max / 100`, starting in a falling trend as KLineChart does.
//! - **AVP**: the total turnover over the total volume since the first bar. These bars carry no turnover, so a bar's
//!   turnover is its close times its volume (KLineChart reads a missing turnover as `0`, which would pin AVP at 0).

use super::{Bar, IndicatorName, StudySpec};

/// The lines `spec` draws over `bars`.
pub fn compute(bars: &[Bar], spec: StudySpec) -> Vec<Vec<Option<f64>>> {
    let p = |i| spec.period(i);
    let params = spec.params();
    match spec.name() {
        IndicatorName::Sma => vec![sma(bars, p(0), params.get(1).copied().unwrap_or(2.0))],
        IndicatorName::Bbi => vec![bbi(bars, &[p(0), p(1), p(2), p(3)])],
        IndicatorName::Sar => {
            let at = |i: usize| params.get(i).copied().unwrap_or(0.0) / 100.0;
            vec![sar(bars, at(0), at(1), at(2))]
        }
        IndicatorName::Avp => vec![avp(bars)],
        _ => Vec::new(),
    }
}

fn high(b: &Bar) -> f64 {
    b.high.unwrap_or(b.close)
}

fn low(b: &Bar) -> f64 {
    b.low.unwrap_or(b.close)
}

/// KLineChart's `SMA`: the mean of the first `n` closes, then `(close * m + prev * (n - m + 1)) / (n + 1)`.
pub fn sma(bars: &[Bar], n: usize, m: f64) -> Vec<Option<f64>> {
    let mut out = vec![None; bars.len()];
    if n == 0 {
        return out;
    }
    let nf = n as f64;
    let (mut sum, mut value) = (0.0, 0.0);
    for (i, bar) in bars.iter().enumerate() {
        sum += bar.close;
        if i + 1 >= n {
            value = if i + 1 == n {
                sum / nf
            } else {
                (bar.close * m + value * (nf - m + 1.0)) / (nf + 1.0)
            };
            out[i] = Some(value);
        }
    }
    out
}

/// The bull and bear index: the mean of the moving averages over `periods`, once the longest has filled.
pub fn bbi(bars: &[Bar], periods: &[usize]) -> Vec<Option<f64>> {
    let mut out = vec![None; bars.len()];
    if periods.is_empty() || periods.contains(&0) {
        return out;
    }
    let mas: Vec<Vec<Option<f64>>> = periods
        .iter()
        .map(|&p| super::indicators::ma(bars, p))
        .collect();
    for (i, slot) in out.iter_mut().enumerate() {
        let values: Option<Vec<f64>> = mas.iter().map(|ma| ma[i]).collect();
        *slot = values.map(|v| v.iter().sum::<f64>() / v.len() as f64);
    }
    out
}

/// Parabolic stop and reverse, as KLineChart computes it (acceleration as fractions: `0.02, 0.02, 0.2`).
pub fn sar(bars: &[Bar], start: f64, step: f64, max: f64) -> Vec<Option<f64>> {
    const NONE: f64 = -100.0;
    let mut af = start;
    let mut ep = NONE;
    let mut rising = false;
    let mut sar = 0.0;
    let mut out = Vec::with_capacity(bars.len());
    for (i, bar) in bars.iter().enumerate() {
        let prev_sar = sar;
        let (h, l) = (high(bar), low(bar));
        let prev = &bars[i.max(1) - 1];
        if rising {
            if ep == NONE || ep < h {
                ep = h;
                af = (af + step).min(max);
            }
            sar = prev_sar + af * (ep - prev_sar);
            let low_min = low(prev).min(l);
            if sar > l {
                sar = ep;
                af = start;
                ep = NONE;
                rising = false;
            } else if sar > low_min {
                sar = low_min;
            }
        } else {
            if ep == NONE || ep > l {
                ep = l;
                af = (af + step).min(max);
            }
            sar = prev_sar + af * (ep - prev_sar);
            let high_max = high(prev).max(h);
            if sar < h {
                sar = ep;
                af = start;
                ep = NONE;
                rising = true;
            } else if sar < high_max {
                sar = high_max;
            }
        }
        out.push(sar.is_finite().then_some(sar));
    }
    out
}

/// The average price since the first bar: total turnover (close times volume) over total volume.
pub fn avp(bars: &[Bar]) -> Vec<Option<f64>> {
    let (mut turnover, mut volume) = (0.0, 0.0);
    bars.iter()
        .map(|bar| {
            let v = bar.volume.unwrap_or(0.0);
            turnover += bar.close * v;
            volume += v;
            (volume != 0.0).then(|| turnover / volume)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(open: f64, high: f64, low: f64, close: f64, volume: f64) -> Bar {
        Bar {
            date: String::new(),
            open: Some(open),
            high: Some(high),
            low: Some(low),
            close,
            volume: Some(volume),
        }
    }

    fn closes(values: &[f64]) -> Vec<Bar> {
        values.iter().map(|&c| bar(c, c, c, c, 1.0)).collect()
    }

    fn close_to(a: Option<f64>, b: f64) -> bool {
        a.is_some_and(|a| (a - b).abs() < 1e-9)
    }

    #[test]
    fn sma_seeds_with_the_mean_then_weights_the_close() {
        let out = sma(&closes(&[1.0, 2.0, 3.0, 4.0]), 3, 1.0);
        assert_eq!(&out[..2], &[None, None]);
        assert!(close_to(out[2], 2.0));
        // (4 * 1 + 2 * 3) / 4
        assert!(close_to(out[3], 2.5));
    }

    #[test]
    fn bbi_averages_the_four_means_once_the_longest_fills() {
        let bars = closes(&[1.0, 2.0, 3.0, 4.0, 5.0]);
        let out = bbi(&bars, &[1, 2, 3, 4]);
        assert_eq!(&out[..3], &[None, None, None]);
        // MA1 4, MA2 3.5, MA3 3, MA4 2.5
        assert!(close_to(out[3], 3.25));
        assert!(close_to(out[4], 4.25));
        assert!(bbi(&bars, &[0, 2]).iter().all(Option::is_none));
    }

    #[test]
    fn sar_starts_falling_flips_on_a_break_and_trails_the_extremes() {
        let bars = vec![
            bar(10.0, 11.0, 9.0, 10.0, 1.0),
            bar(10.0, 12.0, 10.0, 11.5, 1.0),
            bar(11.5, 13.0, 11.0, 12.5, 1.0),
            bar(12.5, 14.0, 12.0, 13.5, 1.0),
        ];
        let out = sar(&bars, 0.02, 0.02, 0.2);
        // The first bar's SAR passes under its high, so the trend turns up at its low.
        assert!(close_to(out[0], 9.0));
        // Rising: ep 12, af 0.04, 9 + 0.04 * 3 = 9.12, held at or under the last two lows (9).
        assert!(close_to(out[1], 9.0));
        // ep 13, af 0.06: 9 + 0.06 * 4.
        assert!(close_to(out[2], 9.24));
        // ep 14, af 0.08: 9.24 + 0.08 * 4.76.
        assert!(close_to(out[3], 9.6208));
    }

    #[test]
    fn avp_is_the_volume_weighted_close_since_the_start() {
        let bars = vec![
            Bar {
                volume: None,
                ..bar(1.0, 1.0, 1.0, 1.0, 0.0)
            },
            bar(2.0, 2.0, 2.0, 2.0, 1.0),
            bar(4.0, 4.0, 4.0, 4.0, 3.0),
        ];
        let out = avp(&bars);
        assert_eq!(out[0], None);
        assert!(close_to(out[1], 2.0));
        assert!(close_to(out[2], 14.0 / 4.0));
    }
}
