//! `<Heatmap rows={…} columns={…} values={…} />`: a matrix read by color, such as return correlation between assets
//! or funding rate by asset and venue. The math is [`crate::core::layout::heatmap`]; this view paints it.
//!
//! A diverging scale (the default) shades values below its center in `heat-low` and above it in `heat-high`; a
//! sequential scale shades in `heat-low` alone. Both are data colors read from the app's tokens, kept apart from the
//! `chart-*` series colors so a palette can pick fills that would be too pale for a line: an interactive color such as
//! `primary` does not belong on a chart, and neither do the price colors, since a cell is not a rise or a fall. A theme
//! without them gets a notice that names them in place of the grid. Each fill is the token blended over the `card` surface in steps, so the legend's swatches are exactly the
//! cells' colors, and each cell's text is black or white, whichever contrasts more with its fill, in light and dark
//! alike. The value stays printed in every cell, so color is never the only cue.
//!
//! Row labels and cells are as wide as their widest text, and the cells share the width left, up to 72pt each. A container
//! too narrow for that scrolls the grid sideways under fixed row labels, with its trailing edge faded, rather than
//! squeezing the cells.

use nsh_core::prelude::*;

use crate::base::{Locale, widest};
use crate::cards::labels::labels;
use crate::cards::spec::{MetricKind, Unit};
use crate::core::format::{Figure, Measure, NO_VALUE, format_figure};
use crate::core::layout::heatmap::{
    HeatGrid, HeatInk, HeatScale, HeatShade, HeatSide, Rgb, RowExtremes, blend, ink_on,
    row_extremes, row_spread,
};

/// The token a diverging scale shades values below its center with, and a sequential scale every value.
const LOW_TOKEN: &str = "heat-low";
/// The token a diverging scale shades values above its center with.
const HIGH_TOKEN: &str = "heat-high";
/// The surface the fills are blended over.
const SURFACE_TOKEN: &str = "card";

/// How values map to color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HeatScaleKind {
    /// Two hues away from a center (`center`, 0 by default): correlation, funding, returns.
    #[default]
    Diverging,
    /// One hue from the least value to the greatest: volume, open interest.
    Sequential,
}

/// The props of [`Heatmap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HeatmapProps {
    /// The row labels, top to bottom.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// The column labels, left to right.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// One row of values per row label, one value per column label; a missing value is null and shows blank.
    #[prop(default)]
    pub values: Prop<Vec<Vec<Option<f64>>>>,
    /// What the values measure, which decides how they are written (an amount by default).
    #[prop(default)]
    pub kind: Prop<MetricKind>,
    /// The scale of an amount (one by default).
    #[prop(default)]
    pub unit: Prop<Unit>,
    /// Diverging (default) or sequential.
    #[prop(default)]
    pub scale: Prop<HeatScaleKind>,
    /// The neutral value of a diverging scale (0 by default).
    pub center: Prop<Option<f64>>,
    /// The distance from `center` that takes the strongest shade, such as a correlation's 1; by default the farthest
    /// value's distance. Values beyond it take the strongest shade.
    pub extent: Prop<Option<f64>>,
    /// Whether each row rings its greatest value (solid) and its least (dashed); default false. Every tied cell is
    /// ringed, and a row of equal values has none.
    #[prop(default)]
    pub extremes: Prop<bool>,
    /// The heading of a trailing column with each row's spread, its greatest minus its least value, written as a
    /// difference (percentage points for a percent); no such column by default.
    pub spread_label: Prop<Option<SharedString>>,
    /// The language the values are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// What screen readers say of the heatmap as one element; without it, each cell is read on its own.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The widest a row label gets while the cells can use the room, in points; a longer one takes only what they leave,
