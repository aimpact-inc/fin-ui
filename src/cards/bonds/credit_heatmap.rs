//! `<CreditHeatmap>`: a credit rating by tenor matrix shaded across five diverging basis-point
//! spread-change bands, with a fixed rating column, horizontal tenor scroll, and tap-to-inspect
//! selection readout.

use nsh_core::prelude::*;

use super::labels::{BondLabels, bond_labels};
use super::spec::{CreditHeatmapCell, CreditHeatmapSnapshot};
use super::{bond_chip, bond_fixed_text, bps_change_text, rating_tone};
use crate::base::{Locale, PriceConvention, Tone, missing_value};
use crate::cards::common::{caption, classes, cls};
use crate::cards::labels::labels;
use crate::core::format::NO_VALUE;
use crate::core::layout::bonds::{BpsBand, DEFAULT_BPS_THRESHOLD, bps_band};

/// The props of [`CreditHeatmap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CreditHeatmapProps {
    /// The credit spread change matrix, as the data tool returned it.
    pub snapshot: Prop<CreditHeatmapSnapshot>,
    /// The language the figures and labels are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// Fixed width of the sticky rating label column, in points.
const ROW_LABEL_WIDTH: f32 = 72.0;
/// Uniform width of each tenor column, in points.
const CELL_WIDTH: f32 = 88.0;
/// Height of the column header row, in points.
const HEADER_HEIGHT: f32 = 28.0;
/// Uniform height of each rating row, in points.
const ROW_HEIGHT: f32 = 48.0;

/// The five basis-point bands in legend order, from strongest tightening to strongest widening.
pub const ALL_BPS_BANDS: [BpsBand; 5] = [
    BpsBand::DeepTight,
    BpsBand::Tight,
    BpsBand::Flat,
    BpsBand::Wide,
    BpsBand::DeepWide,
];

/// Resolves the effective basis-point threshold, falling back to [`DEFAULT_BPS_THRESHOLD`] when
/// absent, non-finite, or non-positive.
#[must_use]
pub fn effective_threshold(threshold_bps: Option<f64>) -> f64 {
    threshold_bps
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(DEFAULT_BPS_THRESHOLD)
}

/// Finds the heatmap cell at zero-based `(row, col)` coordinates, if present.
#[must_use]
pub fn cell_at(cells: &[CreditHeatmapCell], row: usize, col: usize) -> Option<&CreditHeatmapCell> {
    let target_row = u32::try_from(row).ok()?;
    let target_col = u32::try_from(col).ok()?;
    cells
        .iter()
        .find(|cell| cell.row == target_row && cell.col == target_col)
}

/// Whether `cell` carries a finite basis-point observation that can be shaded and selected.
#[must_use]
pub fn is_cell_populated(cell: &CreditHeatmapCell) -> bool {
    cell.bps.is_some_and(f64::is_finite)
}

/// Semantic `(surface_class, text_class)` Tailwind tokens for a discrete spread-change band.
///
/// Tightening (`bps < 0`) is favorable for bond prices and widening (`bps > 0`) is adverse:
/// - Under [`PriceConvention::GreenUp`], tightening shades in green (`price-up`) and severe
///   widening in red (`price-down`), with amber (`warning`) for mild widening and muted for flat.
/// - Under [`PriceConvention::RedUp`], the directional tokens swap so tightening shades in red
///   (`price-down`) and severe widening in green (`price-up`), matching `direction_class`.
/// - Missing cells (`None`) receive a dimmed muted surface and muted ink.
#[must_use]
pub const fn band_classes(
    band: Option<BpsBand>,
    convention: PriceConvention,
) -> (&'static str, &'static str) {
    match (band, convention) {
        (Some(BpsBand::DeepTight), PriceConvention::GreenUp) => ("bg-price-up/20", "text-price-up"),
        (Some(BpsBand::Tight), PriceConvention::GreenUp) => ("bg-price-up/10", "text-price-up"),
        (Some(BpsBand::DeepWide), PriceConvention::GreenUp) => {
            ("bg-price-down/20", "text-price-down")
        }
        (Some(BpsBand::DeepTight), PriceConvention::RedUp) => {
            ("bg-price-down/20", "text-price-down")
        }
        (Some(BpsBand::Tight), PriceConvention::RedUp) => ("bg-price-down/10", "text-price-down"),
        (Some(BpsBand::DeepWide), PriceConvention::RedUp) => ("bg-price-up/20", "text-price-up"),
        (Some(BpsBand::Flat), _) => ("bg-muted", "text-foreground"),
        (Some(BpsBand::Wide), _) => ("bg-warning/20", "text-warning"),
        (None, _) => ("bg-muted/40", "text-muted-foreground"),
    }
}

