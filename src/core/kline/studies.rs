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
//!
//! ## Sub-pane indicators
//!
//! Each keeps KLineChart's warm-up, its running sums and its `0` for a zero denominator, so values match bar for bar.
//!
//! - **BIAS(`p..`)**: `(close - MA(p)) / MA(p) * 100`, a line per period.
//! - **BRAR(`n`)**: `BR = Σ(high - prev close) / Σ(prev close - low) * 100`, `AR = Σ(high - open) / Σ(open - low) * 100`.
//! - **CCI(`n`)**: `(tp - MA(tp)) / mean deviation / 0.015`, `tp` being `(high + low + close) / 3`.
//! - **DMI(`n`, `m`)**: Wilder-smoothed true range and directional moves give `PDI` and `MDI`; `ADX` smooths `DX`
//!   over `n`, and `ADXR` is the mean of `ADX` and `ADX` `m - 1` bars back.
//! - **CR(`n`, `m1..m4`)**: `Σ max(0, high - prev mid) / Σ max(0, prev mid - low) * 100`, with each average shifted
//!   forward by `ceil(m / 2.5 + 1)` bars.
//! - **PSY(`n`, `m`)**, **DMA(`s`, `l`, `m`)**, **TRIX(`n`, `m`)**, **OBV(`m`)**, **VR(`n`, `m`)**, **MTM(`n`, `m`)**,
//!   **ROC(`n`, `m`)**: the line and its mean over `m`.
//! - **WR(`p..`)**: `(close - highest) / (highest - lowest) * 100`, a line per period.
//! - **EMV(`n`, `m`)**: the midpoint's move over `volume / 1e8 / (high - low)`, averaged over `n` (KLineChart's own
//!   choice; `m` is unused, as there).
//! - **AO(`s`, `l`)**: the mean midpoint over `s` less that over `l`, a histogram.
//! - **PVT**: the running sum of `(close - prev) / prev * volume`, a missing volume read as `1`.

use super::{Bar, IndicatorName, StudySpec};

/// The lines `spec` draws over `bars`.
pub fn compute(bars: &[Bar], spec: StudySpec) -> Vec<Vec<Option<f64>>> {
    let p = |i| spec.period(i);
    let params = spec.params();
    // Every parameter but SAR's percentages is a period of at least one bar; `expand` only builds such specs.
    if spec.name() != IndicatorName::Sar && params.iter().any(|&v| v < 1.0) {
        return Vec::new();
    }
    let mut lines = match spec.name() {
        IndicatorName::Sma => vec![sma(bars, p(0), params.get(1).copied().unwrap_or(2.0))],
        IndicatorName::Bbi => vec![bbi(bars, &[p(0), p(1), p(2), p(3)])],
        IndicatorName::Sar => {
            let at = |i: usize| params.get(i).copied().unwrap_or(0.0) / 100.0;
            vec![sar(bars, at(0), at(1), at(2))]
        }
        IndicatorName::Avp => vec![avp(bars)],
        IndicatorName::Bias => bias(bars, &periods(spec)),
        IndicatorName::Brar => brar(bars, p(0)),
        IndicatorName::Cci => cci(bars, p(0)),
        IndicatorName::Dmi => dmi(bars, p(0), p(1)),
        IndicatorName::Cr => cr(bars, p(0), [p(1), p(2), p(3), p(4)]),
        IndicatorName::Psy => psy(bars, p(0), p(1)),
        IndicatorName::Dma => dma(bars, p(0), p(1), p(2)),
        IndicatorName::Trix => trix(bars, p(0), p(1)),
        IndicatorName::Obv => obv(bars, p(0)),
        IndicatorName::Vr => vr(bars, p(0), p(1)),
        IndicatorName::Wr => wr(bars, &periods(spec)),
        IndicatorName::Mtm => momentum(bars, p(0), p(1), false),
        IndicatorName::Emv => emv(bars, p(0)),
        IndicatorName::Ao => ao(bars, p(0), p(1)),
        IndicatorName::Roc => momentum(bars, p(0), p(1), true),
        IndicatorName::Pvt => pvt(bars),
        _ => Vec::new(),
    };
    // A window that divides by zero mid-way (TRIX over a flat run) leaves a gap rather than an infinity.
    for line in &mut lines {
        for value in line.iter_mut() {
            *value = value.filter(|v| v.is_finite());
        }
    }
    lines
}

