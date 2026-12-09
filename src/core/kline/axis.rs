//! Horizontal time axis tick selection for both sessions a chart can have.
//!
//! Bars are placed by index, one slot each. In a [`Session::TradingDay`] series a bar is a `YYYY-MM-DD` session and
//! closed days take no slot; ticks are prioritized by calendar boundary (`Year` > `Month` > week start > individual
//! trading day). In a [`Session::Continuous`] series (a 24/7 market) a bar is keyed by a UTC timestamp
//! ([`UtcDateTime`]); ticks fall on clock boundaries (`Year` > `Month` > week > day > 12h > 6h > 3h > 1h > 30m >
//! 15m > 5m > 1m), all in UTC, so no daylight-saving shift moves them. Either way, consecutive labels never overlap.

use std::ops::Range;

/// How a series' bars are keyed in time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Session {
    /// One bar per trading session, keyed by its `YYYY-MM-DD` date; closed days take no slot.
    #[default]
    TradingDay,
    /// A market that never closes: bars keyed by UTC timestamps ([`UtcDateTime::parse`]), ticks on clock boundaries.
    Continuous,
}

/// Calendar boundary granularity of a date tick; the view uses this to format the label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateTickKind {
    /// First bar of a new calendar year.
    Year,
    /// First bar of a new calendar month.
    Month,
    /// A week boundary or an individual day within a month.
    Day,
    /// An intraday clock boundary (hour or minute) of a [`Session::Continuous`] series.
    Time,
}

/// A UTC date and time to the second, parsed from an ISO-8601 timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UtcDateTime {
    /// Gregorian year.
    pub year: i32,
    /// Month, `1..=12`.
    pub month: u8,
    /// Day of the month, `1..=31`.
    pub day: u8,
    /// Hour, `0..=23`.
    pub hour: u8,
    /// Minute, `0..=59`.
    pub minute: u8,
    /// Second, `0..=59`.
    pub second: u8,
}

impl UtcDateTime {
    /// Parses `YYYY-MM-DDTHH:MM:SSZ`, with optional fractional seconds (`.000Z`, as JavaScript's `toISOString`
    /// writes), which are dropped. Only UTC (`Z`) is accepted; an offset, a missing part, or an impossible date or
    /// time (`02-30`, `24:00`) is rejected.
    pub fn parse(s: &str) -> Option<Self> {
        let b = s.as_bytes();
        if b.len() < 20
            || b[4] != b'-'
            || b[7] != b'-'
            || b[10] != b'T'
            || b[13] != b':'
            || b[16] != b':'
            || b[b.len() - 1] != b'Z'
        {
            return None;
        }
        match &b[19..b.len() - 1] {
            [] => {}
            [b'.', fraction @ ..]
                if (1..=9).contains(&fraction.len()) && fraction.iter().all(u8::is_ascii_digit) => {
            }
            _ => return None,
        }
        let year = parse_digits(&b[0..4])? as i32;
        let month = parse_digits(&b[5..7])? as u8;
        let day = parse_digits(&b[8..10])? as u8;
        let hour = parse_digits(&b[11..13])? as u8;
        let minute = parse_digits(&b[14..16])? as u8;
        let second = parse_digits(&b[17..19])? as u8;
        if !(1..=12).contains(&month)
            || day == 0
            || day > days_in_month(year, month)
            || hour > 23
            || minute > 59
            || second > 59
        {
            return None;
        }
        Some(Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
        })
    }

    /// The reader's form, to the minute: `2026-12-04 08:00 UTC`.
    #[must_use]
    pub fn minute_text(self) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02} UTC",
            self.year, self.month, self.day, self.hour, self.minute
        )
    }

    /// The date and time `secs` seconds after 1970-01-01T00:00:00Z.
    pub fn from_unix_seconds(secs: i64) -> Self {
        let days = secs.div_euclid(DAY);
        let rem = secs.rem_euclid(DAY);
        let (year, month, day) = civil_from_days(days);
        Self {
            year,
            month,
            day,
            hour: (rem / HOUR) as u8,
            minute: (rem % HOUR / MINUTE) as u8,
            second: (rem % MINUTE) as u8,
        }
    }

    /// Seconds since 1970-01-01T00:00:00Z.
    pub fn unix_seconds(&self) -> i64 {
        days_from_civil(self.year, i32::from(self.month), i32::from(self.day)) * DAY
            + i64::from(self.hour) * HOUR
            + i64::from(self.minute) * MINUTE
            + i64::from(self.second)
    }
}

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// The intraday clock boundaries of a continuous axis, coarsest first: a bar whose time is a multiple of one is a
/// candidate of that tier.
const CLOCK_TIERS: [i64; 8] = [
    12 * HOUR,
    6 * HOUR,
    3 * HOUR,
    HOUR,
    30 * MINUTE,
    15 * MINUTE,
    5 * MINUTE,
    MINUTE,
];

