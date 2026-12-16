//! Fixed-income bond pricing, yield-to-maturity, accrued interest, duration, convexity, DV01,
//! spread and day-count calendar math.
//!
//! Pure computation with no NSH or external crate dependency, `wasm32-unknown-unknown` compatible.
//! All bond prices, accrued interest, and DV01 are quoted per 100 par; coupons and yields are
//! expressed in percentage points (e.g. `5.25` for `5.25%`).
//!
//! Pricing follows standard street convention with discrete periodic coupon discounting under
//! [`BondTerms::compounding`]: for `n = years_to_maturity * m` periods (`m = periods_per_year`),
//! remaining cash flows occur at `(w + k) / m` years (`k = 0..K`, `w ∈ (0, 1]`), accrued interest
//! is `coupon * accrual_years`, and `clean_price = dirty_price - accrued_interest`.
//! [`BondTerms::from_dates`] takes `K` and `w` from the calendar coupon dates rather than from a
//! day-count year fraction, so a settlement on a coupon date always has zero accrued interest. Both
//! [`price_from_yield`] and [`yield_from_price`] honor `terms.compounding` identically, so they
//! are exact forward/inverse counterparts.

use std::fmt;

/// Par value used for price, accrued interest, and DV01 quoting.
const PAR: f64 = 100.0;

/// Relative tolerance for snapping `years_to_maturity * periods_per_year` to an exact integer
/// coupon boundary so 1-ULP arithmetic noise does not trigger a spurious accrued-interest jump.
const BOUNDARY_SNAP_TOL: f64 = 1e-12;

/// Period count threshold above which cash-flow sums switch from direct iteration to O(1) closed
/// form so very long maturities stay fast and cannot overflow `usize`.
const DIRECT_SUM_MAX_PERIODS: f64 = 4000.0;

/// Day-count convention used to convert calendar dates into year fractions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DayCount {
    /// Actual calendar days divided by `360`.
    Act360,
    /// Actual calendar days divided by `365` (Actual/365 Fixed).
    Act365,
    /// ISDA Actual/Actual: splits intervals at calendar year boundaries, dividing days in leap
    /// years by `366` and days in non-leap years by `365`.
    ActAct,
    /// 30/360 Bond Basis (ISDA 2006 §4.16(f)): clamps `d1 = min(d1, 30)`, and if `d2 == 31`
    /// while `d1 == 30` sets `d2 = 30`.
    Thirty360,
}

/// Coupon and yield compounding frequency per year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Compounding {
    /// Once per year (`1.0`).
    Annual,
    /// Twice per year (`2.0`).
    SemiAnnual,
    /// Four times per year (`4.0`).
    Quarterly,
}

impl Compounding {
    /// Number of compounding and coupon periods per year (`1.0`, `2.0`, or `4.0`).
    #[must_use]
    pub const fn periods_per_year(self) -> f64 {
        match self {
            Self::Annual => 1.0,
            Self::SemiAnnual => 2.0,
            Self::Quarterly => 4.0,
        }
    }

    const fn months_per_period(self) -> i64 {
        match self {
            Self::Annual => 12,
            Self::SemiAnnual => 6,
            Self::Quarterly => 3,
        }
    }
}

/// Proleptic Gregorian calendar date (`year`, `month`, `day`) for fixed-income settlement and
/// maturity calculations.
///
/// Field ordering matches chronological order so derived `Ord` sorts ascending.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BondDate {
    /// Calendar year (e.g. `2026`).
    pub year: i32,
    /// Calendar month in `1..=12`.
    pub month: u8,
    /// Day of month in `1..=31`.
    pub day: u8,
}

impl BondDate {
    /// Constructs a validated Gregorian calendar date, returning `None` for out-of-range months
    /// or days (including Feb 29 in non-leap years).
    #[must_use]
    pub const fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if month < 1 || month > 12 {
            return None;
        }
        let max_day = Self::days_in_month(year, month);
        if day == 0 || day > max_day {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Returns `true` when `(year, month, day)` is a valid Gregorian calendar date.
    #[must_use]
    pub const fn is_valid(self) -> bool {
        Self::new(self.year, self.month, self.day).is_some()
    }

    /// Returns `true` if `year` is a leap year in the proleptic Gregorian calendar.
    #[must_use]
    pub const fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
    }

    /// Returns the number of calendar days in `(year, month)`, or `0` when `month` is not in
    /// `1..=12`.
    #[must_use]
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

