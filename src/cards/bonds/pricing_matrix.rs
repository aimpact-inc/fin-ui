//! `<NewIssuePricingMatrix>`: a rating by maturity-bucket primary/secondary pricing matrix,
//! stacking mid YTM, issue yield, and coupon in each cell with tap-to-inspect selection summary.

use nsh_core::prelude::*;

use super::labels::bond_labels;
use super::spec::{NewIssuePricingSnapshot, PricingMatrixCell};
use super::{bond_chip, bond_yield_text, rating_tone};
use crate::base::{Locale, Tone, missing_value};
use crate::cards::common::{caption, classes, cls};
use crate::cards::labels::labels;
use crate::core::format::NO_VALUE;

/// The props of [`NewIssuePricingMatrix`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NewIssuePricingMatrixProps {
    /// The new-issue pricing matrix, as the data tool returned it.
    pub snapshot: Prop<NewIssuePricingSnapshot>,
    /// The language the figures and labels are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// Fixed width of the sticky rating label column, in points.
const ROW_LABEL_WIDTH: f32 = 72.0;
/// Uniform width of each maturity-bucket column, in points.
const CELL_WIDTH: f32 = 96.0;
/// Height of the column header row, in points.
const HEADER_HEIGHT: f32 = 28.0;
/// Uniform height of each three-line pricing row, in points.
const ROW_HEIGHT: f32 = 68.0;

/// Finds the pricing matrix cell at zero-based `(row, col)` coordinates, if present.
#[must_use]
pub fn cell_at(cells: &[PricingMatrixCell], row: usize, col: usize) -> Option<&PricingMatrixCell> {
    let target_row = u32::try_from(row).ok()?;
    let target_col = u32::try_from(col).ok()?;
    cells
        .iter()
        .find(|cell| cell.row == target_row && cell.col == target_col)
}

/// Whether `cell` carries at least one finite pricing figure or a non-zero bond count.
///
/// Cells with `count == 0` and all three pricing figures absent (or non-finite) are treated as
/// unavailable and render as dimmed placeholders.
#[must_use]
pub fn is_cell_available(cell: &PricingMatrixCell) -> bool {
    cell.count > 0
        || cell.mid_ytm.is_some_and(f64::is_finite)
        || cell.issue_yield.is_some_and(f64::is_finite)
        || cell.coupon.is_some_and(f64::is_finite)
}

/// Short localized prefixes `(issue_prefix, coupon_prefix)` printed beside the secondary and
/// tertiary yields inside each compact matrix cell.
#[must_use]
pub const fn compact_prefixes(locale: Locale) -> (&'static str, &'static str) {
    match locale {
        Locale::En => ("Iss", "Cpn"),
        Locale::ZhHans => ("发", "票"),
        Locale::ZhHant | Locale::ZhHk => ("發", "票"),
    }
}

/// A formatted bond yield figure, marked with [`missing_value`] when absent or non-finite.
fn yield_value_text(value: Option<f64>, class: &'static str, locale: Locale) -> Text {
    let shown = bond_yield_text(value, locale);
    let blank = shown == NO_VALUE;
    let t = text(shown).number_of_lines(1).app_class(cls(class));
    if blank {
        missing_value(t, locale.no_value()).label(locale.no_value())
    } else {
        t
    }
}

/// Spoken text for an optional yield figure in accessibility labels.
fn spoken_yield(value: Option<f64>, locale: Locale) -> String {
    let shown = bond_yield_text(value, locale);
    if shown == NO_VALUE {
        locale.no_value().to_owned()
    } else {
        shown
    }
}

/// One labelled yield tile inside the bottom selection summary bar.
fn summary_metric(
    label: &'static str,
    value: Option<f64>,
    value_class: &'static str,
    locale: Locale,
) -> View {
    view()
        .app_class(cls("min-w-20 flex-1 basis-0 gap-0.5"))
        .child(
            text(label)
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground")),
        )
        .child(yield_value_text(value, value_class, locale))
}

/// Concise bottom summary bar for the selected rating × maturity bucket.
fn selection_summary(
    rating: &SharedString,
    tenor: &SharedString,
    cell: &PricingMatrixCell,
    locale: Locale,
) -> View {
    let w = bond_labels(locale);
    view()
        .app_class(cls("gap-2 rounded-lg bg-muted px-3 py-2"))
        .child(
            view()
                .app_class(cls("flex-row flex-wrap items-center justify-between gap-2"))
                .child(
                    view()
                        .app_class(cls("flex-row items-center gap-2"))
                        .child(bond_chip(rating.clone(), rating_tone(rating)))
                        .child(
                            text(tenor.clone())
                                .number_of_lines(1)
                                .app_class(cls("text-xs font-medium text-foreground tabular-nums")),
                        ),
                )
                .child(
                    text((w.bond_count)(cell.count))
                        .number_of_lines(1)
                        .app_class(cls("text-xs tabular-nums text-muted-foreground")),
                ),
        )
        .child(
            view()
                .app_class(cls("flex-row flex-wrap gap-2"))
                .child(summary_metric(
                    w.mid_ytm,
                    cell.mid_ytm,
                    "self-stretch text-xs font-semibold tabular-nums text-foreground",
                    locale,
                ))
                .child(summary_metric(
                    w.issue_yield,
                    cell.issue_yield,
                    "self-stretch text-xs font-medium tabular-nums text-foreground",
                    locale,
                ))
                .child(summary_metric(
                    w.coupon,
                    cell.coupon,
                    "self-stretch text-xs font-medium tabular-nums text-foreground",
                    locale,
                )),
        )
}