/// One selected tick on the trading-day axis before x projection and text formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateTick {
    /// Index of the bar in the full series.
    pub index: usize,
    /// Granularity hint for label formatting.
    pub kind: DateTickKind,
}

/// Parsed Gregorian calendar date (`YYYY-MM-DD`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CalendarDate {
    year: i32,
    month: u8,
    day: u8,
    /// Monday-based week index (`(days_since_epoch + 3).div_euclid(7)`).
    week: i64,
}

/// Selects non-overlapping date ticks from `dates` within `visible` given bar `spacing` (points per bar) and
/// `label_width` (minimum center-to-center distance reserved per tick label, in points).
///
/// Dates are expected in `YYYY-MM-DD` format; unparseable entries are skipped.
/// Boundary detection compares each visible bar `i` against `i - 1` when `i > 0` so boundaries at `visible.start`
/// are recognized accurately.
pub fn date_ticks<S: AsRef<str>>(
    dates: &[S],
    visible: Range<usize>,
    spacing: f32,
    label_width: f32,
) -> Vec<DateTick> {
    if dates.is_empty() || !spacing.is_finite() || spacing <= 0.0 || !label_width.is_finite() {
        return Vec::new();
    }
    let start = visible.start.min(dates.len());
    let end = visible.end.min(dates.len());
    if start >= end {
        return Vec::new();
    }

    let min_bars = (label_width.max(1.0) / spacing).ceil().max(1.0) as usize;

    let mut years = Vec::new();
    let mut months = Vec::new();
    let mut weeks = Vec::new();
    let mut days = Vec::new();

    let mut prev = if start > 0 {
        parse_ymd(dates[start - 1].as_ref())
    } else {
        None
    };

    for (i, raw) in dates.iter().enumerate().take(end).skip(start) {
        let Some(curr) = parse_ymd(raw.as_ref()) else {
            continue;
        };
        if let Some(p) = prev {
            if curr.year != p.year {
                years.push(i);
            } else if curr.month != p.month {
                months.push(i);
            } else if curr.week != p.week {
                weeks.push(i);
            } else {
                days.push(i);
            }
        } else {
            days.push(i);
        }
        prev = Some(curr);
    }

    let mut placed: Vec<DateTick> = Vec::new();
    place_tier(&mut placed, &years, DateTickKind::Year, min_bars);
    place_tier(&mut placed, &months, DateTickKind::Month, min_bars);
    place_tier(&mut placed, &weeks, DateTickKind::Day, min_bars);
    place_tier(&mut placed, &days, DateTickKind::Day, min_bars);

    placed.sort_by_key(|t| t.index);
    placed
}

