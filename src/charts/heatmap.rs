//! `<Heatmap rows={…} columns={…} values={…} />`: a matrix read by color, such as return correlation between assets
//! or funding rate by asset and venue. The math is [`crate::core::layout::heatmap`]; this view paints it.
//!
//! A diverging scale (the default) shades values below its center in `chart-3` and above it in `chart-4`; a
//! sequential scale shades in `chart-3` alone. Both are data colors read from the app's tokens: an interactive color
//! such as `primary` does not belong on a chart, and neither do the price colors, since a cell is not a rise or a
//! fall. Each fill is the token blended over the `card` surface in steps, so the legend's swatches are exactly the
//! cells' colors, and each cell's text is black or white, whichever contrasts more with its fill, in light and dark
//! alike. The value stays printed in every cell, so color is never the only cue.
//!
//! A narrow container scrolls the grid sideways under fixed row labels rather than squeezing the cells.

use nsh_core::prelude::*;

use crate::base::Locale;
use crate::cards::labels::labels;
use crate::cards::spec::{MetricKind, Unit};
use crate::core::format::{Figure, Measure, format_figure};
use crate::core::layout::heatmap::{
    HeatGrid, HeatInk, HeatScale, HeatShade, HeatSide, Rgb, RowExtremes, blend, ink_on,
    row_extremes, row_spread,
};

/// The token a diverging scale shades values below its center with, and a sequential scale every value.
const LOW_TOKEN: &str = "chart-3";
/// The token a diverging scale shades values above its center with.
const HIGH_TOKEN: &str = "chart-4";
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

/// A row label's width, in points.
const ROW_LABEL_WIDTH: f32 = 96.0;
/// A cell's width, in points: fixed, so a narrow container scrolls instead of squeezing. Fits a signed rate at four
/// places (`+0.0100%`) inside an extreme's ring.
const CELL_WIDTH: f32 = 72.0;
/// The spread column's width, in points: a difference in points carries its unit word (`0.0038 个百分点`).
const SPREAD_WIDTH: f32 = 112.0;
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
    low: Option<AdaptiveColor>,
    high: Option<AdaptiveColor>,
    surface: Option<AdaptiveColor>,
}

impl Palette {
    fn read(kind: HeatScaleKind) -> Self {
        let t = tokens();
        Self {
            low: t.color(LOW_TOKEN),
            high: t.color(match kind {
                HeatScaleKind::Diverging => HIGH_TOKEN,
                HeatScaleKind::Sequential => LOW_TOKEN,
            }),
            surface: t.color(SURFACE_TOKEN),
        }
    }

    /// A shade's opaque fill and the ink on it, per appearance; `None` for no fill (level 0, or a token the app does
    /// not define), where the text keeps the foreground color.
    fn paint(self, shade: HeatShade) -> Option<(AdaptiveColor, AdaptiveColor)> {
        if shade.level == 0 {
            return None;
        }
        let hue = match shade.side {
            HeatSide::Low => self.low,
            HeatSide::High => self.high,
        }?;
        let surface = self.surface?;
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
    let palette = Palette::read(kind);
    let words = labels(locale);
    let spoken = |shown: &str| {
        locale
            .spoken(shown)
            .map_or_else(|| shown.to_owned(), |s| s.to_string())
    };

    let row_labels = view()
        .w(px(ROW_LABEL_WIDTH))
        .child(view().h(px(HEADER_HEIGHT)))
        .children(
            grid.rows()
                .iter()
                .map(|label| {
                    slot(ROW_LABEL_WIDTH, ROW_HEIGHT, "pr-2").child(
                        text(label.clone())
                            .number_of_lines(1)
                            .app_class(cls("text-xs font-medium text-muted-foreground")),
                    )
                })
                .collect::<Vec<_>>(),
        );

    let header = view()
        .flex_row()
        .h(px(HEADER_HEIGHT))
        .children(
            grid.columns()
                .iter()
                .map(|label| {
                    slot(CELL_WIDTH, HEADER_HEIGHT, "justify-center px-1").child(
                        text(label.clone())
                            .number_of_lines(1)
                            .app_class(cls("text-xs font-medium text-muted-foreground")),
                    )
                })
                .collect::<Vec<_>>(),
        )
        .children(spread_label.clone().map(|label| {
            slot(SPREAD_WIDTH, HEADER_HEIGHT, "justify-end px-1").child(
                text(label)
                    .number_of_lines(1)
                    .app_class(cls("text-xs font-medium text-muted-foreground")),
            )
        }));

    let rows = grid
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
            let cells = row
                .iter()
                .enumerate()
                .map(|(c, &value)| {
                    let shown = write(value);
                    let said = format!(
                        "{}: {}",
                        (words.at)(row_label, &grid.columns()[c]),
                        spoken(&shown)
                    );
                    let painted = value
                        .zip(scale.as_ref())
                        .and_then(|(v, s)| palette.paint(s.shade(v)));
                    let cell = view()
                        .w(px(CELL_WIDTH))
                        .h(px(ROW_HEIGHT))
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .app_class(cls(ring(&extremes, c)));
                    let label = text(shown).number_of_lines(1).label(said);
                    match painted {
                        Some((fill, on)) => cell
                            .bg(fill)
                            .child(label.text_color(on).app_class(cls("text-xs tabular-nums"))),
                        None => {
                            cell.child(label.app_class(cls("text-xs tabular-nums text-foreground")))
                        }
                    }
                })
                .collect::<Vec<_>>();
            let spread = spread_label.as_ref().map(|heading| {
                let shown = write_spread(row_spread(row));
                let said = format!("{}: {}", (words.at)(row_label, heading), spoken(&shown));
                slot(SPREAD_WIDTH, ROW_HEIGHT, "justify-end px-1").child(
                    text(shown)
                        .number_of_lines(1)
                        .label(said)
                        .app_class(cls("text-xs font-medium tabular-nums text-foreground")),
                )
            });
            view().flex_row().children(cells).children(spread)
        })
        .collect::<Vec<_>>();

    let body = view().flex_row().child(row_labels).child(
        scroll()
            .horizontal()
            .flex_1()
            .child(view().child(header).children(rows)),
    );
    // Grouped into one element only when the app names it; otherwise each cell keeps its own spoken label.
    view()
        .app_class(cls("gap-2"))
        .accessible(summary.is_some())
        .label(summary.unwrap_or_default())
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