/// and is cut short past that.
const ROW_LABEL_WIDTH: f32 = 96.0;
/// The widest the spread column gets, in points: a difference in points carries its unit word (`0.0038 个百分点`).
const SPREAD_WIDTH: f32 = 112.0;
/// The narrowest a cell gets, in points.
const MIN_CELL_WIDTH: f32 = 36.0;
/// The widest a cell gets when there is room, in points; a cell whose text needs more takes what it needs.
const MAX_CELL_WIDTH: f32 = 72.0;
/// The fonts the text is measured in: `text-xs` for values, `text-xs font-medium` for labels. The app's font may
/// differ, so each inset below adds 2pt of slack.
const VALUE_FONT: &str = "12px sans-serif";
const LABEL_FONT: &str = "500 12px sans-serif";
/// What a row label adds to its text: `pr-2` and slack.
const ROW_LABEL_INSET: f32 = 10.0;
/// What a cell adds to its value: an extreme's 2pt ring on both sides, 2pt clear of it on both sides and slack.
const CELL_INSET: f32 = 10.0;
/// What a column header adds to its text: `px-0.5` and slack.
const HEADER_INSET: f32 = 6.0;
/// What the spread column adds to its text: `px-1` and slack.
const SPREAD_INSET: f32 = 10.0;
/// The width of the fade over the trailing edge of a grid that scrolls.
const EDGE_FADE_WIDTH: f32 = 24.0;
/// A row's height, in points.
const ROW_HEIGHT: f32 = 32.0;
/// The column header's height, in points.
const HEADER_HEIGHT: f32 = 24.0;

fn rgb(c: Hsla) -> Rgb {
    let c = c.to_rgb();
    [f64::from(c.r), f64::from(c.g), f64::from(c.b)]
}

#[allow(clippy::cast_possible_truncation)]
fn hsla(c: Rgb) -> Hsla {
    Rgba {
        r: c[0] as f32,
        g: c[1] as f32,
        b: c[2] as f32,
        a: 1.0,
    }
    .into()
}

fn ink(ink: HeatInk) -> Hsla {
    match ink {
        HeatInk::Dark => hsla([0.0; 3]),
        HeatInk::Light => hsla([1.0; 3]),
    }
}

/// The colors the shades are made of, from the app's tokens.
#[derive(Clone, Copy)]
struct Palette {
    low: AdaptiveColor,
    high: AdaptiveColor,
    surface: AdaptiveColor,
}

impl Palette {
    /// The scale's colors, or the names of the tokens the app's theme lacks.
    fn read(kind: HeatScaleKind) -> Result<Self, Vec<&'static str>> {
        let t = tokens();
        let high_token = match kind {
            HeatScaleKind::Diverging => HIGH_TOKEN,
            HeatScaleKind::Sequential => LOW_TOKEN,
        };
        match (
            t.color(LOW_TOKEN),
            t.color(high_token),
            t.color(SURFACE_TOKEN),
        ) {
            (Some(low), Some(high), Some(surface)) => Ok(Self { low, high, surface }),
            (low, high, surface) => {
                let mut missing = Vec::new();
                for (token, found) in [
                    (LOW_TOKEN, low),
                    (high_token, high),
                    (SURFACE_TOKEN, surface),
                ] {
                    if found.is_none() && !missing.contains(&token) {
                        missing.push(token);
                    }
                }
                Err(missing)
            }
        }
    }

    /// A shade's opaque fill and the ink on it, per appearance; `None` for level 0, which has no fill and keeps the
    /// foreground color.
    fn paint(self, shade: HeatShade) -> Option<(AdaptiveColor, AdaptiveColor)> {
        if shade.level == 0 {
            return None;
        }
        let hue = match shade.side {
            HeatSide::Low => self.low,
            HeatSide::High => self.high,
        };
        let surface = self.surface;
        let alpha = shade.alpha();
        let one = |hue: Hsla, surface: Hsla| {
            let fill = blend(rgb(hue), rgb(surface), alpha);
            (hsla(fill), ink(ink_on(fill)))
        };
        let (light_fill, light_ink) = one(hue.light, surface.light);
        let (dark_fill, dark_ink) = one(hue.dark, surface.dark);
        Some((
            AdaptiveColor::new(light_fill, dark_fill),
            AdaptiveColor::new(light_ink, dark_ink),
        ))
    }
}