/// Selects non-overlapping clock ticks from the UTC timestamps `times` (see [`UtcDateTime::parse`]) within `visible`,
/// with `spacing` and `label_width` as in [`date_ticks`]. Unparseable entries are skipped.
///
/// A bar that starts a new year, month, week (Monday) or day, compared with the bar before it, is a candidate of that
/// tier, so a missing midnight bar moves the day's tick to the first bar after it. Within a day a bar is a candidate
/// of the coarsest clock boundary its own time falls on (12h, 6h, 3h, 1h, 30m, 15m, 5m, 1m), so intraday labels
/// always read as round times.
pub fn time_ticks<S: AsRef<str>>(
    times: &[S],
    visible: Range<usize>,
    spacing: f32,
    label_width: f32,
) -> Vec<DateTick> {
    if times.is_empty() || !spacing.is_finite() || spacing <= 0.0 || !label_width.is_finite() {
        return Vec::new();
    }
    let start = visible.start.min(times.len());
    let end = visible.end.min(times.len());
    if start >= end {
        return Vec::new();
    }
    let min_bars = (label_width.max(1.0) / spacing).ceil().max(1.0) as usize;

    // Year, month, week, day, then one tier per clock boundary, then the bars on none of them.
    let mut tiers: Vec<Vec<usize>> = vec![Vec::new(); 4 + CLOCK_TIERS.len() + 1];
    let parse = |i: usize| UtcDateTime::parse(times[i].as_ref());
    let mut prev = if start > 0 { parse(start - 1) } else { None };
    for i in start..end {
        let Some(curr) = parse(i) else {
            continue;
        };
        let secs = curr.unix_seconds();
        let tier = match prev {
            Some(p) if curr.year != p.year => 0,
            Some(p) if curr.month != p.month => 1,
            Some(p) if week_of(secs) != week_of(p.unix_seconds()) => 2,
            Some(p) if (curr.year, curr.month, curr.day) != (p.year, p.month, p.day) => 3,
            // Without a bar before it, only the bar's own time tells: midnight starts a day.
            None if secs.rem_euclid(DAY) == 0 => 3,
            _ => CLOCK_TIERS
                .iter()
                .position(|period| secs.rem_euclid(*period) == 0)
                .map_or(tiers.len() - 1, |k| 4 + k),
        };
        tiers[tier].push(i);
        prev = Some(curr);
    }

    let mut placed: Vec<DateTick> = Vec::new();
    for (tier, candidates) in tiers.iter().enumerate() {
        let kind = match tier {
            0 => DateTickKind::Year,
            1 => DateTickKind::Month,
            2 | 3 => DateTickKind::Day,
            _ => DateTickKind::Time,
        };
        place_tier(&mut placed, candidates, kind, min_bars);
    }
    placed.sort_by_key(|t| t.index);
    placed
}

/// The Monday-based week of a time in seconds since the epoch.
fn week_of(secs: i64) -> i64 {
    // 1970-01-01 (day 0) was a Thursday (weekday 3 with Monday = 0).
    (secs.div_euclid(DAY) + 3).div_euclid(7)
}

/// Inserts candidate indices from one priority tier whenever each candidate stays at least `min_bars` away from
/// every already-placed tick.
fn place_tier(
    placed: &mut Vec<DateTick>,
    candidates: &[usize],
    kind: DateTickKind,
    min_bars: usize,
) {
    if candidates.is_empty() {
        return;
    }
    // Keep `placed` sorted for O(log n) neighbor checks.
    placed.sort_by_key(|t| t.index);
    for &idx in candidates {
        let pos = placed.partition_point(|t| t.index < idx);
        let clear_left = pos == 0 || idx - placed[pos - 1].index >= min_bars;
        let clear_right = pos == placed.len() || placed[pos].index - idx >= min_bars;
        if clear_left && clear_right {
            placed.insert(pos, DateTick { index: idx, kind });
        }
    }
}

/// Parses an ASCII `YYYY-MM-DD` date string without external crates.
fn parse_ymd(s: &str) -> Option<CalendarDate> {
    let b = s.as_bytes();
    if b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let year = parse_digits(&b[0..4])? as i32;
    let month = parse_digits(&b[5..7])? as u8;
    let day = parse_digits(&b[8..10])? as u8;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let days = days_from_civil(year, month as i32, day as i32);
    // 1970-01-01 (days = 0) was Thursday (weekday 3 with Monday = 0).
    let week = (days + 3).div_euclid(7);
    Some(CalendarDate {
        year,
        month,
        day,
        week,
    })
}

fn parse_digits(bytes: &[u8]) -> Option<u32> {
    let mut val = 0u32;
    for &c in bytes {
        if !c.is_ascii_digit() {
            return None;
        }
        val = val * 10 + (c - b'0') as u32;
    }
    Some(val)
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Howard Hinnant's days-since-1970-01-01-to-Gregorian-civil-date algorithm.
fn civil_from_days(z: i64) -> (i32, u8, u8) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    (y as i32, m as u8, d as u8)
}

