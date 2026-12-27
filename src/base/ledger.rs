//! `<LedgerTable>` and `<LedgerFigures>`: tables and headline figures set for reading, straight on the page with no box
//! around them. They take written text, not numbers, so an app can use them for content that no data tool verified:
//! nothing here formats, colors or computes a figure.

use nsh_core::prelude::*;

use super::card::cls;
use super::{Locale, missing_value};
use crate::core::format::NO_VALUE;
use crate::core::layout::{LedgerWidth, figures_per_line, ledger_widths};

/// The cell text's size in points: [`ledger_widths`] measures in em of it.
const CELL_PT: f32 = 14.0;
/// The room between two columns.
const GAP: f32 = 20.0;
/// The room at each end of a row, inside its band.
const EDGE: f32 = 12.0;

/// Which edge a [`LedgerColumn`]'s cells line up on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LedgerAlign {
    /// Text: the start.
    #[default]
    Start,
    /// Figures: the end, in tabular digits.
    End,
}

/// One column of a [`LedgerTable`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct LedgerColumn {
    /// The header; a ledger whose every header is blank draws no header row.
    pub label: SharedString,
    /// Text by default.
    #[prop(skip_none)]
    pub align: Option<LedgerAlign>,
}

/// One headline figure of [`LedgerFigures`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct LedgerFigure {
    /// What the figure is of.
    pub label: SharedString,
    /// The figure as written, with its sign and unit; blank for a missing one.
    pub value: SharedString,
    /// A quieter line under it: its change, and what the change compares with.
    #[prop(skip_none)]
    pub note: Option<SharedString>,
}

/// The props of [`LedgerTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LedgerTableProps {
    /// The columns, in order.
    pub columns: Prop<Vec<LedgerColumn>>,
    /// Each row's cells in column order, as written; a blank or absent cell is a missing value.
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// What screen readers call the table.
    pub label: Prop<Option<SharedString>>,
    /// The language screen readers hear a missing value in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// The props of [`LedgerFigures`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LedgerFiguresProps {
    /// The figures, in order.
    pub items: Prop<Vec<LedgerFigure>>,
    /// The language screen readers hear a missing value in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// `content` as a value in `classes`, marked as missing when it is blank.
fn value(content: &str, classes: String, locale: Locale) -> Text {
    let shown = content.trim();
    let cell = text(SharedString::from(shown.to_owned())).app_class(Some(classes.into()));
    if shown == NO_VALUE {
        missing_value(cell, locale.no_value()).label(locale.no_value())
    } else {
        cell
    }
}

/// The band behind every other row, as on ledger paper: the eye keeps its line across a wide or wrapped row.
fn band(index: usize, classes: &str) -> Option<SharedString> {
    let band = if index.is_multiple_of(2) {
        ""
    } else {
        " rounded-md bg-muted/60"
    };
    Some(format!("{classes}{band}").into())
}

const CELL: &str = "text-sm leading-[21px] text-foreground";

/// One ledger as its table: a quiet header over a rule, then its rows.
fn table(
    columns: &[LedgerColumn],
    rows: &[Vec<SharedString>],
    widths: &[LedgerWidth],
    locale: Locale,
) -> Vec<View> {
    let slot = |at: usize, content: Text| {
        view()
            .basis(px(widths[at].floor as f32 * CELL_PT))
            .flex_grow(widths[at].share as f32)
            .min_w(px(0.0))
            .child(content)
    };
    let align = |at: usize| {
        if columns[at].align == Some(LedgerAlign::End) && !widths[at].prose {
            "text-right tabular-nums"
        } else {
            "text-left tabular-nums"
        }
    };
    let header = columns.iter().any(|c| !c.label.trim().is_empty()).then(|| {
        view()
            .role(AccessibilityRole::Row)
            .app_class(cls("flex-row items-end border-b border-border pb-2"))
            .px(px(EDGE))
            .gap(px(GAP))
            .children(
                columns
                    .iter()
                    .enumerate()
                    .map(|(at, column)| {
                        let ink =
                            format!("text-xs font-medium text-muted-foreground {}", align(at));
                        slot(at, text(column.label.clone()).app_class(Some(ink.into())))
                            .role(AccessibilityRole::ColumnHeader)
                    })
                    .collect::<Vec<_>>(),
            )
    });
    let body = rows.iter().enumerate().map(|(index, row)| {
        view()
            .role(AccessibilityRole::Row)
            .app_class(band(index, "flex-row items-start py-2.5"))
            .px(px(EDGE))
            .gap(px(GAP))
            .children(
                (0..columns.len())
                    .map(|at| {
                        let weight = if at == 0 { "font-medium" } else { "" };
                        let content = row.get(at).map_or("", |cell| cell.as_str());
                        slot(
                            at,
                            value(content, format!("{CELL} {weight} {}", align(at)), locale),
                        )
                        .role(AccessibilityRole::Cell)
                    })
                    .collect::<Vec<_>>(),
            )
    });
    header.into_iter().chain(body).collect()
}