fn cls(classes: &'static str) -> Option<SharedString> {
    Some(classes.into())
}

/// The ring of a cell that holds its row's greatest or least value.
fn ring(extremes: &RowExtremes, column: usize) -> &'static str {
    if extremes.max.contains(&column) {
        "border-2 border-foreground"
    } else if extremes.min.contains(&column) {
        "border-2 border-dashed border-foreground"
    } else {
        "border-2 border-transparent"
    }
}

/// One cell, ready to lay out at any width.
struct Cell {
    shown: String,
    said: String,
    painted: Option<(AdaptiveColor, AdaptiveColor)>,
    ring: &'static str,
}

/// A fixed-size box holding one line of text.
fn slot(width: f32, height: f32, class: &'static str) -> View {
    view()
        .w(px(width))
        .h(px(height))
        .flex_row()
        .items_center()
        .app_class(cls(class))
}

/// The scale's legend: its swatches, with the values its ends (and a diverging scale's center) stand for under them.
fn legend(scale: &HeatScale, palette: Palette, write: impl Fn(f64) -> String) -> View {
    let swatches = scale
        .legend()
        .into_iter()
        .map(|shade| {
            let swatch = view().w(px(20.0)).h(px(10.0));
            match palette.paint(shade) {
                Some((fill, _)) => swatch.bg(fill).app_class(cls("rounded-sm")),
                None => swatch.app_class(cls("rounded-sm border border-border")),
            }
        })
        .collect::<Vec<_>>();
    let ends = scale
        .legend_values()
        .into_iter()
        .map(|v| {
            text(write(v))
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground tabular-nums"))
        })
        .collect::<Vec<_>>();
    view()
        .app_class(cls("self-start gap-1"))
        .child(view().flex_row().gap_x(px(2.0)).children(swatches))
        .child(
            view()
                .app_class(cls("flex-row justify-between gap-2"))
                .children(ends),
        )
}

/// How a [`HeatGrid`] is painted: what its values measure, its scale and its optional extras.
pub(crate) struct HeatLook {
    /// How cells and the legend are written; the spread column uses its [`Measure::difference`].
    pub measure: Measure,
    pub scale: HeatScaleKind,
    /// The neutral value of a diverging scale.
    pub center: f64,
    pub extent: Option<f64>,
    pub extremes: bool,
    pub spread_label: Option<SharedString>,
    pub locale: Locale,
    /// What screen readers say of the heatmap as one element; without it, each cell is read on its own.
    pub summary: Option<SharedString>,
}

