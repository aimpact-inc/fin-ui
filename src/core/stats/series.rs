use super::{Date, StatsError};

/// Conventional number of trading days per calendar year for daily return series.
pub const TRADING_DAYS_PER_YEAR: f64 = 252.0;

/// A single dated periodic return observation (simple return, e.g. `0.01` for +1%).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReturnPoint {
    /// Observation date.
    pub date: Date,
    /// Simple periodic return (`(P_t / P_{t-1}) - 1`).
    pub value: f64,
}

/// A validated, non-empty, strictly chronologically ordered series of dated simple returns.
///
/// Validation happens once at construction: every date is strictly ascending,
/// dates and returns have identical non-zero length, and every return is finite.
#[derive(Debug, Clone, PartialEq)]
pub struct ReturnSeries {
    dates: Vec<Date>,
    returns: Vec<f64>,
}

impl ReturnSeries {
    /// Constructs a validated `ReturnSeries` from parallel `dates` and `returns` vectors.
    pub fn new(dates: Vec<Date>, returns: Vec<f64>) -> Result<Self, StatsError> {
        if dates.len() != returns.len() {
            return Err(StatsError::MismatchedLengths {
                expected: dates.len(),
                actual: returns.len(),
            });
        }
        if dates.is_empty() {
            return Err(StatsError::EmptySeries);
        }
        for i in 1..dates.len() {
            if dates[i] <= dates[i - 1] {
                return Err(StatsError::UnsortedDates {
                    index: i,
                    previous: dates[i - 1],
                    current: dates[i],
                });
            }
        }
        for (i, &r) in returns.iter().enumerate() {
            if !r.is_finite() {
                return Err(StatsError::NonFiniteValue { index: i });
            }
        }
        Ok(Self { dates, returns })
    }

    /// Constructs a validated `ReturnSeries` from a slice of [`ReturnPoint`] values.
    pub fn from_points(points: &[ReturnPoint]) -> Result<Self, StatsError> {
        let mut dates = Vec::with_capacity(points.len());
        let mut returns = Vec::with_capacity(points.len());
        for p in points {
            dates.push(p.date);
            returns.push(p.value);
        }
        Self::new(dates, returns)
    }

    /// Returns the strictly ascending observation dates.
    pub fn dates(&self) -> &[Date] {
        &self.dates
    }

    /// Returns the validated finite simple returns.
    pub fn returns(&self) -> &[f64] {
        &self.returns
    }

    /// Returns the number of observations (guaranteed `>= 1`).
    pub fn len(&self) -> usize {
        self.returns.len()
    }

    /// Always returns `false` because empty series are rejected at construction.
    pub fn is_empty(&self) -> bool {
        self.returns.is_empty()
    }

    /// Returns the earliest date in the series.
    pub fn first_date(&self) -> Date {
        self.dates[0]
    }

    /// Returns the latest date in the series.
    pub fn last_date(&self) -> Date {
        self.dates[self.dates.len() - 1]
    }
}

pub(super) fn validate_aligned(a: &ReturnSeries, b: &ReturnSeries) -> Result<(), StatsError> {
    if a.len() != b.len() {
        return Err(StatsError::MismatchedLengths {
            expected: a.len(),
            actual: b.len(),
        });
    }
    for (i, (&da, &db)) in a.dates().iter().zip(b.dates().iter()).enumerate() {
        if da != db {
            return Err(StatsError::MismatchedDates {
                index: i,
                expected: da,
                actual: db,
            });
        }
    }
    Ok(())
}

pub(super) fn validate_periods(periods_per_year: f64) -> Result<(), StatsError> {
    if !periods_per_year.is_finite() || periods_per_year <= 0.0 {
        return Err(StatsError::InvalidParameter {
            name: "periods_per_year",
            reason: "must be finite and strictly positive",
        });
    }
    Ok(())
}

pub(super) fn validate_finite_param(name: &'static str, value: f64) -> Result<(), StatsError> {
    if !value.is_finite() {
        return Err(StatsError::InvalidParameter {
            name,
            reason: "must be finite",
        });
    }
    Ok(())
}
