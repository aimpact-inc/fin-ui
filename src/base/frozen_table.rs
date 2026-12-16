//! `<FrozenQuoteTable>`: a generic cross-asset quote table with a fixed left identifier column and
//! a horizontally scrollable right pane of sortable columns.

use std::cmp::Ordering;

use nsh_core::prelude::*;

use super::card::cls;
use super::{Locale, PriceConvention, Tone, badge, direction_class, missing_value};
use crate::core::format::{Direction, NO_VALUE};

/// Default width of the frozen left column in points.
const DEFAULT_LEFT_WIDTH: f32 = 148.0;
/// Default width of each scrollable data column in points.
const DEFAULT_COL_WIDTH: f32 = 96.0;
/// Minimum clamped column width in points.
const MIN_COL_WIDTH: f32 = 48.0;
/// Maximum clamped column width in points.
const MAX_COL_WIDTH: f32 = 480.0;
/// Fixed header row height shared by both panes for exact alignment.
const HEADER_HEIGHT: f32 = 34.0;
/// Fixed single-line row height shared by both panes for exact alignment.
const SINGLE_LINE_ROW_HEIGHT: f32 = 40.0;
/// Fixed two-line row height shared by both panes when a row carries a subtitle or cell note.
const TWO_LINE_ROW_HEIGHT: f32 = 54.0;

fn owned(classes: String) -> Option<SharedString> {
    Some(SharedString::from(classes))
}

/// Sort direction for a [`FrozenQuoteTable`] column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FrozenSortDirection {
    /// Original snapshot order.
    #[default]
    None,
    /// Largest numeric `sort_value` first, missing last.
    Desc,
    /// Smallest numeric `sort_value` first, missing last.
    Asc,
}

/// Semantic text color tone for a cell inside [`FrozenQuoteTable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FrozenCellTone {
    /// Standard foreground ink.
    #[default]
    Neutral,
    /// Positive / rising move under the active [`PriceConvention`].
    Up,
    /// Negative / falling move under the active [`PriceConvention`].
    Down,
    /// Quiet secondary text.
    Muted,
    /// Primary brand accent.
    Accent,
}

/// One horizontally scrollable column definition in a [`FrozenTableSnapshot`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FrozenColumn {
    /// Stable column key.
    pub key: SharedString,
    /// Column header label.
    pub label: SharedString,
    /// Optional explicit width in points (defaults to `96`).
    #[prop(skip_none)]
    pub width: Option<f64>,
    /// Whether pressing the header cycles `None -> Desc -> Asc -> None`.
    pub sortable: bool,
}

/// One scrollable cell inside a [`FrozenRow`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FrozenCell {
    /// Display text; empty string renders as a missing value.
    pub text: SharedString,
    /// Numeric key used when sorting this column; missing or non-finite values always sort last.
    #[prop(skip_none)]
    pub sort_value: Option<f64>,
    /// Optional semantic text color tone.
    #[prop(skip_none)]
    pub tone: Option<FrozenCellTone>,
    /// Optional quieter second line under `text`.
    #[prop(skip_none)]
    pub note: Option<SharedString>,
}

/// One row of a [`FrozenTableSnapshot`]: frozen left header cell plus scrollable right cells.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FrozenRow {
    /// Primary label in the frozen left column.
    pub title: SharedString,
    /// Optional secondary line under `title` (e.g. ISIN, ticker, or issuer).
    #[prop(skip_none)]
    pub subtitle: Option<SharedString>,
    /// Optional compact badge next to `title`.
    #[prop(skip_none)]
    pub badge: Option<SharedString>,
    /// Scrollable right-pane cells aligned 1-to-1 with [`FrozenTableSnapshot::columns`].
    pub cells: Vec<FrozenCell>,
    /// Highlights the row across both panes when `Some(true)`.
    #[prop(skip_none)]
    pub highlighted: Option<bool>,
}

/// Snapshot payload for [`FrozenQuoteTable`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FrozenTableSnapshot {
    /// Header label for the frozen left column.
    pub left_header: SharedString,
    /// Optional explicit width for the frozen left column in points (defaults to `148`).
    #[prop(skip_none)]
    pub left_width: Option<f64>,
    /// Scrollable data columns rendered to the right of the frozen column.
    pub columns: Vec<FrozenColumn>,
    /// Data rows.
    pub rows: Vec<FrozenRow>,
}

/// The props of [`FrozenQuoteTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FrozenQuoteTableProps {
    /// Table structure and rows.
    pub snapshot: Prop<FrozenTableSnapshot>,
    /// Display language used for screen-reader missing-value labels (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Price color convention for [`FrozenCellTone::Up`] and [`FrozenCellTone::Down`]; follows the
    /// locale by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// Advances bidirectional sort state when pressing column `col`:
