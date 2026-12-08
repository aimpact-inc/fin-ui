use super::{ReturnSeries, StatsError};

/// One calendar year's monthly and full-year compounded returns.
#[derive(Debug, Clone, PartialEq)]
pub struct YearlyReturnRow {
    /// Calendar year.
    pub year: i32,
    /// Compounded returns for January (`0`) through December (`11`).
    /// `None` indicates no observations fell in that month.
    pub months: [Option<f64>; 12],
    /// Compounded return across all observations in `year`.
    pub year_return: f64,
}

/// Calendar table of monthly and yearly compounded returns, sorted ascending by year.
#[derive(Debug, Clone, PartialEq)]
pub struct ReturnTable {
    rows: Vec<YearlyReturnRow>,
}

impl ReturnTable {
    /// Returns the rows sorted ascending by calendar year.
    pub fn rows(&self) -> &[YearlyReturnRow] {
        &self.rows
    }

    /// Looks up the compounded return for `year`, if present.
    pub fn year_return(&self, year: i32) -> Option<f64> {
        self.rows
            .iter()
            .find(|r| r.year == year)
            .map(|r| r.year_return)
    }

    /// Looks up the compounded return for `(year, month)` where `month` is `1..=12`.
    pub fn month_return(&self, year: i32, month: u8) -> Option<f64> {
        if !(1..=12).contains(&month) {
            return None;
        }
        self.rows
            .iter()
            .find(|r| r.year == year)
            .and_then(|r| r.months[(month - 1) as usize])
    }
}

/// Computes the calendar monthly and yearly compounded return table.
///
/// # Definition
/// Each subperiod return compounds the daily returns falling in that calendar
/// month or calendar year:
/// `R_period = prod_{t in period} (1 + r_t) - 1`.
///
/// Citation: Bacon, C. R. (2008), *Practical Portfolio Performance Measurement
/// and Attribution* (2nd ed.), Ch. 2 (Time-Weighted Rate of Return / geometric linking).
pub fn monthly_yearly_returns(series: &ReturnSeries) -> Result<ReturnTable, StatsError> {
    let dates = series.dates();
    let returns = series.returns();

    let mut rows: Vec<YearlyReturnRow> = Vec::new();
    let mut cur_year = dates[0].year();
    let mut cur_month = dates[0].month();
    let mut month_growth = 1.0_f64;
    let mut year_growth = 1.0_f64;
    let mut months: [Option<f64>; 12] = [None; 12];

    for (idx, (&date, &ret)) in dates.iter().zip(returns.iter()).enumerate() {
        let factor = 1.0 + ret;
        if date.year() != cur_year {
            let month_ret = month_growth - 1.0;
            let year_ret = year_growth - 1.0;
            if !month_ret.is_finite() || !year_ret.is_finite() {
                return Err(StatsError::NonFiniteValue { index: idx });
            }
            months[(cur_month - 1) as usize] = Some(month_ret);
            rows.push(YearlyReturnRow {
                year: cur_year,
                months,
                year_return: year_ret,
            });
            cur_year = date.year();
            cur_month = date.month();
            month_growth = factor;
            year_growth = factor;
            months = [None; 12];
        } else if date.month() != cur_month {
            let month_ret = month_growth - 1.0;
            if !month_ret.is_finite() {
                return Err(StatsError::NonFiniteValue { index: idx });
            }
            months[(cur_month - 1) as usize] = Some(month_ret);
            cur_month = date.month();
            month_growth = factor;
            year_growth *= factor;
        } else {
            month_growth *= factor;
            year_growth *= factor;
        }
    }

    let last_idx = returns.len() - 1;
    let month_ret = month_growth - 1.0;
    let year_ret = year_growth - 1.0;
    if !month_ret.is_finite() || !year_ret.is_finite() {
        return Err(StatsError::NonFiniteValue { index: last_idx });
    }
    months[(cur_month - 1) as usize] = Some(month_ret);
    rows.push(YearlyReturnRow {
        year: cur_year,
        months,
        year_return: year_ret,
    });

    Ok(ReturnTable { rows })
}
