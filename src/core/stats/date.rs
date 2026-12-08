use std::fmt;
use std::str::FromStr;

use super::StatsError;

/// A proleptic Gregorian calendar date (`year`, `month`, `day`).
///
/// Field ordering matches chronological ordering so derived `Ord` sorts dates
/// ascending from earliest to latest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

impl Date {
    /// Constructs a validated Gregorian calendar date.
    ///
    /// Rejects months outside `1..=12` and days outside `1..=days_in_month(year, month)`.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, StatsError> {
        if !(1..=12).contains(&month) {
            return Err(StatsError::InvalidDate { year, month, day });
        }
        let max_day = Self::days_in_month(year, month);
        if day == 0 || day > max_day {
            return Err(StatsError::InvalidDate { year, month, day });
        }
        Ok(Self { year, month, day })
    }

    /// Parses an ISO-8601 extended date string (`YYYY-MM-DD`).
    pub fn from_iso(s: &str) -> Result<Self, StatsError> {
        let mut parts = s.split('-');
        let (Some(y_str), Some(m_str), Some(d_str), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(StatsError::InvalidDateFormat);
        };
        if y_str.len() != 4 || m_str.len() != 2 || d_str.len() != 2 {
            return Err(StatsError::InvalidDateFormat);
        }
        let year: i32 = y_str.parse().map_err(|_| StatsError::InvalidDateFormat)?;
        let month: u8 = m_str.parse().map_err(|_| StatsError::InvalidDateFormat)?;
        let day: u8 = d_str.parse().map_err(|_| StatsError::InvalidDateFormat)?;
        Self::new(year, month, day)
    }

    /// Returns the calendar year.
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Returns the calendar month in `1..=12`.
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Returns the day of the month in `1..=31`.
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Returns `true` if `year` is a leap year in the proleptic Gregorian calendar
    /// (divisible by 4, except centuries not divisible by 400).
    pub const fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
    }

    /// Returns the number of calendar days in `(year, month)`.
    /// Returns `0` if `month` is outside `1..=12`.
    pub const fn days_in_month(year: i32, month: u8) -> u8 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => {
                if Self::is_leap_year(year) {
                    29
                } else {
                    28
                }
            }
            _ => 0,
        }
    }

    /// Returns the signed count of calendar days since the Unix epoch (`1970-01-01`).
    ///
    /// Implements Howard Hinnant's published `days_from_civil` algorithm (2013,
    /// *chrono-Compatible Low-Level Date Algorithms*, standardized in C++20 `<chrono>`).
    pub const fn days_since_epoch(self) -> i64 {
        let y = (self.year as i64) - if self.month <= 2 { 1 } else { 0 };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = self.month as i64;
        let d = self.day as i64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// Returns the signed number of calendar days from `self` to `later` (`later - self`).
    pub const fn days_until(self, later: Self) -> i64 {
        later.days_since_epoch() - self.days_since_epoch()
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for Date {
    type Err = StatsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_iso(s)
    }
}
