//! The asset-management cards: a portfolio's headline, allocation, holdings, contributions, risk, rebalancing trades
//! and cash flows. Each is the body of its widget: the app's frame holds the title and the date.

pub mod allocation;
pub mod cashflow;
pub mod contribution;
pub mod holdings;
pub mod labels;
pub mod rebalance;
pub mod risk;
pub mod spec;
pub mod summary;

use nsh_core::prelude::*;

use crate::base::{Locale, PriceConvention, direction_class};
use crate::cards::common::{classes, cls};
use crate::cards::data::percent_text;
use crate::core::format::{self, Direction, format_number};

/// One color per part, in order: the five chart tokens, then the muted foreground.
pub(crate) const PARTS: [&str; 6] = [
    "chart-1",
    "chart-2",
    "chart-3",
    "chart-4",
    "chart-5",
    "muted-foreground",
];

/// The color token of part `index`.
pub(crate) fn part(index: usize) -> &'static str {
    PARTS[index % PARTS.len()]
}

/// Which side of its column a cell keeps to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Start,
    End,
}

/// A table line of cells, each `(share of the width, side, content)`, over a thin rule.
pub(crate) fn row(cells: Vec<(f32, Side, AnyElement)>, header: bool) -> View {
    view()
        .app_class(cls(if header {
            "flex-row items-center gap-3 border-b border-border pb-1.5"
        } else {
            "flex-row items-center gap-3 border-b border-border py-2"
        }))
        .children(
            cells
                .into_iter()
                .map(|(grow, side, content)| {
                    view()
                        .flex_grow(grow)
                        .basis(px(0.0))
                        .app_class(cls(match side {
                            Side::Start => "items-start",
                            Side::End => "items-end",
                        }))
                        .child(content)
                })
                .collect::<Vec<_>>(),
        )
}

/// A column header.
pub(crate) fn head(label: impl Into<SharedString>) -> AnyElement {
    text(label.into())
        .number_of_lines(1)
        .app_class(cls("text-xs font-medium text-muted-foreground"))
        .into_element()
}

/// A figure in tabular digits, with `class` for its color and size.
pub(crate) fn figure(content: impl Into<SharedString>, class: &str) -> AnyElement {
    text(content.into())
        .number_of_lines(1)
        .app_class(classes(format!("text-sm tabular-nums {class}")))
        .into_element()
}

/// A value's direction; missing has none.
pub(crate) fn direction(value: Option<f64>) -> Option<Direction> {
    value.map(|v| {
        if v > 0.0 {
            Direction::Up
        } else if v < 0.0 {
            Direction::Down
        } else {
            Direction::Flat
        }
    })
}

/// The text color of a gain or loss.
pub(crate) fn tone(value: Option<f64>, convention: PriceConvention) -> &'static str {
    direction_class(direction(value), convention)
}

/// A percent with its sign and no mark, as a return column shows it: `+9.8%`, `−3.18%`.
pub(crate) fn signed_percent(value: Option<f64>, locale: Locale) -> String {
    let Some(v) = value else {
        return format::NO_VALUE.to_owned();
    };
    let sign = if v > 0.0 {
        "+"
    } else if v < 0.0 {
        "−"
    } else {
        "±"
    };
    format!("{sign}{}", percent_text(Some(v.abs()), locale))
}

/// Rounds away the binary noise of a sum or difference of figures given to two decimals.
pub(crate) fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// A size in percentage points, no sign: `9.75 pp`, `9.75 个百分点`.
pub(crate) fn points_text(value: f64, locale: Locale) -> String {
    let l = locale.format();
    format!(
        "{}{}",
        format_number(cents(value.abs()), l),
        format::labels(l).points
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_percent_and_points() {
        assert_eq!(signed_percent(Some(9.8), Locale::En), "+9.8%");
        assert_eq!(signed_percent(Some(-3.18), Locale::En), "−3.18%");
        assert_eq!(signed_percent(Some(0.0), Locale::En), "±0%");
        assert_eq!(signed_percent(None, Locale::En), "");
        assert_eq!(points_text(16.95 - 7.2, Locale::ZhHans), "9.75 个百分点");
        assert_eq!(points_text(-0.15, Locale::En), "0.15 pp");
    }
}
