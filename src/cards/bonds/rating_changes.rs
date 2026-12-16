//! `<RatingChangesTable>`: credit rating upgrades, downgrades, watches, and affirmations with a
//! direction filter, a frozen issuer column, and horizontally scrollable action details.

use nsh_core::prelude::*;

use super::labels::{BondLabels, bond_labels};
use super::spec::{RatingChangeRow, RatingChangesSnapshot, RatingDirection};
use super::{bond_chip, rating_direction_class, rating_tone, tinted_chip};
use crate::base::{Locale, PriceConvention, missing_value, segmented};
use crate::cards::common::cls;
use crate::core::format::NO_VALUE;

/// Filter key showing every rating action regardless of direction.
const FILTER_ALL: usize = 0;

/// Filterable rating action directions in display order; zero-count directions are hidden.
const FILTER_DIRECTIONS: [RatingDirection; 3] = [
    RatingDirection::Upgrade,
    RatingDirection::Downgrade,
    RatingDirection::Watch,
];

const ISSUER_COL_WIDTH: f32 = 148.0;
const SECTOR_COL_WIDTH: f32 = 104.0;
const ACTION_COL_WIDTH: f32 = 108.0;
const CURRENT_RATING_COL_WIDTH: f32 = 92.0;
const PREVIOUS_RATING_COL_WIDTH: f32 = 92.0;
const AGENCY_COL_WIDTH: f32 = 96.0;
const DATE_COL_WIDTH: f32 = 96.0;
const REPORT_COL_WIDTH: f32 = 204.0;
const HEADER_HEIGHT: f32 = 34.0;
const ROW_HEIGHT: f32 = 42.0;

/// The props of [`RatingChangesTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RatingChangesTableProps {
    /// Recent credit rating actions, as returned by the data tool.
    pub snapshot: Prop<RatingChangesSnapshot>,
    /// The display language (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color an upgrade or downgrade takes; follows the locale by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// Maps a segmented filter key (`0` = all, `1..=3` = upgrade / downgrade / watch) to its optional
/// [`RatingDirection`].
#[must_use]
pub fn filter_direction(key: usize) -> Option<RatingDirection> {
    key.checked_sub(1)
        .and_then(|idx| FILTER_DIRECTIONS.get(idx).copied())
}

/// Filters rating change rows by an optional [`RatingDirection`]; `None` retains every row in
/// snapshot order.
#[must_use]
pub fn filter_rating_changes(
    rows: &[RatingChangeRow],
    direction: Option<RatingDirection>,
) -> Vec<&RatingChangeRow> {
    rows.iter()
        .filter(|row| direction.is_none_or(|wanted| row.direction == wanted))
        .collect()
}

/// Returns the localized fallback label for a [`RatingDirection`].
#[must_use]
const fn direction_label(direction: RatingDirection, w: &BondLabels) -> &'static str {
    match direction {
        RatingDirection::Upgrade => w.upgrade,
        RatingDirection::Downgrade => w.downgrade,
        RatingDirection::Watch => w.watch,
        RatingDirection::Affirm => w.affirm,
    }
}

/// Builds the segmented filter options (`All`, plus each non-empty direction in `Upgrade`,
/// `Downgrade`, `Watch`) with item counts.
#[must_use]
pub fn rating_filter_options(
    rows: &[RatingChangeRow],
    w: &BondLabels,
) -> Vec<(usize, SharedString)> {
    let mut options = vec![(
        FILTER_ALL,
        SharedString::from(format!("{} {}", w.all, rows.len())),
    )];
    options.extend(
        FILTER_DIRECTIONS
            .iter()
            .enumerate()
            .filter_map(|(i, &dir)| {
                let count = rows.iter().filter(|r| r.direction == dir).count();
                (count > 0).then(|| {
                    (
                        i + 1,
                        SharedString::from(format!("{} {count}", direction_label(dir, w))),
                    )
                })
            }),
    );
    options
}