/// The heatmap of `grid`: row labels, the scrolling cells under their column headers, and the scale's legend.
pub(crate) fn heat_view(grid: &HeatGrid, look: HeatLook) -> View {
    let HeatLook {
        measure,
        scale: kind,
        center,
        extent,
        extremes: show_extremes,
        spread_label,
        locale,
        summary,
    } = look;
    let format_locale = locale.format();
    let write = move |v: Option<f64>| format_figure(Figure::new(measure, v), format_locale);
    let spread_measure = measure.difference();
    let write_spread =
        move |v: Option<f64>| format_figure(Figure::new(spread_measure, v), format_locale);
    let scale = match kind {
        HeatScaleKind::Diverging => HeatScale::diverging(grid, center, extent),
        HeatScaleKind::Sequential => HeatScale::sequential(grid),
    }
    .ok();
    let palette = match Palette::read(kind) {
        Ok(palette) => palette,
        Err(missing) => {
            return view().child(
                text(format!(
                    "Heatmap needs the theme tokens {}",
                    missing.join(", ")
                ))
                .app_class(cls("text-xs text-destructive")),
            );
        }
    };
    let words = labels(locale);
    let spoken = |shown: &str| {
        locale
            .spoken(shown)
            .map_or_else(|| shown.to_owned(), |s| s.to_string())
    };

    // Every cell's text, fill and ring, settled once; only the widths follow the container.
    let cells: Vec<Vec<Cell>> = grid
        .values()
        .iter()
        .enumerate()
        .map(|(r, row)| {
            let extremes = if show_extremes {
                row_extremes(row)
            } else {
                RowExtremes::default()
            };
            let row_label = &grid.rows()[r];
            row.iter()
                .enumerate()
                .map(|(c, &value)| {
                    let shown = write(value);
                    let said = format!(
                        "{}: {}",
                        (words.at)(row_label, &grid.columns()[c]),
                        spoken(&shown)
                    );
                    Cell {
                        painted: value
                            .zip(scale.as_ref())
                            .and_then(|(v, s)| palette.paint(s.shade(v))),
                        ring: ring(&extremes, c),
                        shown,
                        said,
                    }
                })
                .collect()
        })
        .collect();
    let spreads: Option<(SharedString, Vec<(String, String)>)> = spread_label.map(|heading| {
        let rows = grid
            .values()
            .iter()
            .zip(grid.rows())
            .map(|(row, row_label)| {
                let shown = write_spread(row_spread(row));
                let said = format!("{}: {}", (words.at)(row_label, &heading), spoken(&shown));
                (shown, said)
            })
            .collect();
        (heading, rows)
    });

    let label_width = widest(LABEL_FONT, grid.rows().iter().map(String::as_str)) + ROW_LABEL_INSET;
    let cell_min = (widest(VALUE_FONT, cells.iter().flatten().map(|c| c.shown.as_str()))
        + CELL_INSET)
        .max(widest(LABEL_FONT, grid.columns().iter().map(String::as_str)) + HEADER_INSET)
        .max(MIN_CELL_WIDTH);
    let spread_width = spreads.as_ref().map_or(0.0, |(heading, rows)| {
        (widest(LABEL_FONT, rows.iter().map(|(shown, _)| shown.as_str()))
            .max(widest(LABEL_FONT, [heading.as_ref()]))
            + SPREAD_INSET)
            .min(SPREAD_WIDTH)
    });

    let columns = grid.columns().to_vec();
    let labels = grid.rows().to_vec();
    let width = signal(0.0_f32);
    let body = dynamic(move || {
        let width = width.get();
        #[allow(clippy::cast_precision_loss)]
        let full_cells = MAX_CELL_WIDTH.max(cell_min) * columns.len() as f32 + spread_width;
        let row_width = label_width.min(ROW_LABEL_WIDTH.max(width - full_cells));
        let available = width - row_width;
        let row_labels = view()
            .w(px(row_width))
            .flex_shrink_0()
            .child(view().h(px(HEADER_HEIGHT)))
            .children(
                labels
                    .iter()
                    .map(|label| {
                        slot(row_width, ROW_HEIGHT, "pr-2").child(
                            text(label.clone()).number_of_lines(1).app_class(cls(
                                "min-w-0 shrink text-xs font-medium text-muted-foreground",
                            )),
                        )
                    })
                    .collect::<Vec<_>>(),
            );
        // Cells share the width they are given up to `MAX_CELL_WIDTH`, never narrower than their widest text: a
        // container too narrow for that scrolls sideways, its trailing edge faded to say so.
        let cell_width = if columns.is_empty() || available <= 0.0 {
            cell_min
        } else {
            #[allow(clippy::cast_precision_loss)]
            let share = (available - spread_width) / columns.len() as f32;
            share.clamp(cell_min, MAX_CELL_WIDTH.max(cell_min))
        };
        #[allow(clippy::cast_precision_loss)]
        let content = cell_width * columns.len() as f32 + spread_width;
        let overflows = available > 0.0 && content > available + 0.5;

        let header = view()
            .flex_row()
            .h(px(HEADER_HEIGHT))
            .children(
                columns
                    .iter()
                    .map(|label| {
                        slot(cell_width, HEADER_HEIGHT, "justify-center px-0.5").child(
                            text(label.clone())
                                .number_of_lines(1)
                                .app_class(cls("text-xs font-medium text-muted-foreground")),
                        )
                    })
                    .collect::<Vec<_>>(),
            )
            .children(spreads.as_ref().map(|(heading, _)| {
                slot(spread_width, HEADER_HEIGHT, "justify-end px-1").child(
                    text(heading.clone())
                        .number_of_lines(1)
                        .app_class(cls("text-xs font-medium text-muted-foreground")),
                )
            }));
        let rows = cells
            .iter()
            .enumerate()
            .map(|(r, row)| {
                let cells = row
                    .iter()
                    .map(|c| {
                        let cell = view()
                            .w(px(cell_width))
                            .h(px(ROW_HEIGHT))
                            .flex_row()
                            .items_center()
                            .justify_center()
                            .app_class(cls(c.ring));
                        let label = text(c.shown.clone())
                            .number_of_lines(1)
                            .label(c.said.clone());
                        let label = if c.shown == NO_VALUE {
                            crate::base::missing_value(label, locale.no_value())
                        } else {
                            label
                        };
                        match c.painted {
                            Some((fill, on)) => cell
                                .bg(fill)
                                .child(label.text_color(on).app_class(cls("text-xs tabular-nums"))),
                            None => cell.child(
                                label.app_class(cls("text-xs tabular-nums text-foreground")),
                            ),
                        }
                    })
                    .collect::<Vec<_>>();
                let spread = spreads.as_ref().map(|(_, rows)| {
                    let (shown, said) = &rows[r];
                    slot(spread_width, ROW_HEIGHT, "justify-end px-1").child(
                        text(shown.clone())
                            .number_of_lines(1)
                            .label(said.clone())
                            .app_class(cls("text-xs font-medium tabular-nums text-foreground")),
                    )
                });
                view().flex_row().children(cells).children(spread)
            })
            .collect::<Vec<_>>();
        let grid_view = view()
            .flex_1()
            .relative()
            .child(
                scroll()
                    .horizontal()
                    .child(view().child(header).children(rows)),
            )
            .children(overflows.then(|| {
                view()
                    .absolute()
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .right(px(0.0))
                    .w(px(EDGE_FADE_WIDTH))
                    .pointer_events(PointerEvents::None)
                    .app_class(cls("bg-gradient-to-l from-card to-transparent"))
            }));
        view().flex_row().child(row_labels).child(grid_view)
    });

    // Grouped into one element only when the app names it; otherwise each cell keeps its own spoken label.
    view()
        .app_class(cls("gap-2"))
        .accessible(summary.is_some())
        .label(summary.unwrap_or_default())
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .child(body)
        .children(scale.map(|s| legend(&s, palette, |v| write(Some(v)))))
}

/// A matrix of values, each cell shaded by its value and printed in it.
#[component]
pub fn Heatmap(props: HeatmapProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let grid = props.rows.with(|rows| {
            props.columns.with(|columns| {
                HeatGrid::new(
                    rows.iter().map(ToString::to_string).collect(),
                    columns.iter().map(ToString::to_string).collect(),
                    props.values.get(),
                )
            })
        });
        let Ok(grid) = grid else {
            return view();
        };
        heat_view(
            &grid,
            HeatLook {
                measure: props.kind.get().measure(props.unit.get()),
                scale: props.scale.get(),
                center: props.center.get().unwrap_or(0.0),
                extent: props.extent.get(),
                extremes: props.extremes.get(),
                spread_label: props.spread_label.get(),
                locale: props.locale.get(),
                summary: props.accessibility_label.get(),
            },
        )
    })
}