/// switching columns starts at [`FrozenSortDirection::Desc`]; pressing the active column cycles
/// `None -> Desc -> Asc -> None`.
#[must_use]
pub const fn next_frozen_sort(
    current: (Option<usize>, FrozenSortDirection),
    col: usize,
) -> (Option<usize>, FrozenSortDirection) {
    match current {
        (Some(active), FrozenSortDirection::Desc) if active == col => {
            (Some(col), FrozenSortDirection::Asc)
        }
        (Some(active), FrozenSortDirection::Asc) if active == col => {
            (None, FrozenSortDirection::None)
        }
        _ => (Some(col), FrozenSortDirection::Desc),
    }
}

/// Returns the row indices ordered by `col` and `dir`.
///
/// Missing (`None`) and non-finite (`NaN`, `±∞`) `sort_value` entries always sort last in both
/// descending and ascending modes, preserving original row order on ties.
#[must_use]
pub fn order_frozen_rows(
    rows: &[FrozenRow],
    col: Option<usize>,
    dir: FrozenSortDirection,
) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    let Some(col_idx) = col else {
        return order;
    };
    if dir == FrozenSortDirection::None {
        return order;
    }

    let sort_key = |row_idx: usize| -> Option<f64> {
        rows[row_idx]
            .cells
            .get(col_idx)
            .and_then(|cell| cell.sort_value)
            .filter(|v| v.is_finite())
            .map(|v| if v == 0.0 { 0.0 } else { v })
    };

    order.sort_by(|&a, &b| match (sort_key(a), sort_key(b)) {
        (Some(x), Some(y)) => {
            let ord = match dir {
                FrozenSortDirection::Desc => y.total_cmp(&x),
                FrozenSortDirection::Asc => x.total_cmp(&y),
                FrozenSortDirection::None => Ordering::Equal,
            };
            ord.then_with(|| a.cmp(&b))
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => a.cmp(&b),
    });

    order
}

fn sanitize_width(width: Option<f64>, fallback: f32) -> f32 {
    width
        .filter(|v| v.is_finite() && *v > 0.0)
        .map_or(fallback, |v| (v as f32).clamp(MIN_COL_WIDTH, MAX_COL_WIDTH))
}

const fn tone_class(tone: FrozenCellTone, convention: PriceConvention) -> &'static str {
    match tone {
        FrozenCellTone::Neutral => "text-foreground",
        FrozenCellTone::Up => direction_class(Some(Direction::Up), convention),
        FrozenCellTone::Down => direction_class(Some(Direction::Down), convention),
        FrozenCellTone::Muted => "text-muted-foreground",
        FrozenCellTone::Accent => "text-primary",
    }
}

fn row_height(row: &FrozenRow) -> f32 {
    let has_second_line = row
        .subtitle
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty())
        || row
            .cells
            .iter()
            .any(|c| c.note.as_deref().is_some_and(|n| !n.trim().is_empty()));
    if has_second_line {
        TWO_LINE_ROW_HEIGHT
    } else {
        SINGLE_LINE_ROW_HEIGHT
    }
}

fn header_indicator(label: &str, dir: FrozenSortDirection) -> String {
    match dir {
        FrozenSortDirection::Desc => format!("{label} ▼"),
        FrozenSortDirection::Asc => format!("{label} ▲"),
        FrozenSortDirection::None => label.to_owned(),
    }
}