fn effective_filter(rows: &[RatingChangeRow], key: usize) -> Option<RatingDirection> {
    let wanted = filter_direction(key)?;
    rows.iter().any(|r| r.direction == wanted).then_some(wanted)
}

fn cell_text(raw: Option<&str>, class: &'static str, locale: Locale) -> Text {
    let content = raw
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(NO_VALUE);
    let mut el = text(content.to_owned())
        .number_of_lines(1)
        .app_class(cls(class));
    if content == NO_VALUE {
        el = missing_value(el, locale.no_value()).label(locale.no_value());
    }
    el
}

fn header_cell(width: f32, label: &'static str) -> View {
    view()
        .w(px(width))
        .h(px(HEADER_HEIGHT))
        .app_class(cls("flex-row items-center px-2"))
        .child(
            text(label)
                .number_of_lines(1)
                .app_class(cls("text-xs font-medium text-muted-foreground")),
        )
}

fn body_slot(width: f32, child: impl IntoElement) -> View {
    view()
        .w(px(width))
        .h(px(ROW_HEIGHT))
        .app_class(cls("flex-row items-center px-2"))
        .child(child)
}

/// Credit rating action table with a segmented direction filter (`All / Upgrade / Downgrade /
/// Watch`), frozen issuer column, and horizontally scrollable columns for sector, colored action
/// chip, current and previous ratings, agency, date, and report title.
#[component]
pub fn RatingChangesTable(props: RatingChangesTableProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let filter = signal(FILTER_ALL);

    let switch = dynamic(move || {
        let w = bond_labels(props.locale.get());
        props.snapshot.with(|s| {
            let options = rating_filter_options(&s.rows, w);
            (options.len() > 1).then(|| segmented(options, filter))
        })
    });

    let body = dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = bond_labels(locale);
        let selected_key = filter.get();

        props.snapshot.with(|s| {
            let kept = filter_rating_changes(&s.rows, effective_filter(&s.rows, selected_key));
            if kept.is_empty() {
                return view()
                    .app_class(cls("py-4 items-center"))
                    .child(text(w.empty).app_class(cls("text-sm text-muted-foreground")));
            }

            let left_header = view()
                .h(px(HEADER_HEIGHT))
                .app_class(cls("flex-row items-center border-b border-border px-2"))
                .child(
                    text(w.issuer)
                        .number_of_lines(1)
                        .app_class(cls("text-xs font-medium text-muted-foreground")),
                );

            let left_rows: Vec<View> = kept
                .iter()
                .map(|row| {
                    view()
                        .h(px(ROW_HEIGHT))
                        .app_class(cls("flex-row items-center border-b border-border px-2"))
                        .child(cell_text(
                            Some(row.issuer.as_str()),
                            "min-w-0 flex-1 text-sm font-medium text-foreground",
                            locale,
                        ))
                })
                .collect();

            let left_pane = view()
                .w(px(ISSUER_COL_WIDTH))
                .app_class(cls("shrink-0 border-r border-border"))
                .child(left_header)
                .children(left_rows);

            let right_header = view()
                .flex_row()
                .h(px(HEADER_HEIGHT))
                .app_class(cls("border-b border-border"))
                .child(header_cell(SECTOR_COL_WIDTH, w.sector))
                .child(header_cell(ACTION_COL_WIDTH, w.action))
                .child(header_cell(CURRENT_RATING_COL_WIDTH, w.current_rating))
                .child(header_cell(PREVIOUS_RATING_COL_WIDTH, w.previous_rating))
                .child(header_cell(AGENCY_COL_WIDTH, w.agency))
                .child(header_cell(DATE_COL_WIDTH, w.date))
                .child(header_cell(REPORT_COL_WIDTH, w.report));

            let right_rows: Vec<View> = kept
                .iter()
                .map(|row| {
                    let action_text = if row.action_label.trim().is_empty() {
                        SharedString::from(direction_label(row.direction, w))
                    } else {
                        row.action_label.clone()
                    };
                    let action_el = tinted_chip(
                        action_text,
                        rating_direction_class(row.direction, convention),
                    );

                    let current_str = row.current_rating.as_str().trim();
                    let current_el = if current_str.is_empty() {
                        cell_text(None, "text-sm text-muted-foreground", locale).into_element()
                    } else {
                        bond_chip(row.current_rating.clone(), rating_tone(current_str))
                            .into_element()
                    };

                    view()
                        .flex_row()
                        .h(px(ROW_HEIGHT))
                        .app_class(cls("border-b border-border"))
                        .child(body_slot(
                            SECTOR_COL_WIDTH,
                            cell_text(
                                Some(row.sector.as_str()),
                                "text-sm text-muted-foreground",
                                locale,
                            ),
                        ))
                        .child(body_slot(ACTION_COL_WIDTH, action_el))
                        .child(body_slot(CURRENT_RATING_COL_WIDTH, current_el))
                        .child(body_slot(
                            PREVIOUS_RATING_COL_WIDTH,
                            cell_text(
                                row.previous_rating.as_deref(),
                                "text-sm text-muted-foreground",
                                locale,
                            ),
                        ))
                        .child(body_slot(
                            AGENCY_COL_WIDTH,
                            cell_text(Some(row.agency.as_str()), "text-sm text-foreground", locale),
                        ))
                        .child(body_slot(
                            DATE_COL_WIDTH,
                            cell_text(
                                Some(row.date.as_str()),
                                "text-sm tabular-nums text-muted-foreground",
                                locale,
                            ),
                        ))
                        .child(body_slot(
                            REPORT_COL_WIDTH,
                            cell_text(
                                row.report_title.as_deref(),
                                "text-xs text-muted-foreground",
                                locale,
                            ),
                        ))
                })
                .collect();

            view().flex_row().child(left_pane).child(
                scroll()
                    .horizontal()
                    .flex_1()
                    .child(view().child(right_header).children(right_rows)),
            )
        })
    });

    view().app_class(cls("gap-3")).child(switch).child(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(issuer: &str, direction: RatingDirection) -> RatingChangeRow {
        RatingChangeRow {
            issuer: SharedString::from(issuer.to_owned()),
            direction,
            ..RatingChangeRow::default()
        }
    }

    #[test]
    fn filters_rating_changes_and_hides_zero_count_directions() {
        let rows = [
            row("Issuer A", RatingDirection::Upgrade),
            row("Issuer B", RatingDirection::Downgrade),
            row("Issuer C", RatingDirection::Affirm),
            row("Issuer D", RatingDirection::Upgrade),
        ];

        assert_eq!(filter_rating_changes(&rows, None).len(), 4);
        assert_eq!(
            filter_rating_changes(&rows, Some(RatingDirection::Upgrade))
                .iter()
                .map(|r| r.issuer.as_str())
                .collect::<Vec<_>>(),
            vec!["Issuer A", "Issuer D"]
        );
        assert_eq!(
            filter_rating_changes(&rows, Some(RatingDirection::Downgrade))
                .iter()
                .map(|r| r.issuer.as_str())
                .collect::<Vec<_>>(),
            vec!["Issuer B"]
        );
        assert!(filter_rating_changes(&rows, Some(RatingDirection::Watch)).is_empty());

        let options = rating_filter_options(&rows, bond_labels(Locale::En));
        assert_eq!(
            options,
            vec![
                (0, SharedString::from("All 4")),
                (1, SharedString::from("Upgrade 2")),
                (2, SharedString::from("Downgrade 1")),
            ]
        );
        // Selecting Watch (key 3) falls back to All when no Watch rows exist.
        assert_eq!(effective_filter(&rows, 3), None);
        assert_eq!(effective_filter(&rows, 1), Some(RatingDirection::Upgrade));
    }
}