    /// Parses an ISO-8601 extended date string (`YYYY-MM-DD`), trimming surrounding whitespace.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        let trimmed = s.trim();
        let bytes = trimmed.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return None;
        }
        if !bytes[0..4].iter().all(u8::is_ascii_digit)
            || !bytes[5..7].iter().all(u8::is_ascii_digit)
            || !bytes[8..10].iter().all(u8::is_ascii_digit)
        {
            return None;
        }
        let year: i32 = trimmed[0..4].parse().ok()?;
        let month: u8 = trimmed[5..7].parse().ok()?;
        let day: u8 = trimmed[8..10].parse().ok()?;
        Self::new(year, month, day)
    }

    /// Formats this date as `YYYY-MM-DD`.
    #[must_use]
    pub fn format(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Signed count of calendar days since the Unix epoch (`1970-01-01`), using Howard Hinnant's
    /// `days_from_civil` algorithm.
    #[must_use]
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

    /// Inverse of [`Self::days_since_epoch`] using Howard Hinnant's `civil_from_days` algorithm.
    #[must_use]
    pub const fn from_days_since_epoch(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = y + if m <= 2 { 1 } else { 0 };
        Self {
            year: year as i32,
            month: m as u8,
            day: d as u8,
        }
    }

    /// Returns the date shifted by `days` calendar days (positive or negative).
    #[must_use]
    pub const fn add_days(self, days: i32) -> Self {
        Self::from_days_since_epoch(self.days_since_epoch() + days as i64)
    }

    /// Signed calendar days from `start` to `end` (`end - start`).
    #[must_use]
    pub const fn days_between(start: Self, end: Self) -> i64 {
        end.days_since_epoch() - start.days_since_epoch()
    }

    /// Standard T+2 calendar-day settlement date (`trade_date + 2 days`).
    #[must_use]
    pub const fn default_settlement_date(trade_date: Self) -> Self {
        trade_date.add_days(2)
    }

    /// Year fraction between `start` and `end` under `day_count`.
    ///
    /// Returns `0.0` when `start == end`, and a negative fraction (`-year_fraction(end, start)`)
    /// when `start > end`.
    #[must_use]
    pub fn year_fraction(start: Self, end: Self, day_count: DayCount) -> f64 {
        if start == end {
            return 0.0;
        }
        if start > end {
            return -Self::year_fraction(end, start, day_count);
        }
        match day_count {
            DayCount::Act360 => Self::days_between(start, end) as f64 / 360.0,
            DayCount::Act365 => Self::days_between(start, end) as f64 / 365.0,
            DayCount::ActAct => act_act_year_fraction(start, end),
            DayCount::Thirty360 => thirty_360_year_fraction(start, end),
        }
    }
}

impl fmt::Display for BondDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Signed calendar days from `start` to `end` (`end - start`).
#[must_use]
pub const fn days_between(start: BondDate, end: BondDate) -> i64 {
    BondDate::days_between(start, end)
}

/// Standard T+2 calendar-day settlement date (`trade_date + 2 days`).
#[must_use]
pub const fn default_settlement_date(trade_date: BondDate) -> BondDate {
    BondDate::default_settlement_date(trade_date)
}

/// Year fraction between `start` and `end` under `day_count`.
#[must_use]
pub fn year_fraction(start: BondDate, end: BondDate, day_count: DayCount) -> f64 {
    BondDate::year_fraction(start, end, day_count)
}

/// Coupon date `months_back` months before `maturity`, on the month's last day when
/// `end_of_month` is set. Computed from `maturity` directly, not by chaining, so a day clamped in
/// a short month (Aug 31 -> Feb 28) does not carry into later dates.
fn coupon_date(maturity: BondDate, months_back: i64, end_of_month: bool) -> BondDate {
    let month_index = i64::from(maturity.year) * 12 + i64::from(maturity.month) - 1 - months_back;
    let year = month_index.div_euclid(12) as i32;
    let month = (month_index.rem_euclid(12) + 1) as u8;
    let month_len = BondDate::days_in_month(year, month);
    let day = if end_of_month {
        month_len
    } else {
        maturity.day.min(month_len)
    };
    BondDate { year, month, day }
}

fn year_basis(year: i32) -> f64 {
    if BondDate::is_leap_year(year) {
        366.0
    } else {
        365.0
    }
}