/// Formats `threshold` without trailing decimals when whole (e.g. `5`), or to one decimal (`2.5`).
fn threshold_text(threshold: f64, locale: Locale) -> String {
    let places = if (threshold - threshold.round()).abs() < 1e-9 {
        0
    } else {
        1
    };
    bond_fixed_text(Some(threshold), places, locale)
}

/// Concise localized label for one band in the five-band legend strip.
#[must_use]
pub fn band_legend_label(band: BpsBand, threshold_label: &str, w: &BondLabels) -> String {
    match band {
        BpsBand::DeepTight => format!("≤−{threshold_label} bp"),
        BpsBand::Tight => w.bps_tighter.to_owned(),
        BpsBand::Flat => w.bps_flat.to_owned(),
        BpsBand::Wide => w.bps_wider.to_owned(),
        BpsBand::DeepWide => format!("≥+{threshold_label} bp"),
    }
}

/// Five-band semantic legend strip below the heatmap.
fn legend_strip(threshold_label: &str, convention: PriceConvention, w: &BondLabels) -> View {
    view()
        .app_class(cls("flex-row flex-wrap items-center gap-x-3 gap-y-1"))
        .children(
            ALL_BPS_BANDS
                .into_iter()
                .map(|band| {
                    let (surface, _) = band_classes(Some(band), convention);
                    let border = if band == BpsBand::Flat {
                        " border border-border"
                    } else {
                        ""
                    };
                    view()
                        .app_class(cls("flex-row items-center gap-1"))
                        .child(view().app_class(classes(format!(
                            "size-3 shrink-0 rounded-sm {surface}{border}"
                        ))))
                        .child(
                            text(band_legend_label(band, threshold_label, w))
                                .number_of_lines(1)
                                .app_class(cls("text-xs text-muted-foreground tabular-nums")),
                        )
                })
                .collect::<Vec<_>>(),
        )
}

/// Bottom readout bar showing the selected cell's rating, tenor, bps change, and bond count.
fn selection_readout(
    rating: &SharedString,
    tenor: &SharedString,
    cell: &CreditHeatmapCell,
    threshold: f64,
    locale: Locale,
    convention: PriceConvention,
) -> View {
    let w = bond_labels(locale);
    let band = cell.bps.and_then(|v| bps_band(v, threshold));
    let (_, ink) = band_classes(band, convention);
    let bps_str = bps_change_text(cell.bps, locale);
    let count_str = (w.bond_count)(cell.count);
    view()
        .app_class(cls(
            "flex-row flex-wrap items-center justify-between gap-2 rounded-lg bg-muted px-3 py-2",
        ))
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
            view()
                .app_class(cls("flex-row items-baseline gap-2"))
                .child(
                    text(bps_str)
                        .number_of_lines(1)
                        .app_class(classes(format!("text-xs font-semibold tabular-nums {ink}"))),
                )
                .child(
                    text(count_str)
                        .number_of_lines(1)
                        .app_class(cls("text-xs tabular-nums text-muted-foreground")),
                ),
        )
}

