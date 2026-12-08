use std::fmt;

use super::Date;

/// Errors returned by portfolio and return statistics computations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatsError {
    /// An input series or collection of series was empty.
    EmptySeries,
    /// An input series did not contain enough observations for the requested statistic.
    InsufficientData {
        /// Minimum number of observations required.
        required: usize,
        /// Actual number of observations supplied.
        actual: usize,
    },
    /// Two inputs expected to share the same length had different lengths.
    MismatchedLengths {
        /// Expected length.
        expected: usize,
        /// Actual length encountered.
        actual: usize,
    },
    /// Two aligned dated series disagreed on the date at `index`.
    MismatchedDates {
        /// Zero-based index of the first mismatch.
        index: usize,
        /// Date in the reference series.
        expected: Date,
        /// Date in the compared series.
        actual: Date,
    },
    /// Dates in a series were not strictly ascending (duplicate or out-of-order).
    UnsortedDates {
        /// Zero-based index where ordering failed.
        index: usize,
        /// Previous date.
        previous: Date,
        /// Current date (`<= previous`).
        current: Date,
    },
    /// A calendar date was invalid (out-of-range month or day for that year/month).
    InvalidDate {
        /// Calendar year.
        year: i32,
        /// Calendar month (expected `1..=12`).
        month: u8,
        /// Calendar day of month.
        day: u8,
    },
    /// An ISO-8601 date string (`YYYY-MM-DD`) could not be parsed.
    InvalidDateFormat,
    /// A return or factor observation was `NaN` or infinite.
    NonFiniteValue {
        /// Zero-based index of the non-finite observation.
        index: usize,
    },
    /// Compounded wealth reached or dropped below zero where strictly positive
    /// wealth is required (for example, CAGR or drawdown computation).
    NonPositiveWealth {
        /// Zero-based index where wealth became non-positive.
        index: usize,
    },
    /// A statistic requires non-zero dispersion (variance, volatility, downside
    /// deviation, or value spread), which was zero.
    ZeroVariance {
        /// Name of the metric or quantity whose dispersion was zero.
        context: &'static str,
    },
    /// A ratio statistic had a zero denominator (for example, zero max drawdown
    /// in Calmar, zero losing trades in profit factor / payoff ratio, or zero
    /// elapsed calendar days in CAGR).
    ZeroDenominator {
        /// Name of the metric or quantity whose denominator was zero.
        context: &'static str,
    },
    /// The OLS design matrix was rank-deficient or collinear.
    SingularMatrix,
    /// A caller-supplied parameter was outside its valid domain.
    InvalidParameter {
        /// Parameter name.
        name: &'static str,
        /// Description of the violated constraint.
        reason: &'static str,
    },
}

impl fmt::Display for StatsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySeries => write!(f, "input series is empty"),
            Self::InsufficientData { required, actual } => {
                write!(
                    f,
                    "insufficient data: need at least {required} observations, got {actual}"
                )
            }
            Self::MismatchedLengths { expected, actual } => {
                write!(f, "mismatched lengths: expected {expected}, got {actual}")
            }
            Self::MismatchedDates {
                index,
                expected,
                actual,
            } => write!(
                f,
                "mismatched dates at index {index}: expected {expected}, got {actual}"
            ),
            Self::UnsortedDates {
                index,
                previous,
                current,
            } => write!(
                f,
                "dates must be strictly ascending: index {index} has {current} after {previous}"
            ),
            Self::InvalidDate { year, month, day } => {
                write!(f, "invalid calendar date: {year:04}-{month:02}-{day:02}")
            }
            Self::InvalidDateFormat => {
                write!(f, "invalid ISO-8601 date format (expected YYYY-MM-DD)")
            }
            Self::NonFiniteValue { index } => {
                write!(f, "non-finite value at index {index}")
            }
            Self::NonPositiveWealth { index } => {
                write!(f, "compounded wealth became non-positive at index {index}")
            }
            Self::ZeroVariance { context } => {
                write!(f, "zero variance in {context}")
            }
            Self::ZeroDenominator { context } => {
                write!(f, "zero denominator in {context}")
            }
            Self::SingularMatrix => write!(f, "singular or collinear design matrix"),
            Self::InvalidParameter { name, reason } => {
                write!(f, "invalid parameter `{name}`: {reason}")
            }
        }
    }
}

impl std::error::Error for StatsError {}