fn act_act_year_fraction(start: BondDate, end: BondDate) -> f64 {
    if start.year == end.year {
        return BondDate::days_between(start, end) as f64 / year_basis(start.year);
    }
    let next_jan1 = BondDate {
        year: start.year + 1,
        month: 1,
        day: 1,
    };
    let end_jan1 = BondDate {
        year: end.year,
        month: 1,
        day: 1,
    };
    let start_part = BondDate::days_between(start, next_jan1) as f64 / year_basis(start.year);
    let full_years = (i64::from(end.year) - i64::from(start.year) - 1) as f64;
    let end_part = BondDate::days_between(end_jan1, end) as f64 / year_basis(end.year);
    start_part + full_years + end_part
}

fn thirty_360_year_fraction(start: BondDate, end: BondDate) -> f64 {
    let d1 = i64::from(start.day.min(30));
    let d2 = if end.day == 31 && d1 == 30 {
        30
    } else {
        i64::from(end.day)
    };
    let years = i64::from(end.year) - i64::from(start.year);
    let months = i64::from(end.month) - i64::from(start.month);
    let days = years * 360 + months * 30 + (d2 - d1);
    days as f64 / 360.0
}

/// Failure modes for fixed-income pricing, yield solving, and risk metrics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BondError {
    /// Contractual terms are invalid (non-positive face value, negative coupon, invalid date, or
    /// non-finite term values).
    InvalidTerms,
    /// Time to maturity is zero or negative.
    NonPositiveTime,
    /// Clean price is non-positive or non-finite.
    InvalidPrice,
    /// Yield to maturity is non-finite, outside the periodic discounting domain
    /// (`ytm_percent <= -100 * periods_per_year`), or overflows price evaluation.
    InvalidYield,
    /// Root solver failed to bracket or converge to a yield for the requested clean price.
    ConvergenceFailed,
}

impl fmt::Display for BondError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTerms => f.write_str("invalid bond terms"),
            Self::NonPositiveTime => f.write_str("time to maturity must be strictly positive"),
            Self::InvalidPrice => f.write_str("bond clean price must be finite and positive"),
            Self::InvalidYield => f.write_str("yield to maturity is outside valid domain"),
            Self::ConvergenceFailed => f.write_str("yield solver failed to converge"),
        }
    }
}

impl std::error::Error for BondError {}

/// Contractual parameters of a fixed-rate bullet bond.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BondTerms {
    /// Notional face value (par amount held), used for [`estimated_principal`].
    pub face_value: f64,
    /// Annual coupon rate in percent (e.g. `5.25` for `5.25%`; `0.0` for a zero-coupon bond).
    pub coupon_rate_percent: f64,
    /// Remaining time to maturity in coupon periods divided by periods per year (`> 0.0`): the
    /// whole part counts coupons after the next one and the fraction is the share of the current
    /// period still to run. [`BondTerms::from_dates`] derives it from calendar coupon dates, so
    /// it can differ from the day-count year fraction between settlement and maturity.
    pub years_to_maturity: f64,
    /// Year fraction of coupon accrued at settlement (`>= 0.0`); accrued interest per 100 par is
    /// `coupon_rate_percent * accrual_years`. Under the period-fraction rule it is
    /// `(1 - w) / periods_per_year`; Act/360 and Act/365 dates count actual days over 360 or 365.
    pub accrual_years: f64,
    /// Coupon and yield compounding frequency.
    pub compounding: Compounding,
    /// Day-count convention associated with the bond.
    pub day_count: DayCount,
}

impl BondTerms {
    /// Builds [`BondTerms`] from a remaining time in years, accruing the elapsed share of the
    /// current coupon period (the period-fraction rule). Invalid values are reported when the
    /// terms are priced.
    #[must_use]
    pub fn from_years(
        face_value: f64,
        coupon_rate_percent: f64,
        years_to_maturity: f64,
        compounding: Compounding,
        day_count: DayCount,
    ) -> Self {
        let (_, remaining_share) = coupon_schedule(years_to_maturity, compounding);
        Self {
            face_value,
            coupon_rate_percent,
            years_to_maturity,
            accrual_years: (1.0 - remaining_share) / compounding.periods_per_year(),
            compounding,
            day_count,
        }
    }

