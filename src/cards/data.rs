//! Finance figures, changes and Data tables built from Host-validated snapshots.

mod book;
mod chips;
mod derivatives;
mod figure;
mod funding;
mod quote;
mod sectors;
mod security;
mod signals;
mod supply;
mod tables;
mod web;

pub use book::{
    BookRowText, book_depth, book_row_text, distance_text, liquidation_bands, liquidation_size_text,
};
pub use chips::{ChipModel, chip_model};
pub use derivatives::{
    MarginSummaryModel, PerformanceModel, PositionRow, amount_text, crypto_price_text,
    drawdown_text, margin_summary_model, performance_model, position_row, side_direction,
    signed_amount,
};
pub use figure::{FigureText, figure_currency, figure_measure, figure_text};
pub use funding::{
    FundingBasis, FundingClock, FundingDistributionModel, FundingRateModel, basis_text,
    funding_clock_model, funding_distribution_model, funding_matrix_grid, funding_rate_model,
    funding_rate_text, rate_in,
};
pub use quote::{QuoteModel, countdown, pair_text, quote_model};
pub use sectors::{sector_label, sector_reasons};
pub use security::{security_fields, security_name};
pub use tables::{
    DataCell, DataTableModel, FinanceItem, finance_missing_values, finance_tables,
    metric_table_model,
};

pub use signals::{bias_text, regime_inputs, signal_age_text, signal_value_text, snapshot_bias};
pub use supply::{
    SupplyModel, SupplyTierKind, SupplyTierText, UnlockRow, supply_model, unlock_marker,
    unlock_rows,
};

pub use web::{
    WebFigureModel, WebModel, WebQuoteText, WebSourceModel, WebView, web_model, web_sourced_tables,
};

use super::labels::labels;
use super::spec::{
    Kpi, MetricKind, Period, SensitivityAxis, SensitivityReference, Unit,
    ValuationSensitivitySnapshot,
};
use crate::base::Locale;
use crate::core::format::{
    AmountUnit, Delta, Direction, Figure, Measure, format_change, format_figure,
    format_percent_change,
};

/// A metric's figure in its declared measure.
///
/// Amount metrics require a unit in the Host contract.
#[must_use]
pub fn metric_figure(kind: MetricKind, unit: Option<Unit>, value: Option<f64>) -> Figure {
    let unit = if kind == MetricKind::Amount {
        unit.expect("Host-validated amount metric requires a unit")
    } else {
        // Non-amount measure variants carry no unit.
        Unit::One
    };
    Figure::new(kind.measure(unit), value)
}

/// A per-share price, keeping all its digits.
#[must_use]
pub fn price_text(value: Option<f64>, locale: Locale) -> String {
    format_figure(Figure::new(Measure::PerShare, value), locale.format())
}

/// An amount in ones of its currency.
#[must_use]
pub fn currency_text(value: Option<f64>, locale: Locale) -> String {
    format_figure(
        Figure::new(Measure::Amount(AmountUnit::One), value),
        locale.format(),
    )
}

/// A count shortened using the locale's scales.
#[must_use]
pub fn count_text(value: Option<f64>, locale: Locale) -> String {
    format_figure(Figure::new(Measure::Count, value), locale.format())
}

/// A number given as a percentage.
#[must_use]
pub fn percent_text(value: Option<f64>, locale: Locale) -> String {
    format_figure(Figure::new(Measure::Percent, value), locale.format())
}

/// A percent computed by fin-ui (`16.4216…`) to two places (`16.42%`): a computed value carries every binary digit
/// `Measure::Percent` would print. One under 0.01% stays unrounded so it reads `<0.01%`, not 0%.
#[must_use]
pub fn computed_percent_text(percent: f64, locale: Locale) -> String {
    let shown = if percent.abs() < 0.01 {
        percent
    } else {
        (percent * 100.0).round() / 100.0
    };
    percent_text(Some(shown), locale)
}

/// A relative change since the first level in a series.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RebasedChange {
    /// An unrounded percentage change, or a missing value.
    Value(Option<f64>),
    /// Positive overflow.
    AboveRange,
    /// Negative overflow.
    BelowRange,
}

/// Rebases the level at `index` to a percentage change from the first level.
#[must_use]
pub fn rebased(values: &[Option<f64>], index: usize) -> RebasedChange {
    let (Some(Some(base)), Some(Some(value))) = (values.first(), values.get(index)) else {
        return RebasedChange::Value(None);
    };
    let change = (value / base - 1.0) * 100.0;
    if change.is_finite() {
        RebasedChange::Value(Some(change))
    } else if value < base {
        RebasedChange::BelowRange
    } else {
        RebasedChange::AboveRange
    }
}