/// A cross-asset frozen-column quote table: fixed left column with title, subtitle and optional
/// badge beside a single horizontally scrolling pane whose column headers and row heights stay
/// locked to the frozen pane. Pressing a sortable column cycles `None -> Desc -> Asc -> None`.
#[component]
pub fn FrozenQuoteTable(props: FrozenQuoteTableProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let sort_state = signal((None::<usize>, FrozenSortDirection::None));

    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let raw_sort = sort_state.get();

        props.snapshot.with(|s| {
            let active_col = raw_sort
                .0
                .filter(|&c| s.columns.get(c).is_some_and(|col| col.sortable));
            let active_dir = if active_col.is_some() {
                raw_sort.1
            } else {
                FrozenSortDirection::None
            };

            let left_w = sanitize_width(s.left_width, DEFAULT_LEFT_WIDTH);
            let col_widths: Vec<f32> = s
                .columns
                .iter()
                .map(|c| sanitize_width(c.width, DEFAULT_COL_WIDTH))
                .collect();

            let ordered = order_frozen_rows(&s.rows, active_col, active_dir);
            let heights: Vec<f32> = ordered
                .iter()
                .map(|&idx| row_height(&s.rows[idx]))
                .collect();

            let left_header = view()
                .h(px(HEADER_HEIGHT))
                .app_class(cls("flex-row items-center border-b border-border px-2"))
                .child(
                    text(s.left_header.clone())
                        .number_of_lines(1)
                        .app_class(cls("text-xs font-medium text-muted-foreground")),
                );

            let left_rows: Vec<View> = ordered
                .iter()
                .zip(&heights)
                .map(|(&row_idx, &h)| {
                    let row = &s.rows[row_idx];
                    let highlighted = row.highlighted.unwrap_or(false);
                    let row_class = if highlighted {
                        "justify-center gap-0.5 border-b border-border bg-muted px-2"
                    } else {
                        "justify-center gap-0.5 border-b border-border px-2"
                    };

                    let title_str = row.title.as_str().trim();
                    let mut title_el = text(if title_str.is_empty() {
                        NO_VALUE.to_owned()
                    } else {
                        row.title.to_string()
                    })
                    .number_of_lines(1)
                    .app_class(cls("min-w-0 flex-1 text-sm font-medium text-foreground"));
                    if title_str.is_empty() {
                        title_el =
                            missing_value(title_el, locale.no_value()).label(locale.no_value());
                    }

                    let badge_el = row
                        .badge
                        .as_deref()
                        .map(str::trim)
                        .filter(|b| !b.is_empty())
                        .map(|b| {
                            view()
                                .app_class(cls("shrink-0"))
                                .child(badge(b.to_owned(), Tone::Neutral))
                        });

                    let subtitle_el = row
                        .subtitle
                        .as_deref()
                        .map(str::trim)
                        .filter(|sub| !sub.is_empty())
                        .map(|sub| {
                            text(sub.to_owned())
                                .number_of_lines(1)
                                .app_class(cls("text-xs tabular-nums text-muted-foreground"))
                        });

                    view()
                        .h(px(h))
                        .app_class(cls(row_class))
                        .child(
                            view()
                                .app_class(cls("flex-row items-center gap-1.5"))
                                .child(title_el)
                                .children(badge_el),
                        )
                        .children(subtitle_el)
                })
                .collect();

            let left_pane = view()
                .w(px(left_w))
                .app_class(cls("shrink-0 border-r border-border"))
                .child(left_header)
                .children(left_rows);

            let right_header_cells: Vec<View> = s
                .columns
                .iter()
                .zip(&col_widths)
                .enumerate()
                .map(|(col_idx, (col, &col_w))| {
                    let col_dir = if active_col == Some(col_idx) {
                        active_dir
                    } else {
                        FrozenSortDirection::None
                    };
                    let label = header_indicator(col.label.as_str(), col_dir);
                    let ink = if col_dir != FrozenSortDirection::None {
                        "text-xs font-semibold text-foreground"
                    } else {
                        "text-xs font-medium text-muted-foreground"
                    };
                    let cell_text = text(label.clone()).number_of_lines(1).app_class(cls(ink));
                    let slot = view()
                        .w(px(col_w))
                        .h(px(HEADER_HEIGHT))
                        .app_class(cls("flex-row items-center justify-end px-2"));
                    if col.sortable {
                        slot.role(AccessibilityRole::Button)
                            .accessible(true)
                            .label(label)
                            .on_press(move |_: &PressEvent| {
                                sort_state.set(next_frozen_sort(sort_state.get(), col_idx));
                            })
                            .child(cell_text)
                    } else {
                        slot.child(cell_text)
                    }
                })
                .collect();

            let right_header = view()
                .flex_row()
                .h(px(HEADER_HEIGHT))
                .app_class(cls("border-b border-border"))
                .children(right_header_cells);

            let right_rows: Vec<View> = ordered
                .iter()
                .zip(&heights)
                .map(|(&row_idx, &h)| {
                    let row = &s.rows[row_idx];
                    let highlighted = row.highlighted.unwrap_or(false);
                    let row_class = if highlighted {
                        "border-b border-border bg-muted"
                    } else {
                        "border-b border-border"
                    };

                    let cells: Vec<View> = s
                        .columns
                        .iter()
                        .zip(&col_widths)
                        .enumerate()
                        .map(|(col_idx, (_, &col_w))| {
                            let cell = row.cells.get(col_idx);
                            let raw_text = cell
                                .map(|c| c.text.as_str().trim())
                                .filter(|t| !t.is_empty())
                                .unwrap_or(NO_VALUE);
                            let blank = raw_text == NO_VALUE;
                            let tone = cell.and_then(|c| c.tone).unwrap_or_default();
                            let ink = if blank {
                                "text-muted-foreground"
                            } else {
                                tone_class(tone, convention)
                            };

                            let mut main_el = text(raw_text.to_owned())
                                .number_of_lines(1)
                                .app_class(owned(format!("text-right text-sm tabular-nums {ink}")));
                            if blank {
                                main_el = missing_value(main_el, locale.no_value())
                                    .label(locale.no_value());
                            } else if let Some(spoken) = locale.spoken(raw_text) {
                                main_el = main_el.label(spoken);
                            }

                            let note_el = cell
                                .and_then(|c| c.note.as_deref())
                                .map(str::trim)
                                .filter(|n| !n.is_empty())
                                .map(|n| {
                                    text(n.to_owned()).number_of_lines(1).app_class(cls(
                                        "text-right text-xs tabular-nums text-muted-foreground",
                                    ))
                                });

                            view()
                                .w(px(col_w))
                                .h(px(h))
                                .app_class(cls("items-end justify-center gap-0.5 px-2"))
                                .child(main_el)
                                .children(note_el)
                        })
                        .collect();

                    view()
                        .flex_row()
                        .h(px(h))
                        .app_class(cls(row_class))
                        .children(cells)
                })
                .collect();

            view().flex_row().child(left_pane).child(
                scroll()
                    .horizontal()
                    .flex_1()
                    .child(view().child(right_header).children(right_rows)),
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row_with_values(title: &str, values: &[Option<f64>]) -> FrozenRow {
        FrozenRow {
            title: SharedString::from(title.to_owned()),
            cells: values
                .iter()
                .map(|&sort_value| FrozenCell {
                    text: sort_value
                        .map_or_else(String::new, |v| format!("{v:.2}"))
                        .into(),
                    sort_value,
                    ..FrozenCell::default()
                })
                .collect(),
            ..FrozenRow::default()
        }
    }

    #[test]
    fn sort_cycle_transitions_none_desc_asc_none() {
        let s0 = (None, FrozenSortDirection::None);
        let s1 = next_frozen_sort(s0, 1);
        assert_eq!(s1, (Some(1), FrozenSortDirection::Desc));
        let s2 = next_frozen_sort(s1, 1);
        assert_eq!(s2, (Some(1), FrozenSortDirection::Asc));
        let s3 = next_frozen_sort(s2, 1);
        assert_eq!(s3, (None, FrozenSortDirection::None));
        // Switching to a different column restarts at Desc.
        assert_eq!(
            next_frozen_sort(s2, 2),
            (Some(2), FrozenSortDirection::Desc)
        );
    }

    #[test]
    fn order_frozen_rows_sorts_desc_asc_with_missing_and_nan_last() {
        let rows = [
            row_with_values("A", &[Some(4.2)]),
            row_with_values("B", &[None]),
            row_with_values("C", &[Some(6.1)]),
            row_with_values("D", &[Some(f64::NAN)]),
            row_with_values("E", &[Some(4.2)]),
            row_with_values("F", &[Some(2.5)]),
        ];

        assert_eq!(
            order_frozen_rows(&rows, None, FrozenSortDirection::Desc),
            vec![0, 1, 2, 3, 4, 5]
        );
        assert_eq!(
            order_frozen_rows(&rows, Some(0), FrozenSortDirection::None),
            vec![0, 1, 2, 3, 4, 5]
        );
        // Desc: C (6.1), A (4.2), E (4.2), F (2.5), then missing B, D in original order.
        assert_eq!(
            order_frozen_rows(&rows, Some(0), FrozenSortDirection::Desc),
            vec![2, 0, 4, 5, 1, 3]
        );
        // Asc: F (2.5), A (4.2), E (4.2), C (6.1), then missing B, D still last in original order.
        assert_eq!(
            order_frozen_rows(&rows, Some(0), FrozenSortDirection::Asc),
            vec![5, 0, 4, 2, 1, 3]
        );
        // Out-of-bounds column keeps original order.
        assert_eq!(
            order_frozen_rows(&rows, Some(9), FrozenSortDirection::Desc),
            vec![0, 1, 2, 3, 4, 5]
        );
    }

    #[test]
    fn tone_classes_respect_price_convention() {
        assert_eq!(
            tone_class(FrozenCellTone::Up, PriceConvention::GreenUp),
            "text-price-up"
        );
        assert_eq!(
            tone_class(FrozenCellTone::Down, PriceConvention::GreenUp),
            "text-price-down"
        );
        assert_eq!(
            tone_class(FrozenCellTone::Up, PriceConvention::RedUp),
            "text-price-down"
        );
        assert_eq!(
            tone_class(FrozenCellTone::Down, PriceConvention::RedUp),
            "text-price-up"
        );
        assert_eq!(
            tone_class(FrozenCellTone::Accent, PriceConvention::GreenUp),
            "text-primary"
        );
    }
}