    /// Builds [`BondTerms`] for a regular bond whose coupons fall every `12 / m` months back from
    /// `maturity`.
    ///
    /// Each coupon date keeps the maturity's day of month, clamped to shorter months, or falls on
    /// the last day of its month when `end_of_month` is set. `K` counts the coupon dates after
    /// `settlement`; `1 - w` is the share `year_fraction(previous, settlement)` over
    /// `year_fraction(previous, next)` under `day_count`, with `previous <= settlement < next`.
    /// Accrual counts from `previous` because 30/360 does not add up across `settlement` when
    /// `next` falls on the 31st. Act/360 and Act/365 accrue `year_fraction(previous, settlement)`
    /// directly, so their 360 or 365 basis reaches accrued interest; Act/Act and 30/360 accrue
    /// that share of the period's coupon.
    ///
    /// # Errors
    ///
    /// - [`BondError::InvalidTerms`] when `face_value <= 0`, `coupon_rate_percent < 0`, inputs are
    ///   non-finite, either date is not a valid calendar date, or `end_of_month` is set while
    ///   `maturity` is not the last day of its month.
    /// - [`BondError::NonPositiveTime`] when `settlement` is not before `maturity`, or when 30/360
    ///   counts no time left (settlement on the 30th for a coupon on the 31st of the last period).
    pub fn from_dates(
        face_value: f64,
        coupon_rate_percent: f64,
        settlement: BondDate,
        maturity: BondDate,
        compounding: Compounding,
        day_count: DayCount,
        end_of_month: bool,
    ) -> Result<Self, BondError> {
        if !face_value.is_finite()
            || face_value <= 0.0
            || !coupon_rate_percent.is_finite()
            || coupon_rate_percent < 0.0
            || !settlement.is_valid()
            || !maturity.is_valid()
            || (end_of_month
                && maturity.day != BondDate::days_in_month(maturity.year, maturity.month))
        {
            return Err(BondError::InvalidTerms);
        }
        if settlement >= maturity {
            return Err(BondError::NonPositiveTime);
        }
        let months = compounding.months_per_period();
        let elapsed_months = (i64::from(maturity.year) - i64::from(settlement.year)) * 12
            + i64::from(maturity.month)
            - i64::from(settlement.month);
        let mut coupons_after = (elapsed_months / months).max(0);
        let coupon_on =
            |periods_back: i64| coupon_date(maturity, periods_back * months, end_of_month);
        while coupon_on(coupons_after) > settlement {
            coupons_after += 1;
        }
        while coupons_after > 0 && coupon_on(coupons_after - 1) <= settlement {
            coupons_after -= 1;
        }
        let previous = coupon_on(coupons_after);
        let next = coupon_on(coupons_after - 1);
        let elapsed_years = BondDate::year_fraction(previous, settlement, day_count);
        let accrued_share = elapsed_years / BondDate::year_fraction(previous, next, day_count);
        let remaining_share = 1.0 - accrued_share;
        let m = compounding.periods_per_year();
        let years_to_maturity = ((coupons_after - 1) as f64 + remaining_share) / m;
        let accrual_years = match day_count {
            DayCount::Act360 | DayCount::Act365 => elapsed_years,
            DayCount::ActAct | DayCount::Thirty360 => accrued_share / m,
        };
        if !years_to_maturity.is_finite() {
            return Err(BondError::InvalidTerms);
        }
        if years_to_maturity <= 0.0 {
            return Err(BondError::NonPositiveTime);
        }
        Ok(Self {
            face_value,
            coupon_rate_percent,
            years_to_maturity,
            accrual_years,
            compounding,
            day_count,
        })
    }
}

/// Complete fixed-income valuation and interest-rate risk summary for a bond.
///
/// Prices, accrued interest, and DV01 are quoted per 100 par; yields are in percent; durations
/// are in years; convexity is in years²; `estimated_principal` scales `clean_price` by
/// `terms.face_value / 100.0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BondValuation {
    /// Clean (flat) price per 100 par (`dirty_price - accrued_interest`).
    pub clean_price: f64,
    /// Dirty (full) price per 100 par (present value of all remaining cash flows).
    pub dirty_price: f64,
    /// Accrued interest per 100 par for the elapsed fraction of the current coupon period.
    pub accrued_interest: f64,
    /// Yield to maturity in percent, compounded at [`BondTerms::compounding`].
    pub ytm_percent: f64,
    /// Annual coupon divided by clean price in percent (`(coupon_rate_percent / clean_price) * 100`),
    /// or `None` when `clean_price <= 0`.
    pub current_yield_percent: Option<f64>,
    /// Macaulay duration in years (present-value-weighted average time to cash flows).
    pub macaulay_duration: f64,
    /// Modified duration in years (`macaulay_duration / (1 + ytm / (100 * m))`).
    pub modified_duration: f64,
    /// Analytical convexity in years² (`(1 / dirty_price) * d²P/dy²`).
    pub convexity: f64,
    /// Price value of one basis point per 100 par (`modified_duration * dirty_price / 10_000`).
    pub dv01: f64,
    /// Estimated clean principal for `terms.face_value` (`face_value * clean_price / 100`).
    pub estimated_principal: f64,
}

