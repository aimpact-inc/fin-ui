//! `<BondRiskPanel>`: a 4-column table of bond risk sensitivities and spread metrics across Bid,
//! Mid, and Ask with optional unit suffixes and convention-colored directional rows.

use nsh_core::prelude::*;

use super::labels::bond_labels;
use super::spec::BondRiskSnapshot;
use crate::base::{Cell, Column, Locale, PriceConvention, direction_class, table};
use crate::cards::common::{cls, figure_cell};
use crate::core::format::{Direction, NO_VALUE, format_fixed};

/// The props of [`BondRiskPanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BondRiskPanelProps {
    /// Risk sensitivities and spread analytics, as the data tool returned them.
    pub snapshot: Prop<BondRiskSnapshot>,
    /// The language the figures and column labels are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// Formatted text and optional directional hint for one numeric cell in [`BondRiskPanel`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FormattedRiskValue {
    pub text: String,
    pub direction: Option<Direction>,
}

/// Formats one numeric risk cell with an optional unit suffix (`%` attached tightly; `bp` and
/// other units separated by a space). When `colored` is `true`, positive figures carry a `+` sign
/// and a semantic [`Direction`] is returned so the cell colors under [`PriceConvention`].
///
/// Missing or non-finite inputs always produce [`NO_VALUE`] with `direction: None`.
#[must_use]
pub(crate) fn format_risk_value(
    value: Option<f64>,
    unit: Option<&str>,
    colored: bool,
    locale: Locale,
) -> FormattedRiskValue {
    let Some(v) = value.filter(|v| v.is_finite()) else {
        return FormattedRiskValue {
            text: NO_VALUE.to_owned(),
            direction: None,
        };
    };
    let clean_unit = unit.map(str::trim).filter(|u| !u.is_empty());
    let places = match clean_unit {
        Some(u) if u.eq_ignore_ascii_case("bp") || u.eq_ignore_ascii_case("bps") => 1,
        _ => 2,
    };
    let number = format_fixed(Some(v), places, colored, locale.format());
    let direction = colored.then(|| {
        if number.starts_with('+') {
            Direction::Up
        } else if number.starts_with('−') {
            Direction::Down
        } else {
            Direction::Flat
        }
    });
    let text = match clean_unit {
        None => number,
        Some(u) if u.starts_with('%') || u.starts_with('‰') || u.starts_with('×') => {
            format!("{number}{u}")
        }
        Some(u) => format!("{number} {u}"),
    };
    FormattedRiskValue { text, direction }
}

/// Builds one right-aligned tabular [`Cell`] for a risk metric's Bid, Mid, or Ask value.
fn risk_cell(
    value: Option<f64>,
    unit: Option<&str>,
    colored: bool,
    emphasize: bool,
    locale: Locale,
    convention: PriceConvention,
) -> Cell {
    let formatted = format_risk_value(value, unit, colored, locale);
    let cell = figure_cell(formatted.text, locale);
    match (emphasize, formatted.direction) {
        (true, Some(dir)) => cell.class(format!(
            "font-medium {}",
            direction_class(Some(dir), convention)
        )),
        (false, Some(dir)) => cell.class(direction_class(Some(dir), convention)),
        (true, None) => cell.class("font-medium"),
        (false, None) => cell,
    }
}

/// A 4-column table (`Metric | Bid | Mid | Ask`) of bond duration, convexity, DV01, spread, and
/// yield metrics, with optional unit suffixes and directional coloring on flagged rows.
#[component]
pub fn BondRiskPanel(props: BondRiskPanelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = bond_labels(locale);
        props.snapshot.with(|s| {
            if s.rows.is_empty() {
                return text(w.empty)
                    .app_class(cls("py-4 text-center text-sm text-muted-foreground"))
                    .into_element();
            }
            let columns = [
                Column::text(w.metric).grow(1.8),
                Column::figure(w.bid),
                Column::figure(w.mid),
                Column::figure(w.ask),
            ];
            let rows = s
                .rows
                .iter()
                .map(|row| {
                    let colored = row.colored == Some(true);
                    let unit = row.unit.as_deref();
                    vec![
                        Cell::new(row.label.clone()).class("font-medium"),
                        risk_cell(row.bid, unit, colored, false, locale, convention),
                        risk_cell(row.mid, unit, colored, true, locale, convention),
                        risk_cell(row.ask, unit, colored, false, locale, convention),
                    ]
                })
                .collect();
            table(&columns, rows).into_element()
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_risk_value_respects_units_and_precision() {
        let dur = format_risk_value(Some(4.152), None, false, Locale::En);
        assert_eq!(dur.text, "4.15");
        assert_eq!(dur.direction, None);

        let ytm = format_risk_value(Some(5.4), Some("%"), false, Locale::En);
        assert_eq!(ytm.text, "5.40%");
        assert_eq!(ytm.direction, None);

        let spread = format_risk_value(Some(185.0), Some("bp"), false, Locale::ZhHans);
        assert_eq!(spread.text, "185.0 bp");
        assert_eq!(spread.direction, None);

        let custom = format_risk_value(Some(0.046), Some("USD"), false, Locale::En);
        assert_eq!(custom.text, "0.05 USD");
        assert_eq!(custom.direction, None);
    }

    #[test]
    fn format_risk_value_assigns_direction_when_colored() {
        let up = format_risk_value(Some(12.5), Some("bp"), true, Locale::En);
        assert_eq!(up.text, "+12.5 bp");
        assert_eq!(up.direction, Some(Direction::Up));

        let down = format_risk_value(Some(-0.35), Some("%"), true, Locale::ZhHant);
        assert_eq!(down.text, "−0.35%");
        assert_eq!(down.direction, Some(Direction::Down));

        let flat = format_risk_value(Some(-0.001), Some("%"), true, Locale::En);
        assert_eq!(flat.text, "0.00%");
        assert_eq!(flat.direction, Some(Direction::Flat));
    }

    #[test]
    fn format_risk_value_returns_no_value_for_missing_or_non_finite() {
        for bad in [
            None,
            Some(f64::NAN),
            Some(f64::INFINITY),
            Some(f64::NEG_INFINITY),
        ] {
            let out = format_risk_value(bad, Some("bp"), true, Locale::En);
            assert_eq!(out.text, NO_VALUE);
            assert_eq!(out.direction, None);
        }
    }
}