/// The same ledger where its columns do not fit: each row is an entry named by its first cell, and every other cell a
/// line of its column's label and its value.
fn entries(columns: &[LedgerColumn], rows: &[Vec<SharedString>], locale: Locale) -> Vec<View> {
    let content = |row: &[SharedString], at: usize| row.get(at).cloned().unwrap_or_default();
    rows.iter()
        .enumerate()
        .map(|(index, row)| {
            let lines = (1..columns.len()).map(|at| {
                view()
                    .role(AccessibilityRole::Cell)
                    .app_class(cls("flex-row items-start gap-4"))
                    .child(text(columns[at].label.clone()).app_class(cls(
                        "w-24 shrink-0 text-xs leading-[21px] text-muted-foreground",
                    )))
                    .child(view().app_class(cls("min-w-0 flex-1")).child(value(
                        &content(row, at),
                        format!("{CELL} tabular-nums"),
                        locale,
                    )))
            });
            view()
                .role(AccessibilityRole::Row)
                .app_class(band(index, "gap-1 py-3"))
                .px(px(EDGE))
                .child(view().role(AccessibilityRole::Cell).child(value(
                    &content(row, 0),
                    format!("{CELL} font-semibold"),
                    locale,
                )))
                .children(lines.collect::<Vec<_>>())
        })
        .collect()
}

/// A table of written text. Columns share the width by what they hold, long text wraps, figures line up on their last
/// digit, and a band behind every other row keeps the reader's place. It never scrolls sideways: where the columns do
/// not fit, each row becomes an entry with its cells under one another.
#[component]
pub fn LedgerTable(props: LedgerTableProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let width = signal(0.0_f32);
    let widths = computed(move || {
        props.columns.with(|columns| {
            props.rows.with(|rows| {
                ledger_widths(columns.iter().enumerate().map(|(at, column)| {
                    let cells = rows.iter().filter_map(move |row| row.get(at));
                    (
                        column.align == Some(LedgerAlign::End),
                        std::iter::once(&column.label)
                            .chain(cells)
                            .map(|text| text.as_str().trim()),
                    )
                }))
            })
        })
    });
    let fits = computed(move || {
        let floor = widths.with(|widths| {
            widths.iter().map(|w| w.floor as f32 * CELL_PT).sum::<f32>()
                + GAP * widths.len().saturating_sub(1) as f32
                + 2.0 * EDGE
        });
        let width = width.get();
        width <= 0.0 || floor <= width
    });
    view()
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .child(dynamic(move || {
            let locale = props.locale.get();
            let label = props.label.get().unwrap_or_default();
            let fits = fits.get();
            let content = props.columns.with(|columns| {
                props.rows.with(|rows| {
                    if fits {
                        widths.with(|widths| table(columns, rows, widths, locale))
                    } else {
                        entries(columns, rows, locale)
                    }
                })
            });
            view()
                .role(AccessibilityRole::Table)
                .label(label)
                .children(content)
        }))
}

/// Headline figures side by side, a hairline before each, on as many lines as they need.
#[component]
pub fn LedgerFigures(props: LedgerFiguresProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let width = signal(0.0_f32);
    let per_line = computed(move || {
        let count = props.items.with(Vec::len);
        // Before the first layout there is no width: draw the wide form, which is the usual one.
        match width.get() {
            width if width > 0.0 => figures_per_line(count, width),
            _ => count.max(1),
        }
    });
    view()
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .child(dynamic(move || {
            let locale = props.locale.get();
            let per_line = per_line.get();
            props.items.with(|items| {
                let figure = |item: &LedgerFigure| {
                    let note = item.note.clone().filter(|note| !note.trim().is_empty());
                    view()
                        .app_class(cls("flex-1 basis-0 gap-1 border-l border-border px-3"))
                        .child(
                            text(item.label.clone())
                                .app_class(cls("text-xs text-muted-foreground")),
                        )
                        .child(value(
                            &item.value,
                            "text-2xl font-semibold text-foreground tabular-nums".into(),
                            locale,
                        ))
                        .children(note.map(|note| {
                            text(note).app_class(cls("text-xs text-muted-foreground tabular-nums"))
                        }))
                };
                view().app_class(cls("gap-4")).children(
                    items
                        .chunks(per_line)
                        .map(|line| {
                            // Empty cells keep a short last line on the columns of the lines above it.
                            let rest = (line.len()..per_line)
                                .map(|_| view().app_class(cls("flex-1 basis-0")));
                            view()
                                .app_class(cls("flex-row"))
                                .children(line.iter().map(figure).chain(rest).collect::<Vec<_>>())
                        })
                        .collect::<Vec<_>>(),
                )
            })
        }))
}