struct CashflowMetrics {
    dirty_price: f64,
    accrued_interest: f64,
    clean_price: f64,
    macaulay_duration: f64,
    modified_duration: f64,
    convexity: f64,
    dv01: f64,
}

fn normalize_zero(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

fn validate_terms(terms: &BondTerms) -> Result<(), BondError> {
    if !terms.face_value.is_finite()
        || terms.face_value <= 0.0
        || !terms.coupon_rate_percent.is_finite()
        || terms.coupon_rate_percent < 0.0
        || !terms.years_to_maturity.is_finite()
        || !terms.accrual_years.is_finite()
        || terms.accrual_years < 0.0
    {
        return Err(BondError::InvalidTerms);
    }
    if terms.years_to_maturity <= 0.0 {
        return Err(BondError::NonPositiveTime);
    }
    let n_periods = terms.years_to_maturity * terms.compounding.periods_per_year();
    if !n_periods.is_finite() {
        return Err(BondError::InvalidTerms);
    }
    Ok(())
}

/// Decomposes `years_to_maturity * periods_per_year` into `(coupon_count, first_period_fraction)`
/// with `coupon_count >= 1.0` (exact integer in `f64`) and `first_period_fraction ∈ (0.0, 1.0]`.
fn coupon_schedule(years_to_maturity: f64, compounding: Compounding) -> (f64, f64) {
    let n_periods = years_to_maturity * compounding.periods_per_year();
    let nearest = n_periods.round();
    if nearest >= 1.0 && (n_periods - nearest).abs() <= BOUNDARY_SNAP_TOL * nearest {
        return (nearest, 1.0);
    }
    let whole = n_periods.floor();
    let frac = n_periods - whole;
    if frac <= 0.0 {
        (whole.max(1.0), 1.0)
    } else {
        (whole + 1.0, frac)
    }
}

fn evaluate_cashflows(terms: &BondTerms, ytm_percent: f64) -> Result<CashflowMetrics, BondError> {
    validate_terms(terms)?;
    if !ytm_percent.is_finite() {
        return Err(BondError::InvalidYield);
    }
    let m = terms.compounding.periods_per_year();
    let r = (ytm_percent / 100.0) / m;
    let q = 1.0 + r;
    if !q.is_finite() || q <= 0.0 {
        return Err(BondError::InvalidYield);
    }

    let (dirty_price, accrued, weighted_u, weighted_u2) = if terms.coupon_rate_percent == 0.0 {
        let u = terms.years_to_maturity * m;
        let df = q.powf(-u);
        let pv = PAR * df;
        (pv, 0.0, u * pv, u * (u + 1.0) * pv)
    } else {
        let (k_f, w) = coupon_schedule(terms.years_to_maturity, terms.compounding);
        let c = terms.coupon_rate_percent / m;
        let ai = normalize_zero(terms.coupon_rate_percent * terms.accrual_years);
        if k_f <= DIRECT_SUM_MAX_PERIODS {
            let k_count = k_f as usize;
            let inv_q = 1.0 / q;
            let mut df = q.powf(-w);
            let mut dirty = 0.0;
            let mut wu = 0.0;
            let mut wu2 = 0.0;
            for idx in 0..k_count {
                let u = w + idx as f64;
                let cf = if idx + 1 == k_count { c + PAR } else { c };
                let pv = cf * df;
                dirty += pv;
                wu += u * pv;
                wu2 += u * (u + 1.0) * pv;
                df *= inv_q;
            }
            (dirty, ai, wu, wu2)
        } else {
            let u_last = w + (k_f - 1.0);
            let (sum_0, sum_u, sum_u2) = if k_f * r.abs() < 1e-12 {
                let s0 = k_f;
                let sum_k = 0.5 * k_f * (k_f - 1.0);
                let sum_k2 = ((k_f - 1.0) * k_f * (2.0 * k_f - 1.0)) / 6.0;
                let su = k_f * w + sum_k;
                let su2 = k_f * w * (w + 1.0) + (2.0 * w + 1.0) * sum_k + sum_k2;
                (s0, su, su2)
            } else {
                let x = 1.0 / q;
                let one_minus_x = 1.0 - x;
                let x_k = q.powf(-k_f);
                let x_w = q.powf(-w);
                let one_minus_xk = 1.0 - x_k;
                let a0 = one_minus_xk / one_minus_x;
                let a1 = (x * one_minus_xk - k_f * x_k * one_minus_x) / (one_minus_x * one_minus_x);
                let a2 = (x * (1.0 + x) * one_minus_xk
                    - k_f * x_k * one_minus_x * (k_f * one_minus_x + 2.0 * x))
                    / (one_minus_x * one_minus_x * one_minus_x);
                let s0 = x_w * a0;
                let su = x_w * (w * a0 + a1);
                let su2 = x_w * (w * (w + 1.0) * a0 + (2.0 * w + 1.0) * a1 + a2);
                (s0, su, su2)
            };
            let df_last = q.powf(-u_last);
            let dirty = c * sum_0 + PAR * df_last;
            let wu = c * sum_u + PAR * u_last * df_last;
            let wu2 = c * sum_u2 + PAR * u_last * (u_last + 1.0) * df_last;
            (dirty, ai, wu, wu2)
        }
    };

    if !dirty_price.is_finite()
        || dirty_price <= 0.0
        || !weighted_u.is_finite()
        || !weighted_u2.is_finite()
    {
        return Err(BondError::InvalidYield);
    }

    let clean_price = dirty_price - accrued;
    let macaulay_duration = (weighted_u / dirty_price) / m;
    let modified_duration = macaulay_duration / q;
    let convexity = (weighted_u2 / dirty_price) / (m * m * q * q);
    let dv01 = modified_duration * dirty_price * 1e-4;

    if ![
        clean_price,
        macaulay_duration,
        modified_duration,
        convexity,
        dv01,
    ]
    .iter()
    .all(|v| v.is_finite())
    {
        return Err(BondError::InvalidYield);
    }

    Ok(CashflowMetrics {
        dirty_price,
        accrued_interest: accrued,
        clean_price,
        macaulay_duration,
        modified_duration,
        convexity,
        dv01,
    })
}

/// Accrued interest per 100 par for the elapsed fraction of the current coupon period.
///
/// Returns `0.0` on exact coupon boundaries, for zero-coupon bonds, or when `coupon_rate_percent`
/// or `years_to_maturity` is non-positive or non-finite.
#[must_use]
pub fn accrued_interest(
    coupon_rate_percent: f64,
    years_to_maturity: f64,
    compounding: Compounding,
) -> f64 {
    if !coupon_rate_percent.is_finite()
        || coupon_rate_percent <= 0.0
        || !years_to_maturity.is_finite()
        || years_to_maturity <= 0.0
    {
        return 0.0;
    }
    let (_, first_fraction) = coupon_schedule(years_to_maturity, compounding);
    let elapsed_fraction = 1.0 - first_fraction;
    let period_coupon = coupon_rate_percent / compounding.periods_per_year();
    normalize_zero(period_coupon * elapsed_fraction)
}

/// Clean (flat) price per 100 par for a bond given `ytm_percent`, compounded at
/// [`BondTerms::compounding`].
///
/// # Errors
///
/// Returns [`BondError::InvalidTerms`], [`BondError::NonPositiveTime`], or
/// [`BondError::InvalidYield`] when inputs are invalid or overflow discounting.
pub fn price_from_yield(terms: &BondTerms, ytm_percent: f64) -> Result<f64, BondError> {
    Ok(evaluate_cashflows(terms, ytm_percent)?.clean_price)
}

fn brent_solve(
    mut a: f64,
    mut fa: f64,
    mut b: f64,
    mut fb: f64,
    tol: f64,
    max_iter: usize,
    f: impl Fn(f64) -> Option<f64>,
) -> Result<f64, BondError> {
    if fa == 0.0 {
        return Ok(a);
    }
    if fb == 0.0 {
        return Ok(b);
    }
    if (fa > 0.0 && fb > 0.0) || (fa < 0.0 && fb < 0.0) {
        return Err(BondError::ConvergenceFailed);
    }

    let mut c = a;
    let mut fc = fa;
    let mut d = b - a;
    let mut e = d;

    for _ in 0..max_iter {
        if (fb > 0.0 && fc > 0.0) || (fb < 0.0 && fc < 0.0) {
            c = a;
            fc = fa;
            d = b - a;
            e = d;
        }
        if fc.abs() < fb.abs() {
            a = b;
            b = c;
            c = a;
            fa = fb;
            fb = fc;
            fc = fa;
        }

        let tol1 = 2.0 * f64::EPSILON * b.abs() + 0.5 * tol;
        let xm = 0.5 * (c - b);
        if xm.abs() <= tol1 || fb == 0.0 {
            return Ok(b);
        }

        if e.abs() >= tol1 && fa.abs() > fb.abs() {
            let s = fb / fa;
            let (mut p, mut q) = if a == c {
                (2.0 * xm * s, 1.0 - s)
            } else {
                let q1 = fa / fc;
                let r = fb / fc;
                (
                    s * (2.0 * xm * q1 * (q1 - r) - (b - a) * (r - 1.0)),
                    (q1 - 1.0) * (r - 1.0) * (s - 1.0),
                )
            };
            if p > 0.0 {
                q = -q;
            }
            p = p.abs();
            let min1 = 3.0 * xm * q - (tol1 * q).abs();
            let min2 = (e * q).abs();
            if 2.0 * p < min1.min(min2) {
                e = d;
                d = p / q;
            } else {
                d = xm;
                e = d;
            }
        } else {
            d = xm;
            e = d;
        }

        a = b;
        fa = fb;
        if d.abs() > tol1 {
            b += d;
        } else {
            b += tol1.copysign(xm);
        }
        fb = f(b).ok_or(BondError::ConvergenceFailed)?;
    }

    Err(BondError::ConvergenceFailed)
}

/// Yield to maturity in percent solving `price_from_yield(terms, ytm) == clean_price` via Brent's
/// root-finding method, honoring [`BondTerms::compounding`].
///
/// # Errors
///
/// Returns [`BondError::InvalidTerms`], [`BondError::NonPositiveTime`],
/// [`BondError::InvalidPrice`], or [`BondError::ConvergenceFailed`].
pub fn yield_from_price(terms: &BondTerms, clean_price: f64) -> Result<f64, BondError> {
    validate_terms(terms)?;
    if !clean_price.is_finite() || clean_price <= 0.0 {
        return Err(BondError::InvalidPrice);
    }

    let m = terms.compounding.periods_per_year();
    let min_yield = -100.0 * m;
    let residual = |y_pct: f64| -> Option<f64> {
        price_from_yield(terms, y_pct)
            .ok()
            .map(|p| p - clean_price)
            .filter(|v| v.is_finite())
    };

    let f0 = residual(0.0).ok_or(BondError::ConvergenceFailed)?;
    if f0 == 0.0 {
        return Ok(0.0);
    }

    let (lo, f_lo, hi, f_hi) = if f0 > 0.0 {
        // Strictly decreasing price implies root > 0.
        let mut lo = 0.0;
        let mut f_lo = f0;
        let mut hi = terms.coupon_rate_percent.max(10.0);
        let mut bracket = None;
        for _ in 0..120 {
            let Some(f_hi) = residual(hi) else {
                break;
            };
            if f_hi <= 0.0 {
                bracket = Some((lo, f_lo, hi, f_hi));
                break;
            }
            lo = hi;
            f_lo = f_hi;
            hi *= 2.0;
            if !hi.is_finite() {
                break;
            }
        }
        bracket.ok_or(BondError::ConvergenceFailed)?
    } else {
        // Root lies in (min_yield, 0.0).
        let mut hi = 0.0;
        let mut f_hi = f0;
        let mut step = 1.0_f64;
        let mut bracket = None;
        for _ in 0..160 {
            let cand = if hi - step > min_yield {
                hi - step
            } else {
                0.5 * (hi + min_yield)
            };
            if cand <= min_yield || cand >= hi {
                break;
            }
            match residual(cand) {
                Some(f_cand) if f_cand >= 0.0 => {
                    bracket = Some((cand, f_cand, hi, f_hi));
                    break;
                }
                Some(f_cand) => {
                    hi = cand;
                    f_hi = f_cand;
                    step *= 2.0;
                }
                None => {
                    // Discount factor overflowed at `cand`; the finite root lies strictly in (cand, hi).
                    step = 0.5 * (hi - cand);
                }
            }
        }
        bracket.ok_or(BondError::ConvergenceFailed)?
    };

    let root = brent_solve(lo, f_lo, hi, f_hi, 1e-12, 200, residual)?;
    if !root.is_finite() || 1.0 + (root / 100.0) / m <= 0.0 {
        return Err(BondError::ConvergenceFailed);
    }
    Ok(normalize_zero(root))
}

/// Macaulay duration in years (present-value-weighted average time to cash flows).
///
/// # Errors
///
/// Returns [`BondError::InvalidTerms`], [`BondError::NonPositiveTime`], or
/// [`BondError::InvalidYield`].
pub fn macaulay_duration(terms: &BondTerms, ytm_percent: f64) -> Result<f64, BondError> {
    Ok(evaluate_cashflows(terms, ytm_percent)?.macaulay_duration)
}

/// Modified duration in years (`macaulay_duration / (1 + ytm / (100 * periods_per_year))`),
/// equal to `-(1 / dirty_price) * dP/dy`.
///
/// # Errors
///
/// Returns [`BondError::InvalidTerms`], [`BondError::NonPositiveTime`], or
/// [`BondError::InvalidYield`].
pub fn modified_duration(terms: &BondTerms, ytm_percent: f64) -> Result<f64, BondError> {
    Ok(evaluate_cashflows(terms, ytm_percent)?.modified_duration)
}

/// Analytical convexity in years², equal to `(1 / dirty_price) * d²P/dy²`.
///
/// # Errors
///
/// Returns [`BondError::InvalidTerms`], [`BondError::NonPositiveTime`], or
/// [`BondError::InvalidYield`].
pub fn convexity(terms: &BondTerms, ytm_percent: f64) -> Result<f64, BondError> {
    Ok(evaluate_cashflows(terms, ytm_percent)?.convexity)
}

/// Dollar/price value of 1 basis point (DV01) per 100 par:
/// `modified_duration * dirty_price / 10_000`.
///
/// # Errors
///
/// Returns [`BondError::InvalidTerms`], [`BondError::NonPositiveTime`], or
/// [`BondError::InvalidYield`].
pub fn dv01(terms: &BondTerms, ytm_percent: f64) -> Result<f64, BondError> {
    Ok(evaluate_cashflows(terms, ytm_percent)?.dv01)
}

/// Government-bond spread (G-spread) in basis points: `(bond_ytm_percent - benchmark_ytm_percent) * 100`.
#[must_use]
pub fn g_spread_bps(bond_ytm_percent: f64, benchmark_ytm_percent: f64) -> f64 {
    normalize_zero((bond_ytm_percent - benchmark_ytm_percent) * 100.0)
}

/// Estimated clean principal for a holding of `face_value` at `clean_price` per 100 par:
/// `face_value * clean_price / 100`.
#[must_use]
pub fn estimated_principal(face_value: f64, clean_price: f64) -> f64 {
    face_value * clean_price / PAR
}

/// Computes the full [`BondValuation`] from `ytm_percent`.
///
/// # Errors
///
/// Returns [`BondError::InvalidTerms`], [`BondError::NonPositiveTime`], or
/// [`BondError::InvalidYield`].
pub fn valuate_from_yield(terms: &BondTerms, ytm_percent: f64) -> Result<BondValuation, BondError> {
    let metrics = evaluate_cashflows(terms, ytm_percent)?;
    let current_yield_percent = if metrics.clean_price > 0.0 {
        Some(normalize_zero(
            (terms.coupon_rate_percent / metrics.clean_price) * PAR,
        ))
    } else {
        None
    };
    Ok(BondValuation {
        clean_price: metrics.clean_price,
        dirty_price: metrics.dirty_price,
        accrued_interest: metrics.accrued_interest,
        ytm_percent: normalize_zero(ytm_percent),
        current_yield_percent,
        macaulay_duration: metrics.macaulay_duration,
        modified_duration: metrics.modified_duration,
        convexity: metrics.convexity,
        dv01: metrics.dv01,
        estimated_principal: estimated_principal(terms.face_value, metrics.clean_price),
    })
}

/// Solves YTM from `clean_price` via [`yield_from_price`] and returns the complete
/// [`BondValuation`].
///
/// # Errors
///
/// Returns [`BondError::InvalidTerms`], [`BondError::NonPositiveTime`],
/// [`BondError::InvalidPrice`], [`BondError::InvalidYield`], or [`BondError::ConvergenceFailed`].
pub fn valuate_from_price(terms: &BondTerms, clean_price: f64) -> Result<BondValuation, BondError> {
    let ytm_percent = yield_from_price(terms, clean_price)?;
    valuate_from_yield(terms, ytm_percent)
}