/// A rating-by-tenor diverging credit spread change heatmap. Pressing any populated cell highlights
/// it and updates the bottom readout bar; pressing it again clears the selection.
#[component]
pub fn CreditHeatmap(props: CreditHeatmapProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let selected = signal(None::<(usize, usize)>);
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = bond_labels(locale);
        let words = labels(locale);
        props.snapshot.with(|s| {
            if s.ratings.is_empty() || s.tenors.is_empty() {
                return view().app_class(cls("gap-2")).child(caption(w.empty));
            }

            let threshold = effective_threshold(s.threshold_bps);
            let threshold_label = threshold_text(threshold, locale);

            let active = selected.get().and_then(|(row, col)| {
                let rating = s.ratings.get(row)?;
                let tenor = s.tenors.get(col)?;
                let cell = cell_at(&s.cells, row, col).filter(|c| is_cell_populated(c))?;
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
                            let cell = cell_at(&s.cells, row, col).filter(|c| is_cell_populated(c));
                            let at = (words.at)(rating, tenor);
                            let Some(cell) = cell else {
                                let (surface, ink) = band_classes(None, convention);
                                let spoken = format!("{at}: {}", locale.no_value());
                                let blank = missing_value(
                                    text(NO_VALUE.to_owned())
                                        .number_of_lines(1)
                                        .label(spoken)
                                        .app_class(classes(format!(
                                            "self-stretch text-center text-xs tabular-nums {ink}"
                                        ))),
                                    locale.no_value(),
                                );
                                return view()
                                    .w(px(CELL_WIDTH))
                                    .h(px(ROW_HEIGHT))
                                    .app_class(classes(format!(
                                        "items-center justify-center rounded-md border-2 border-transparent px-1.5 py-1 {surface}"
                                    )))
                                    .child(blank);
                            };

                            let band = cell.bps.and_then(|v| bps_band(v, threshold));
                            let (surface, ink) = band_classes(band, convention);
                            let is_selected = active_coords == Some((row, col));
                            let border = if is_selected {
                                "border-primary"
                            } else {
                                "border-transparent"
                            };
                            let bps_str = bps_change_text(cell.bps, locale);
                            let count_str = (w.bond_count)(cell.count);
                            let spoken = format!("{at}: {bps_str}, {count_str}");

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
                                    "items-center justify-center gap-0.5 rounded-md border-2 px-1.5 py-1 {surface} {border}"
                                )))
                                .child(text(bps_str).number_of_lines(1).app_class(classes(
                                    format!("text-xs font-semibold tabular-nums {ink}"),
                                )))
                                .child(text(count_str).number_of_lines(1).app_class(cls(
                                    "text-xs tabular-nums text-muted-foreground",
                                )))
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

            let readout = match active {
                Some((_, _, rating, tenor, cell)) => {
                    selection_readout(rating, tenor, cell, threshold, locale, convention)
                        .into_element()
                }
                None => caption((w.heatmap_note)(&threshold_label)).into_element(),
            };

            view()
                .app_class(cls("gap-2"))
                .children(category_bar)
                .child(matrix)
                .child(legend_strip(&threshold_label, convention, w))
                .child(readout)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_cells() -> Vec<CreditHeatmapCell> {
        vec![
            CreditHeatmapCell {
                row: 0,
                col: 0,
                bps: Some(-6.4),
                count: 12,
            },
            CreditHeatmapCell {
                row: 0,
                col: 1,
                bps: Some(-2.1),
                count: 8,
            },
            CreditHeatmapCell {
                row: 1,
                col: 0,
                bps: Some(0.0),
                count: 5,
            },
            CreditHeatmapCell {
                row: 1,
                col: 1,
                bps: Some(3.2),
                count: 4,
            },
            CreditHeatmapCell {
                row: 2,
                col: 0,
                bps: Some(7.5),
                count: 3,
            },
            CreditHeatmapCell {
                row: 2,
                col: 1,
                bps: None,
                count: 0,
            },
        ]
    }

    #[test]
    fn cell_at_finds_matching_coordinates_and_returns_none_when_absent() {
        let cells = sample_cells();
        let hit = cell_at(&cells, 1, 1).expect("expected cell at (1, 1)");
        assert_eq!(hit.bps, Some(3.2));
        assert_eq!(hit.count, 4);

        assert!(cell_at(&cells, 0, 2).is_none());
        assert!(cell_at(&cells, 9, 9).is_none());
    }

    #[test]
    fn is_cell_populated_requires_finite_bps() {
        let cells = sample_cells();
        assert!(is_cell_populated(&cells[0]));
        assert!(is_cell_populated(&cells[2]));
        assert!(!is_cell_populated(&cells[5]));

        let nan_cell = CreditHeatmapCell {
            row: 0,
            col: 0,
            bps: Some(f64::NAN),
            count: 2,
        };
        assert!(!is_cell_populated(&nan_cell));

        let inf_cell = CreditHeatmapCell {
            row: 0,
            col: 0,
            bps: Some(f64::INFINITY),
            count: 1,
        };
        assert!(!is_cell_populated(&inf_cell));
    }

    #[test]
    fn effective_threshold_falls_back_on_missing_or_invalid_values() {
        assert_eq!(effective_threshold(None), DEFAULT_BPS_THRESHOLD);
        assert_eq!(effective_threshold(Some(0.0)), DEFAULT_BPS_THRESHOLD);
        assert_eq!(effective_threshold(Some(-3.0)), DEFAULT_BPS_THRESHOLD);
        assert_eq!(effective_threshold(Some(f64::NAN)), DEFAULT_BPS_THRESHOLD);
        assert_eq!(effective_threshold(Some(10.0)), 10.0);
    }

    #[test]
    fn band_classes_are_distinct_for_all_five_bands_under_both_conventions() {
        for convention in [PriceConvention::GreenUp, PriceConvention::RedUp] {
            let pairs: Vec<_> = ALL_BPS_BANDS
                .into_iter()
                .map(|b| band_classes(Some(b), convention))
                .collect();
            for (i, &(surface_a, _)) in pairs.iter().enumerate() {
                for (j, &(surface_b, _)) in pairs.iter().enumerate().skip(i + 1) {
                    assert_ne!(
                        surface_a, surface_b,
                        "bands {:?} and {:?} must have distinct surfaces under {convention:?}",
                        ALL_BPS_BANDS[i], ALL_BPS_BANDS[j]
                    );
                }
            }
            // Empty cells have a dimmed placeholder surface distinct from every populated band.
            let empty = band_classes(None, convention);
            assert!(pairs.iter().all(|p| p.0 != empty.0));
        }

        // Tightening and severe widening swap cleanly under GreenUp vs RedUp.
        assert_eq!(
            band_classes(Some(BpsBand::DeepTight), PriceConvention::GreenUp),
            ("bg-price-up/20", "text-price-up")
        );
        assert_eq!(
            band_classes(Some(BpsBand::DeepTight), PriceConvention::RedUp),
            ("bg-price-down/20", "text-price-down")
        );
        assert_eq!(
            band_classes(Some(BpsBand::DeepWide), PriceConvention::GreenUp),
            ("bg-price-down/20", "text-price-down")
        );
        assert_eq!(
            band_classes(Some(BpsBand::DeepWide), PriceConvention::RedUp),
            ("bg-price-up/20", "text-price-up")
        );
    }

    #[test]
    fn legend_labels_cover_all_five_bands_across_locales() {
        for locale in [Locale::En, Locale::ZhHans, Locale::ZhHant, Locale::ZhHk] {
            let w = bond_labels(locale);
            let t = threshold_text(5.0, locale);
            assert_eq!(t, "5");
            for band in ALL_BPS_BANDS {
                let text = band_legend_label(band, &t, w);
                assert!(!text.is_empty());
            }
        }
        assert_eq!(threshold_text(2.5, Locale::En), "2.5");
    }
}