// Rust's scientific formatting rounds to even. Exact halfway inputs need the
// larger magnitude to match JS toPrecision(4).
fn round_change(value: f64) -> f64 {
    if !value.is_finite() || value == 0.0 {
        return value.abs();
    }

    let magnitude = value.abs();
    let candidate = format!("{magnitude:.4e}");
    let (digits, exponent) = candidate.split_once('e').expect("scientific notation");
    if let Some(prefix) = digits.strip_suffix('5') {
        let place = exponent.parse::<i32>().expect("decimal exponent") - 3;

        let bits = magnitude.to_bits();
        let biased = (bits >> 52) as i32;
        let fraction = bits & ((1 << 52) - 1);
        let (significand, exponent) = if biased == 0 {
            (fraction, -1074)
        } else {
            ((1 << 52) | fraction, biased - 1075)
        };
        let trailing = significand.trailing_zeros();

        // If magnitude = odd * 2^e, dividing it by 10^place leaves an
        // odd half-integer exactly when e = place - 1 and the odd part
        // has every required factor of five.
        if exponent + trailing as i32 == place - 1
            && (place <= 0
                || 5u64
                    .checked_pow(place as u32)
                    .is_some_and(|factor| (significand >> trailing).is_multiple_of(factor)))
        {
            let coefficient = prefix
                .replace('.', "")
                .parse::<u32>()
                .expect("decimal digits")
                + 1;
            return format!("{coefficient}e{place}")
                .parse::<f64>()
                .expect("rounded decimal")
                .copysign(value);
        }
    }
    format!("{value:.3e}").parse().expect("rounded decimal")
}

/// A relative change rounded to four significant digits for display.
#[must_use]
pub fn relative_change(values: &[Option<f64>], index: usize, locale: Locale) -> Delta {
    let direction = match rebased(values, index) {
        RebasedChange::Value(value) => {
            return format_percent_change(value.map(|raw| {
                let rounded = round_change(raw);
                if rounded.is_finite() { rounded } else { raw }
            }));
        }
        RebasedChange::AboveRange => Direction::Up,
        RebasedChange::BelowRange => Direction::Down,
    };
    Delta {
        direction: Some(direction),
        text: format!("{} {}", direction.mark(), labels(locale).out_of_range),
    }
}

/// A KPI's value in its declared measure.
#[must_use]
pub fn kpi_figure(kpi: &Kpi, unit: Option<Unit>) -> Figure {
    metric_figure(kpi.kind, unit, kpi.value)
}

/// A KPI's precomputed change, when the tool supplied one.
#[must_use]
pub fn kpi_change(kpi: &Kpi, unit: Option<Unit>, locale: Locale) -> Option<Delta> {
    kpi.change.as_ref().map(|change| {
        format_change(
            metric_figure(kpi.kind, unit, None).measure,
            change.value,
            change.unit.into(),
            locale.format(),
        )
    })
}

/// Text for an assumption on a sensitivity axis.
#[must_use]
pub fn axis_text(axis: &SensitivityAxis, value: f64, locale: Locale) -> String {
    format_figure(
        metric_figure(axis.kind.into(), None, Some(value)),
        locale.format(),
    )
}

/// Text for a sensitivity result.
#[must_use]
pub fn cell_text(
    snapshot: &ValuationSensitivitySnapshot,
    value: Option<f64>,
    locale: Locale,
) -> String {
    format_figure(
        metric_figure(snapshot.metric.kind, snapshot.unit, value),
        locale.format(),
    )
}

/// Percentage change from a sensitivity reference, rounded to four significant digits.
#[must_use]
pub fn reference_change(
    value: Option<f64>,
    reference: Option<&SensitivityReference>,
) -> Option<Delta> {
    let reference = reference?;
    let change = value
        .filter(|_| reference.value > 0.0)
        .map(|value| round_change((value / reference.value - 1.0) * 100.0))
        .filter(|value| value.is_finite());
    Some(format_percent_change(change))
}

/// Whether these coordinates select the grid's base case.
#[must_use]
pub fn is_base_cell(snapshot: &ValuationSensitivitySnapshot, row: usize, column: usize) -> bool {
    snapshot
        .base
        .as_ref()
        .is_some_and(|base| base.row == row && base.column == column)
}

/// A localized fiscal period label followed by its ISO end date.
#[must_use]
pub fn period_text(period: &Period, locale: Locale) -> String {
    period_label(period.period_type, &period.period_end, locale)
}

fn period_label(kind: super::spec::PeriodType, end: &str, locale: Locale) -> String {
    format!("{} {end}", labels(locale).periods.get(kind))
}