/// Howard Hinnant's Gregorian civil-date-to-days-since-1970-01-01 algorithm.
fn days_from_civil(y: i32, m: i32, d: i32) -> i64 {
    let y = (y as i64) - if m <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = y - era * 400; // [0, 399]
    let m = m as i64;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + (d as i64) - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Generates weekday-only (`Mon..Fri`) `YYYY-MM-DD` strings starting from `(year, month, day)`.
    fn trading_days(start_y: i32, start_m: u8, start_d: u8, count: usize) -> Vec<String> {
        let mut days = days_from_civil(start_y, start_m as i32, start_d as i32);
        let mut out = Vec::with_capacity(count);
        while out.len() < count {
            let weekday = (days + 3).rem_euclid(7); // 0=Mon .. 6=Sun
            if weekday < 5 {
                let (y, m, d) = civil_from_days(days);
                out.push(format!("{y:04}-{m:02}-{d:02}"));
            }
            days += 1;
        }
        out
    }

    #[test]
    fn year_beats_month_and_labels_never_overlap() {
        // ~150 trading days crossing Dec 2025 -> Jan 2026 -> Jul 2026.
        let dates = trading_days(2025, 11, 3, 150);
        let spacing = 3.0;
        let label_width = 72.0; // min_bars = 24 (~1.1 months)
        let ticks = date_ticks(&dates, 0..dates.len(), spacing, label_width);

        assert!(!ticks.is_empty());
        // The first trading day of 2026 must be chosen as a Year tick.
        let jan_2026 = dates.iter().position(|d| d.starts_with("2026-")).unwrap();
        assert!(ticks.contains(&DateTick {
            index: jan_2026,
            kind: DateTickKind::Year
        }));

        // No consecutive ticks may overlap.
        for pair in ticks.windows(2) {
            let dist_px = (pair[1].index - pair[0].index) as f32 * spacing;
            assert!(
                dist_px >= label_width,
                "overlap between {:?} and {:?}: {dist_px} < {label_width}",
                pair[0],
                pair[1]
            );
        }
    }

    #[test]
    fn zoomed_in_picks_week_and_day_boundaries_without_overlap() {
        let dates = trading_days(2026, 3, 2, 20); // 4 trading weeks in March 2026
        let spacing = 18.0;
        let label_width = 60.0; // min_bars = 4 (~1 week)
        let ticks = date_ticks(&dates, 0..dates.len(), spacing, label_width);
        assert!(ticks.len() >= 3);
        assert!(ticks.iter().all(|t| t.kind == DateTickKind::Day));
        for pair in ticks.windows(2) {
            assert!((pair[1].index - pair[0].index) as f32 * spacing >= label_width);
        }
    }

    #[test]
    fn detects_month_boundary_at_visible_start_using_previous_bar() {
        let dates = ["2026-01-30", "2026-02-02", "2026-02-03", "2026-02-04"];
        let ticks = date_ticks(&dates, 1..4, 30.0, 60.0);
        assert_eq!(
            ticks[0],
            DateTick {
                index: 1,
                kind: DateTickKind::Month
            }
        );
    }

    /// `count` UTC timestamps `step` seconds apart from `start`, as ISO-8601 strings.
    fn utc_series(start: &str, step: i64, count: usize) -> Vec<String> {
        let t0 = UtcDateTime::parse(start).unwrap().unix_seconds();
        (0..count as i64)
            .map(|k| {
                let t = UtcDateTime::from_unix_seconds(t0 + k * step);
                format!(
                    "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
                    t.year, t.month, t.day, t.hour, t.minute, t.second
                )
            })
            .collect()
    }

    #[test]
    fn utc_timestamps_parse_strictly_and_round_trip() {
        let t = UtcDateTime::parse("2000-01-01T00:00:00Z").unwrap();
        assert_eq!(t.unix_seconds(), 946_684_800);
        assert_eq!(UtcDateTime::from_unix_seconds(946_684_800), t);
        // JavaScript's toISOString form; the fraction is dropped.
        let ms = UtcDateTime::parse("2026-12-04T08:05:09.123Z").unwrap();
        assert_eq!((ms.hour, ms.minute, ms.second), (8, 5, 9));
        assert!(UtcDateTime::parse("2028-02-29T00:00:00Z").is_some());
        for bad in [
            "2026-12-04",
            "2026-12-04T08:00Z",
            "2026-12-04T08:00:00",
            "2026-12-04 08:00:00Z",
            "2026-12-04T08:00:00+08:00",
            "2026-12-04T08:00:00.Z",
            "2026-12-04T08:00:00.1234567890Z",
            "2026-02-29T00:00:00Z",
            "2026-04-31T00:00:00Z",
            "2026-12-04T24:00:00Z",
            "2026-12-04T08:60:00Z",
            "2026-1a-04T08:00:00Z",
        ] {
            assert_eq!(UtcDateTime::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn continuous_ticks_rank_month_week_day_then_clock_hours_and_keep_weekends() {
        // Hourly bars from Friday 2026-11-27 for ten days: a weekend, Monday 11-30 and December 1.
        let times = utc_series("2026-11-27T00:00:00Z", 3600, 240);
        let ticks = time_ticks(&times, 0..times.len(), 10.0, 60.0); // min_bars = 6 (six hours)
        let at = |t: &DateTick| UtcDateTime::parse(&times[t.index]).unwrap();
        // One tick every six hours, each on the clock: a date at midnight, the time otherwise.
        assert_eq!(ticks.len(), 40);
        for t in &ticks {
            let time = at(t);
            assert_eq!((time.hour % 6, time.minute), (0, 0));
            let want = match (time.month, time.day, time.hour) {
                (12, 1, 0) => DateTickKind::Month,
                (_, _, 0) => DateTickKind::Day,
                _ => DateTickKind::Time,
            };
            assert_eq!(t.kind, want, "{}", times[t.index]);
        }
        // Saturday and Sunday keep their slots and their date ticks.
        for weekend in ["2026-11-28T00:00:00Z", "2026-11-29T00:00:00Z"] {
            let index = times.iter().position(|s| s == weekend).unwrap();
            assert!(ticks.contains(&DateTick {
                index,
                kind: DateTickKind::Day
            }));
        }

        // Zoomed out on 4h bars over the new year, the year's first bar wins.
        let times = utc_series("2026-12-20T00:00:00Z", 4 * 3600, 120);
        let ticks = time_ticks(&times, 0..times.len(), 2.0, 60.0); // min_bars = 30 (five days)
        let jan_1 = times
            .iter()
            .position(|s| s == "2027-01-01T00:00:00Z")
            .unwrap();
        assert!(ticks.contains(&DateTick {
            index: jan_1,
            kind: DateTickKind::Year
        }));
        for pair in ticks.windows(2) {
            assert!(pair[1].index - pair[0].index >= 30);
        }
    }

    #[test]
    fn continuous_ticks_stay_on_utc_hours_through_daylight_saving_changes() {
        // US clocks change on 2026-03-08 and European ones on 2026-03-29; UTC does not.
        let times = utc_series("2026-03-07T00:00:00Z", 3600, 24 * 23);
        let ticks = time_ticks(&times, 0..times.len(), 10.0, 60.0);
        assert_eq!(ticks.len(), 23 * 4);
        for (k, t) in ticks.iter().enumerate() {
            assert_eq!(t.index, k * 6);
            let time = UtcDateTime::parse(&times[t.index]).unwrap();
            assert_eq!(time.hour as usize, (k % 4) * 6);
        }
    }

    #[test]
    fn skips_invalid_dates_gracefully() {
        let dates = ["", "bad", "2026-01-05", "2026-02-02"];
        let ticks = date_ticks(&dates, 0..4, 40.0, 40.0);
        assert_eq!(
            ticks,
            vec![
                DateTick {
                    index: 2,
                    kind: DateTickKind::Day
                },
                DateTick {
                    index: 3,
                    kind: DateTickKind::Month
                },
            ]
        );
    }
}