/// Every period of a one-line-per-period spec.
fn periods(spec: StudySpec) -> Vec<usize> {
    (0..spec.params().len()).map(|i| spec.period(i)).collect()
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

fn open(b: &Bar) -> f64 {
    b.open.unwrap_or(b.close)
}

fn mid(b: &Bar) -> f64 {
    (low(b) + high(b)) / 2.0
}

fn volume(b: &Bar, missing: f64) -> f64 {
    b.volume.unwrap_or(missing)
}

/// `n` empty lines over `len` bars.
fn lines(n: usize, len: usize) -> Vec<Vec<Option<f64>>> {
    vec![vec![None; len]; n]
}

/// `BIAS`: for each period, `(close - mean) / mean * 100`.
pub fn bias(bars: &[Bar], periods: &[usize]) -> Vec<Vec<Option<f64>>> {
    periods
        .iter()
        .map(|&p| {
            let mut sum = 0.0;
            bars.iter()
                .enumerate()
                .map(|(i, bar)| {
                    sum += bar.close;
                    (p > 0 && i + 1 >= p).then(|| {
                        let mean = sum / p as f64;
                        sum -= bars[i + 1 - p].close;
                        (bar.close - mean) / mean * 100.0
                    })
                })
                .collect()
        })
        .collect()
}

/// `BRAR`: `BR` then `AR`, each a window sum ratio in percent, `0` over an empty denominator.
pub fn brar(bars: &[Bar], n: usize) -> Vec<Vec<Option<f64>>> {
    let mut out = lines(2, bars.len());
    let prev_close = |i: usize| bars[i.saturating_sub(1)].close;
    let (mut hcy, mut cyl, mut ho, mut ol) = (0.0, 0.0, 0.0, 0.0);
    for (i, bar) in bars.iter().enumerate() {
        let (h, l, o, pc) = (high(bar), low(bar), open(bar), prev_close(i));
        ho += h - o;
        ol += o - l;
        hcy += h - pc;
        cyl += pc - l;
        if i + 1 >= n {
            out[1][i] = Some(if ol != 0.0 { ho / ol * 100.0 } else { 0.0 });
            out[0][i] = Some(if cyl != 0.0 { hcy / cyl * 100.0 } else { 0.0 });
            let ago = &bars[i + 1 - n];
            let ago_pc = prev_close(i + 1 - n);
            hcy -= high(ago) - ago_pc;
            cyl -= ago_pc - low(ago);
            ho -= high(ago) - open(ago);
            ol -= open(ago) - low(ago);
        }
    }
    out
}

/// `CCI`: the typical price's distance from its mean over the mean deviation, divided by `0.015`.
pub fn cci(bars: &[Bar], n: usize) -> Vec<Vec<Option<f64>>> {
    let mut out = lines(1, bars.len());
    let tp = |b: &Bar| (high(b) + low(b) + b.close) / 3.0;
    let tps: Vec<f64> = bars.iter().map(tp).collect();
    let nf = n as f64;
    let mut sum = 0.0;
    for i in 0..bars.len() {
        sum += tps[i];
        if i + 1 >= n {
            let mean = sum / nf;
            let md = tps[i + 1 - n..=i]
                .iter()
                .map(|t| (t - mean).abs())
                .sum::<f64>()
                / nf;
            out[0][i] = Some(if md != 0.0 {
                (tps[i] - mean) / md / 0.015
            } else {
                0.0
            });
            sum -= tps[i + 1 - n];
        }
    }
    out
}

/// `DMI`: `PDI`, `MDI`, `ADX`, `ADXR`, with Wilder's smoothing over `n` and `ADXR` over `m`.
pub fn dmi(bars: &[Bar], n: usize, m: usize) -> Vec<Vec<Option<f64>>> {
    let mut out = lines(4, bars.len());
    let nf = n as f64;
    let (mut tr_sum, mut h_sum, mut l_sum) = (0.0, 0.0, 0.0);
    let (mut mtr, mut dmp, mut dmm) = (0.0, 0.0, 0.0);
    let (mut dx_sum, mut adx) = (0.0, 0.0);
    for (i, bar) in bars.iter().enumerate() {
        let prev = &bars[i.saturating_sub(1)];
        let (h, l, pc) = (high(bar), low(bar), prev.close);
        let tr = (h - l).max((h - pc).abs()).max((pc - l).abs());
        let hhy = h - high(prev);
        let lyl = low(prev) - l;
        let up = if hhy > 0.0 && hhy > lyl { hhy } else { 0.0 };
        let down = if lyl > 0.0 && lyl > hhy { lyl } else { 0.0 };
        tr_sum += tr;
        h_sum += up;
        l_sum += down;
        if i + 1 < n {
            continue;
        }
        if i + 1 > n {
            mtr = mtr - mtr / nf + tr;
            dmp = dmp - dmp / nf + up;
            dmm = dmm - dmm / nf + down;
        } else {
            (mtr, dmp, dmm) = (tr_sum, h_sum, l_sum);
        }
        let (pdi, mdi) = if mtr != 0.0 {
            (dmp * 100.0 / mtr, dmm * 100.0 / mtr)
        } else {
            (0.0, 0.0)
        };
        out[0][i] = Some(pdi);
        out[1][i] = Some(mdi);
        let dx = if mdi + pdi != 0.0 {
            (mdi - pdi).abs() / (mdi + pdi) * 100.0
        } else {
            0.0
        };
        dx_sum += dx;
        if i + 2 >= n * 2 {
            adx = if i + 2 > n * 2 {
                (adx * (nf - 1.0) + dx) / nf
            } else {
                dx_sum / nf
            };
            out[2][i] = Some(adx);
            if i + 3 >= n * 2 + m {
                let ago = out[2][i + 1 - m].unwrap_or(0.0);
                out[3][i] = Some((ago + adx) / 2.0);
            }
        }
    }
    out
}

/// `CR`: the energy ratio over `n`, then its moving averages over `mas`, each shifted forward by
/// `ceil(period / 2.5 + 1)` bars as KLineChart draws them.
pub fn cr(bars: &[Bar], n: usize, mas: [usize; 4]) -> Vec<Vec<Option<f64>>> {
    let mut out = lines(5, bars.len());
    let prev_mid = |i: usize| mid(&bars[i.saturating_sub(1)]);
    let (mut high_sum, mut low_sum) = (0.0, 0.0);
    let mut sums = [0.0; 4];
    let mut lists: [Vec<f64>; 4] = Default::default();
    for (i, bar) in bars.iter().enumerate() {
        let pm = prev_mid(i);
        high_sum += (high(bar) - pm).max(0.0);
        low_sum += (pm - low(bar)).max(0.0);
        if i >= n {
            let out_bar = &bars[i - n];
            let out_pm = prev_mid(i - n);
            high_sum -= (high(out_bar) - out_pm).max(0.0);
            low_sum -= (out_pm - low(out_bar)).max(0.0);
        }
        if i + 1 < n {
            continue;
        }
        let value = if low_sum != 0.0 {
            high_sum / low_sum * 100.0
        } else {
            0.0
        };
        out[0][i] = Some(value);
        for (k, &p) in mas.iter().enumerate() {
            sums[k] += value;
            if i + 2 >= n + p {
                lists[k].push(sums[k] / p as f64);
                let forward = (p as f64 / 2.5 + 1.0).ceil() as usize;
                if i + 3 >= n + p + forward {
                    out[k + 1][i] = lists[k].len().checked_sub(1 + forward).map(|j| lists[k][j]);
                }
                sums[k] -= out[0][i + 1 - p].unwrap_or(0.0);
            }
        }
    }
    out
}

/// `PSY`: the share of rising closes over `n` in percent, and its mean over `m`.
pub fn psy(bars: &[Bar], n: usize, m: usize) -> Vec<Vec<Option<f64>>> {
    let mut out = lines(2, bars.len());
    let up: Vec<f64> = bars
        .iter()
        .enumerate()
        .map(|(i, b)| f64::from(u8::from(b.close - bars[i.saturating_sub(1)].close > 0.0)))
        .collect();
    let (mut count, mut sum) = (0.0, 0.0);
    for i in 0..bars.len() {
        count += up[i];
        if i + 1 >= n {
            let value = count / n as f64 * 100.0;
            out[0][i] = Some(value);
            sum += value;
            if i + 2 >= n + m {
                out[1][i] = Some(sum / m as f64);
                sum -= out[0][i + 1 - m].unwrap_or(0.0);
            }
            count -= up[i + 1 - n];
        }
    }
    out
}

/// `DMA`: `MA(short) - MA(long)` and its mean over `m`.
pub fn dma(bars: &[Bar], short: usize, long: usize, m: usize) -> Vec<Vec<Option<f64>>> {
    let mut out = lines(2, bars.len());
    let longest = short.max(long);
    let (mut sum1, mut sum2, mut dma_sum) = (0.0, 0.0, 0.0);
    for (i, bar) in bars.iter().enumerate() {
        sum1 += bar.close;
        sum2 += bar.close;
        let (mut ma1, mut ma2) = (0.0, 0.0);
        if i + 1 >= short {
            ma1 = sum1 / short as f64;
            sum1 -= bars[i + 1 - short].close;
        }
        if i + 1 >= long {
            ma2 = sum2 / long as f64;
            sum2 -= bars[i + 1 - long].close;
        }
        if i + 1 >= longest {
            let dif = ma1 - ma2;
            out[0][i] = Some(dif);
            dma_sum += dif;
            if i + 2 >= longest + m {
                out[1][i] = Some(dma_sum / m as f64);
                dma_sum -= out[0][i + 1 - m].unwrap_or(0.0);
            }
        }
    }
    out
}

/// `TRIX`: the percent change of a triple EMA over `n` (the first value is `0`), and its mean over `m`.
pub fn trix(bars: &[Bar], n: usize, m: usize) -> Vec<Vec<Option<f64>>> {
    let mut out = lines(2, bars.len());
    let nf = n as f64;
    let ema = |value: f64, prev: f64| (2.0 * value + (nf - 1.0) * prev) / (nf + 1.0);
    let (mut close_sum, mut ema1, mut ema2, mut old_tr) = (0.0, 0.0, 0.0, 0.0);
    let (mut ema1_sum, mut ema2_sum, mut trix_sum) = (0.0, 0.0, 0.0);
    for (i, bar) in bars.iter().enumerate() {
        close_sum += bar.close;
        if i + 1 < n {
            continue;
        }
        ema1 = if i + 1 > n {
            ema(bar.close, ema1)
        } else {
            close_sum / nf
        };
        ema1_sum += ema1;
        if i + 2 < n * 2 {
            continue;
        }
        ema2 = if i + 2 > n * 2 {
            ema(ema1, ema2)
        } else {
            ema1_sum / nf
        };
        ema2_sum += ema2;
        if i + 3 < n * 3 {
            continue;
        }
        let (tr, value) = if i + 3 > n * 3 {
            let tr = ema(ema2, old_tr);
            (tr, (tr - old_tr) / old_tr * 100.0)
        } else {
            (ema2_sum / nf, 0.0)
        };
        old_tr = tr;
        out[0][i] = Some(value);
        trix_sum += value;
        if i + 4 >= n * 3 + m {
            out[1][i] = Some(trix_sum / m as f64);
            trix_sum -= out[0][i + 1 - m].unwrap_or(0.0);
        }
    }
    out
}

/// `OBV`: volume added on a rising close and taken away on a falling one, and its mean over `m`.
pub fn obv(bars: &[Bar], m: usize) -> Vec<Vec<Option<f64>>> {
    let mut out = lines(2, bars.len());
    let (mut obv, mut sum) = (0.0, 0.0);
    for (i, bar) in bars.iter().enumerate() {
        let prev = bars[i.saturating_sub(1)].close;
        if bar.close < prev {
            obv -= volume(bar, 0.0);
        } else if bar.close > prev {
            obv += volume(bar, 0.0);
        }
        out[0][i] = Some(obv);
        sum += obv;
        if i + 1 >= m {
            out[1][i] = Some(sum / m as f64);
            sum -= out[0][i + 1 - m].unwrap_or(0.0);
        }
    }
    out
}

/// `VR`: the volume of rising bars plus half the unchanged over the falling plus half the unchanged, in percent,
/// over `n`, and its mean over `m`.
pub fn vr(bars: &[Bar], n: usize, m: usize) -> Vec<Vec<Option<f64>>> {
    let mut out = lines(2, bars.len());
    // Which of the three sums bar `i`'s volume goes to: rising, falling or unchanged.
    let side = |i: usize| {
        let (c, pc) = (bars[i].close, bars[i.saturating_sub(1)].close);
        if c > pc {
            0
        } else if c < pc {
            1
        } else {
            2
        }
    };
    let mut sums = [0.0; 3];
    let mut vr_sum = 0.0;
    for (i, bar) in bars.iter().enumerate() {
        sums[side(i)] += volume(bar, 0.0);
        if i + 1 >= n {
            let half = sums[2] / 2.0;
            let value = if sums[1] + half == 0.0 {
                0.0
            } else {
                (sums[0] + half) / (sums[1] + half) * 100.0
            };
            out[0][i] = Some(value);
            vr_sum += value;
            if i + 2 >= n + m {
                out[1][i] = Some(vr_sum / m as f64);
                vr_sum -= out[0][i + 1 - m].unwrap_or(0.0);
            }
            let ago = i + 1 - n;
            sums[side(ago)] -= volume(&bars[ago], 0.0);
        }
    }
    out
}

/// `WR`: for each period, `(close - highest) / (highest - lowest) * 100`, `0` over a flat window.
pub fn wr(bars: &[Bar], periods: &[usize]) -> Vec<Vec<Option<f64>>> {
    periods
        .iter()
        .map(|&p| {
            (0..bars.len())
                .map(|i| {
                    (p > 0 && i + 1 >= p).then(|| {
                        let window = &bars[i + 1 - p..=i];
                        let hn = window.iter().map(high).fold(f64::MIN, f64::max);
                        let ln = window.iter().map(low).fold(f64::MAX, f64::min);
                        let range = hn - ln;
                        if range == 0.0 {
                            0.0
                        } else {
                            (bars[i].close - hn) / range * 100.0
                        }
                    })
                })
                .collect()
        })
        .collect()
}

/// `MTM` (`ratio` false) or `ROC` (`ratio` true) over `n`, and its mean over `m`.
pub fn momentum(bars: &[Bar], n: usize, m: usize, ratio: bool) -> Vec<Vec<Option<f64>>> {
    let mut out = lines(2, bars.len());
    let mut sum = 0.0;
    for i in n..bars.len() {
        let (close, ago) = (bars[i].close, bars[i - n].close);
        let value = match (ratio, ago != 0.0) {
            (false, _) => close - ago,
            (true, true) => (close - ago) / ago * 100.0,
            (true, false) => 0.0,
        };
        out[0][i] = Some(value);
        sum += value;
        if i + 1 >= n + m {
            out[1][i] = Some(sum / m as f64);
            sum -= out[0][i + 1 - m].unwrap_or(0.0);
        }
    }
    out
}

/// `EMV`: the move of the bar's midpoint over its volume (in hundreds of millions) per unit of range, from the
/// second bar on, and its mean over `n` (KLineChart averages over the first parameter).
pub fn emv(bars: &[Bar], n: usize) -> Vec<Vec<Option<f64>>> {
    let mut out = lines(2, bars.len());
    let mut values = Vec::with_capacity(bars.len());
    let mut sum = 0.0;
    for i in 1..bars.len() {
        let bar = &bars[i];
        let (h, l, v) = (high(bar), low(bar), volume(bar, 0.0));
        let value = if v == 0.0 || h - l == 0.0 {
            0.0
        } else {
            (mid(bar) - mid(&bars[i - 1])) / (v / 100_000_000.0 / (h - l))
        };
        out[0][i] = Some(value);
        sum += value;
        values.push(value);
        if i >= n {
            out[1][i] = Some(sum / n as f64);
            sum -= values[i - n];
        }
    }
    out
}

/// `AO`: the mean of the bars' midpoints over `short` less that over `long`, once both have filled.
pub fn ao(bars: &[Bar], short: usize, long: usize) -> Vec<Vec<Option<f64>>> {
    let mut out = lines(1, bars.len());
    let longest = short.max(long);
    let (mut short_sum, mut long_sum, mut s, mut l) = (0.0, 0.0, 0.0, 0.0);
    for (i, bar) in bars.iter().enumerate() {
        short_sum += mid(bar);
        long_sum += mid(bar);
        if i + 1 >= short {
            s = short_sum / short as f64;
            short_sum -= mid(&bars[i + 1 - short]);
        }
        if i + 1 >= long {
            l = long_sum / long as f64;
            long_sum -= mid(&bars[i + 1 - long]);
        }
        if i + 1 >= longest {
            out[0][i] = Some(s - l);
        }
    }
    out
}

/// `PVT`: the running sum of each bar's percent change times its volume (`1` when missing).
pub fn pvt(bars: &[Bar]) -> Vec<Vec<Option<f64>>> {
    let mut sum = 0.0;
    vec![
        bars.iter()
            .enumerate()
            .map(|(i, bar)| {
                let prev = bars[i.saturating_sub(1)].close;
                if prev != 0.0 {
                    sum += (bar.close - prev) / prev * volume(bar, 1.0);
                }
                Some(sum)
            })
            .collect(),
    ]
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

    fn hlc(high: f64, low: f64, close: f64) -> Bar {
        bar(close, high, low, close, 1.0)
    }

    fn with_volume(values: &[(f64, Option<f64>)]) -> Vec<Bar> {
        values
            .iter()
            .map(|&(c, v)| Bar {
                volume: v,
                ..bar(c, c, c, c, 0.0)
            })
            .collect()
    }

    fn line(out: &[Vec<Option<f64>>], k: usize, expected: &[Option<f64>]) {
        assert_eq!(out[k].len(), expected.len(), "line {k}: {:?}", out[k]);
        for (i, (got, want)) in out[k].iter().zip(expected).enumerate() {
            match (got, want) {
                (None, None) => {}
                (Some(g), Some(w)) => assert!((g - w).abs() < 1e-9, "line {k} bar {i}: {g} != {w}"),
                _ => panic!("line {k} bar {i}: {got:?} != {want:?}"),
            }
        }
    }

    #[test]
    fn bias_is_the_percent_gap_from_each_mean() {
        let out = bias(&closes(&[1.0, 2.0, 3.0]), &[2, 3]);
        line(&out, 0, &[None, Some(100.0 / 3.0), Some(20.0)]);
        line(&out, 1, &[None, None, Some(50.0)]);
    }

    #[test]
    fn brar_compares_highs_and_lows_with_the_open_and_the_last_close() {
        let bars = vec![
            bar(10.0, 12.0, 9.0, 11.0, 1.0),
            bar(11.0, 13.0, 10.0, 12.0, 1.0),
        ];
        let out = brar(&bars, 1);
        line(&out, 0, &[Some(50.0), Some(200.0)]);
        line(&out, 1, &[Some(200.0), Some(200.0)]);
    }

    #[test]
    fn cci_scales_the_typical_price_by_its_mean_deviation() {
        let out = cci(&closes(&[1.0, 2.0, 3.0, 3.0]), 3);
        line(
            &out,
            0,
            &[
                None,
                None,
                Some(100.0),
                Some(1.0 / 3.0 / (4.0 / 9.0) / 0.015),
            ],
        );
        assert!(
            cci(&closes(&[5.0; 4]), 2)[0][1..]
                .iter()
                .all(|v| *v == Some(0.0))
        );
    }

    #[test]
    fn dmi_smooths_the_directional_moves_and_their_index() {
        let bars: Vec<Bar> = (0..6)
            .map(|i| hlc(10.0 + f64::from(i), 8.0 + f64::from(i), 9.0 + f64::from(i)))
            .collect();
        let out = dmi(&bars, 3, 2);
        let pdi3 = (2.0 - 2.0 / 3.0 + 1.0) * 100.0 / 6.0;
        line(
            &out,
            0,
            &[
                None,
                None,
                Some(200.0 / 6.0),
                Some(pdi3),
                out[0][4],
                out[0][5],
            ],
        );
        line(
            &out,
            1,
            &[None, None, Some(0.0), Some(0.0), Some(0.0), Some(0.0)],
        );
        line(&out, 2, &[None, None, None, None, Some(100.0), Some(100.0)]);
        line(&out, 3, &[None, None, None, None, None, Some(100.0)]);
    }

    #[test]
    fn cr_shifts_each_average_forward() {
        let bars: Vec<Bar> = [1.0, 2.0, 1.5, 3.0, 2.0, 4.0]
            .iter()
            .map(|&c| hlc(c + 0.5, c - 0.5, c))
            .collect();
        let out = cr(&bars, 2, [1, 1, 1, 1]);
        assert_eq!(out[0][0], None);
        assert!(out[0][1].is_some());
        // An average over one bar is the CR itself, drawn two bars later (ceil(1 / 2.5 + 1)).
        for k in 1..5 {
            assert_eq!(&out[k][..3], &[None, None, None]);
            assert_eq!(out[k][3], out[0][1]);
            assert_eq!(out[k][5], out[0][3]);
        }
    }

    #[test]
    fn psy_counts_rising_closes() {
        let out = psy(&closes(&[1.0, 2.0, 1.0, 2.0, 3.0]), 2, 2);
        line(
            &out,
            0,
            &[None, Some(50.0), Some(50.0), Some(50.0), Some(100.0)],
        );
        line(&out, 1, &[None, None, Some(50.0), Some(50.0), Some(75.0)]);
    }

    #[test]
    fn dma_is_the_gap_between_two_means() {
        let out = dma(&closes(&[1.0, 2.0, 3.0, 4.0]), 1, 2, 2);
        line(&out, 0, &[None, Some(0.5), Some(0.5), Some(0.5)]);
        line(&out, 1, &[None, None, Some(0.5), Some(0.5)]);
    }

    #[test]
    fn trix_starts_at_zero_then_tracks_the_triple_average() {
        let out = trix(&closes(&[1.0, 2.0, 4.0]), 1, 1);
        line(&out, 0, &[Some(0.0), Some(100.0), Some(100.0)]);
        line(&out, 1, &[Some(0.0), Some(100.0), Some(100.0)]);
    }

    #[test]
    fn obv_adds_rising_and_takes_falling_volume() {
        let bars = with_volume(&[
            (1.0, Some(10.0)),
            (2.0, Some(20.0)),
            (1.0, Some(30.0)),
            (1.0, Some(40.0)),
        ]);
        let out = obv(&bars, 2);
        line(&out, 0, &[Some(0.0), Some(20.0), Some(-10.0), Some(-10.0)]);
        line(&out, 1, &[None, Some(10.0), Some(5.0), Some(-10.0)]);
    }

    #[test]
    fn vr_splits_unchanged_volume_between_both_sides() {
        let bars = with_volume(&[
            (1.0, Some(10.0)),
            (2.0, Some(20.0)),
            (1.0, Some(30.0)),
            (1.0, Some(40.0)),
        ]);
        let out = vr(&bars, 2, 1);
        line(&out, 0, &[None, Some(500.0), Some(200.0 / 3.0), Some(40.0)]);
        line(&out, 1, &[None, Some(500.0), Some(200.0 / 3.0), Some(40.0)]);
    }

    #[test]
    fn wr_places_the_close_in_the_window_range() {
        let out = wr(&closes(&[1.0, 3.0, 2.0, 2.0]), &[2]);
        line(&out, 0, &[None, Some(0.0), Some(-100.0), Some(0.0)]);
    }

    #[test]
    fn mtm_and_roc_compare_with_the_close_n_bars_back() {
        let bars = closes(&[1.0, 2.0, 4.0]);
        let mtm = momentum(&bars, 1, 2, false);
        line(&mtm, 0, &[None, Some(1.0), Some(2.0)]);
        line(&mtm, 1, &[None, None, Some(1.5)]);
        let roc = momentum(&bars, 1, 2, true);
        line(&roc, 0, &[None, Some(100.0), Some(100.0)]);
        line(&roc, 1, &[None, None, Some(100.0)]);
    }

    #[test]
    fn emv_divides_the_midpoint_move_by_volume_per_range() {
        let bars = vec![bar(1.0, 2.0, 0.0, 1.0, 1e8), bar(3.0, 4.0, 2.0, 3.0, 1e8)];
        let out = emv(&bars, 1);
        line(&out, 0, &[None, Some(4.0)]);
        line(&out, 1, &[None, Some(4.0)]);
    }

    #[test]
    fn ao_subtracts_the_long_midpoint_mean() {
        let out = ao(&closes(&[1.0, 2.0, 3.0]), 1, 2);
        line(&out, 0, &[None, Some(0.5), Some(0.5)]);
    }

    #[test]
    fn pvt_weights_each_change_by_volume_or_one() {
        let out = pvt(&with_volume(&[
            (1.0, Some(10.0)),
            (2.0, Some(10.0)),
            (1.0, None),
        ]));
        line(&out, 0, &[Some(0.0), Some(10.0), Some(9.5)]);
    }

    #[test]
    fn compute_runs_every_study_and_drops_non_finite_values() {
        let bars: Vec<Bar> = (0..160)
            .map(|i| {
                let c = 10.0 + (f64::from(i) * 0.7).sin() * 3.0;
                bar(c - 0.2, c + 1.0, c - 1.0, c, 1000.0 + f64::from(i))
            })
            .collect();
        for name in IndicatorName::ALL {
            let expanded = name.expand(&[]);
            let [super::super::Indicator::Study(spec)] = expanded.as_slice() else {
                continue;
            };
            let out = compute(&bars, *spec);
            assert!(!out.is_empty(), "{name:?}");
            for line in &out {
                assert_eq!(line.len(), bars.len(), "{name:?}");
                assert!(line.iter().flatten().all(|v| v.is_finite()), "{name:?}");
                assert!(line[159].is_some(), "{name:?} has no value at the last bar");
            }
        }
        // A flat run makes TRIX divide by zero: it leaves gaps, not infinities.
        let flat = closes(&[0.0; 5]);
        let spec = StudySpec::new(IndicatorName::Trix, &[1.0, 1.0]);
        assert!(compute(&flat, spec)[0][1..].iter().all(Option::is_none));
    }
}