/// A rating-by-maturity new-issue pricing matrix comparing secondary mid YTM against primary
/// issue yield and coupon. Pressing any available cell highlights it and reveals its breakdown in
/// the bottom summary bar; pressing it again clears the selection.
#[component]
pub fn NewIssuePricingMatrix(
    props: NewIssuePricingMatrixProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let selected = signal(None::<(usize, usize)>);
    dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);
        let words = labels(locale);
        let (issue_prefix, coupon_prefix) = compact_prefixes(locale);
        props.snapshot.with(|s| {
            if s.ratings.is_empty() || s.tenors.is_empty() {
                return view().app_class(cls("gap-2")).child(caption(w.empty));
            }

            let active = selected.get().and_then(|(row, col)| {
                let rating = s.ratings.get(row)?;
                let tenor = s.tenors.get(col)?;
                let cell = cell_at(&s.cells, row, col).filter(|c| is_cell_available(c))?;
                Some((row, col, rating, tenor, cell))
            });
            let active_coords = active.map(|(row, col, _, _, _)| (row, col));

            let category_bar = s
                .category
                .as_ref()
                .filter(|c| !c.trim().is_empty())
                .map(|cat| {
                    view()
                        .app_class(cls("flex-row flex-wrap items-center gap-2"))
                        .child(bond_chip(cat.clone(), Tone::Neutral))
                });

            let row_labels = view()
                .w(px(ROW_LABEL_WIDTH))
                .app_class(cls("shrink-0 gap-1 pr-1.5"))
                .child(
                    view()
                        .h(px(HEADER_HEIGHT))
                        .app_class(cls("flex-row items-center border-b border-border"))
                        .child(
                            text(w.rating)
                                .number_of_lines(1)
                                .app_class(cls("text-xs font-medium text-muted-foreground")),
                        ),
                )
                .children(
                    s.ratings
                        .iter()
                        .map(|rating| {
                            view()
                                .h(px(ROW_HEIGHT))
                                .app_class(cls("justify-center overflow-hidden"))
                                .child(
                                    text(rating.clone())
                                        .number_of_lines(1)
                                        .app_class(cls("text-xs font-semibold text-foreground")),
                                )
                        })
                        .collect::<Vec<_>>(),
                );

            let header = view()
                .h(px(HEADER_HEIGHT))
                .app_class(cls("flex-row items-center gap-1 border-b border-border"))
                .children(
                    s.tenors
                        .iter()
                        .map(|tenor| {
                            view()
                                .w(px(CELL_WIDTH))
                                .app_class(cls("items-center justify-center px-1"))
                                .child(text(tenor.clone()).number_of_lines(1).app_class(cls(
                                    "text-xs font-medium text-muted-foreground tabular-nums",
                                )))
                        })
                        .collect::<Vec<_>>(),
                );

            let rows = s
                .ratings
                .iter()
                .enumerate()
                .map(|(row, rating)| {
                    let cells = s
                        .tenors
                        .iter()
                        .enumerate()
                        .map(|(col, tenor)| {
                            let cell = cell_at(&s.cells, row, col).filter(|c| is_cell_available(c));
                            let at = (words.at)(rating, tenor);
                            let Some(cell) = cell else {
                                let spoken = format!("{at}: {}", locale.no_value());
                                let blank = missing_value(
                                    text(NO_VALUE.to_owned())
                                        .number_of_lines(1)
                                        .label(spoken)
                                        .app_class(cls(
                                            "self-stretch text-center text-xs tabular-nums text-muted-foreground",
                                        )),
                                    locale.no_value(),
                                );
                                return view()
                                    .w(px(CELL_WIDTH))
                                    .h(px(ROW_HEIGHT))
                                    .app_class(cls(
                                        "items-center justify-center rounded-md border-2 border-transparent bg-muted/40 px-2 py-1.5",
                                    ))
                                    .child(blank);
                            };

                            let is_selected = active_coords == Some((row, col));
                            let frame = if is_selected {
                                "border-primary bg-primary/10"
                            } else {
                                "border-border bg-card"
                            };
                            let spoken = format!(
                                "{at}: {} {}, {} {}, {} {}, {}",
                                w.mid_ytm,
                                spoken_yield(cell.mid_ytm, locale),
                                w.issue_yield,
                                spoken_yield(cell.issue_yield, locale),
                                w.coupon,
                                spoken_yield(cell.coupon, locale),
                                (w.bond_count)(cell.count),
                            );

                            view()
                                .w(px(CELL_WIDTH))
                                .h(px(ROW_HEIGHT))
                                .role(AccessibilityRole::Button)
                                .accessible(true)
                                .label(spoken)
                                .on_press(move |_: &PressEvent| {
                                    selected.set(if selected.get() == Some((row, col)) {
                                        None
                                    } else {
                                        Some((row, col))
                                    });
                                })
                                .app_class(classes(format!(
                                    "justify-center gap-0.5 rounded-md border-2 px-2 py-1.5 {frame}"
                                )))
                                .child(yield_value_text(
                                    cell.mid_ytm,
                                    "self-stretch text-right text-xs font-semibold tabular-nums text-foreground",
                                    locale,
                                ))
                                .child(
                                    view()
                                        .app_class(cls("flex-row items-center gap-1"))
                                        .child(
                                            text(issue_prefix)
                                                .number_of_lines(1)
                                                .app_class(cls("text-xs text-muted-foreground")),
                                        )
                                        .child(yield_value_text(
                                            cell.issue_yield,
                                            "flex-1 text-right text-xs tabular-nums text-muted-foreground",
                                            locale,
                                        )),
                                )
                                .child(
                                    view()
                                        .app_class(cls("flex-row items-center gap-1"))
                                        .child(
                                            text(coupon_prefix)
                                                .number_of_lines(1)
                                                .app_class(cls("text-xs text-muted-foreground")),
                                        )
                                        .child(yield_value_text(
                                            cell.coupon,
                                            "flex-1 text-right text-xs tabular-nums text-muted-foreground",
                                            locale,
                                        )),
                                )
                        })
                        .collect::<Vec<_>>();
                    view().app_class(cls("flex-row gap-1")).children(cells)
                })
                .collect::<Vec<_>>();

            let matrix = view().flex_row().child(row_labels).child(
                scroll().horizontal().flex_1().child(
                    view()
                        .app_class(cls("gap-1"))
                        .child(header)
                        .children(rows),
                ),
            );

            let key_line = caption(format!(
                "{} · {} ({issue_prefix}) · {} ({coupon_prefix})",
                w.mid_ytm, w.issue_yield, w.coupon
            ));

            let summary = active.map(|(_, _, rating, tenor, cell)| {
                selection_summary(rating, tenor, cell, locale)
            });

            view()
                .app_class(cls("gap-2"))
                .children(category_bar)
                .child(matrix)
                .child(key_line)
                .children(summary)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_cells() -> Vec<PricingMatrixCell> {
        vec![
            PricingMatrixCell {
                row: 0,
                col: 0,
                mid_ytm: Some(4.85),
                issue_yield: Some(4.92),
                coupon: Some(4.75),
                count: 6,
            },
            PricingMatrixCell {
                row: 0,
                col: 1,
                mid_ytm: Some(5.10),
                issue_yield: None,
                coupon: None,
                count: 0,
            },
            PricingMatrixCell {
                row: 1,
                col: 0,
                mid_ytm: None,
                issue_yield: None,
                coupon: None,
                count: 3,
            },
            PricingMatrixCell {
                row: 1,
                col: 1,
                mid_ytm: None,
                issue_yield: None,
                coupon: None,
                count: 0,
            },
        ]
    }

    #[test]
    fn cell_at_finds_matching_coordinates_and_returns_none_when_absent() {
        let cells = sample_cells();
        let hit = cell_at(&cells, 0, 0).expect("expected cell at (0, 0)");
        assert_eq!(hit.mid_ytm, Some(4.85));
        assert_eq!(hit.issue_yield, Some(4.92));
        assert_eq!(hit.coupon, Some(4.75));
        assert_eq!(hit.count, 6);

        assert!(cell_at(&cells, 2, 0).is_none());
        assert!(cell_at(&cells, 0, 4).is_none());
    }

    #[test]
    fn is_cell_available_distinguishes_populated_and_empty_cells() {
        let cells = sample_cells();
        assert!(is_cell_available(&cells[0]));
        // Finite figure present even when count is 0.
        assert!(is_cell_available(&cells[1]));
        // Non-zero bond count even when pricing yields are absent.
        assert!(is_cell_available(&cells[2]));
        // Count is 0 and all three yields are None -> unavailable.
        assert!(!is_cell_available(&cells[3]));

        // Non-finite yields alone do not make a zero-count cell available.
        let nan_only = PricingMatrixCell {
            row: 2,
            col: 2,
            mid_ytm: Some(f64::NAN),
            issue_yield: Some(f64::INFINITY),
            coupon: Some(f64::NEG_INFINITY),
            count: 0,
        };
        assert!(!is_cell_available(&nan_only));
    }

    #[test]
    fn compact_prefixes_are_populated_for_all_locales() {
        for locale in [Locale::En, Locale::ZhHans, Locale::ZhHant, Locale::ZhHk] {
            let (issue, coupon) = compact_prefixes(locale);
            assert!(!issue.is_empty());
            assert!(!coupon.is_empty());
            assert_ne!(issue, coupon);
        }
    }
}
