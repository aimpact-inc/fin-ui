//! A plain data table: a muted header over thin row rules, figures right-aligned in tabular digits.

use nsh_core::prelude::*;

use super::card::cls;
use super::cue::info_cue;
use super::missing::missing_value;
use crate::core::format::NO_VALUE;

/// How a column's cells line up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    /// Text: the start.
    #[default]
    Start,
    /// Figures: the end, so digits line up.
    End,
}

/// A column: its header, alignment, and its share of the width (`grow`, 1 by default; a label column often 2).
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub label: SharedString,
    pub align: Align,
    pub grow: f32,
}

impl Column {
    /// A text column.
    pub fn text(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            align: Align::Start,
            grow: 1.0,
        }
    }

    /// A figure column.
    pub fn figure(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            align: Align::End,
            grow: 1.0,
        }
    }

    /// The column with another share of the width.
    #[must_use]
    pub fn grow(mut self, grow: f32) -> Self {
        self.grow = grow;
        self
    }
}

/// A cell: its text, an extra text class (a move's color, `font-semibold`), and what a screen reader says when the
/// text alone would not do (a blank value).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cell {
    pub text: SharedString,
    pub class: Option<SharedString>,
    pub label: Option<SharedString>,
    /// A quieter second line under the text (the date an older figure is as of).
    pub note: Option<SharedString>,
    /// The second line's color class, muted when none (a move's color for a return under its amount).
    pub note_class: Option<SharedString>,
    /// Why a blank figure is blank, shown as an [`info_cue`] beside it.
    pub cue: Option<SharedString>,
}

impl Cell {
    /// A cell reading `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    /// The cell with an extra class.
    #[must_use]
    pub fn class(mut self, class: impl Into<SharedString>) -> Self {
        self.class = Some(class.into());
        self
    }

    /// The cell with a quieter second line.
    #[must_use]
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// The cell's second line in `class` instead of muted.
    #[must_use]
    pub fn note_class(mut self, class: impl Into<SharedString>) -> Self {
        self.note_class = Some(class.into());
        self
    }

    /// The cell with an info cue saying why its blank figure is blank.
    #[must_use]
    pub fn cue(mut self, reason: impl Into<SharedString>) -> Self {
        self.cue = Some(reason.into());
        self
    }

    /// The cell with a spoken label.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

fn line(columns: &[Column], cells: impl Iterator<Item = Cell>, header: bool) -> View {
    let row = if header {
        "flex-row items-center gap-3 border-b border-border pb-1.5"
    } else {
        "flex-row items-center gap-3 border-b border-border py-1.5"
    };
    let ink = if header {
        "text-xs font-medium text-muted-foreground"
    } else {
        "text-sm text-foreground"
    };
    view().app_class(cls(row)).children(
        columns
            .iter()
            .zip(cells)
            .map(
                |(
                    column,
                    Cell {
                        text: content,
                        class: extra,
                        label,
                        note,
                        note_class,
                        cue,
                    },
                )| {
                    let align = match column.align {
                        Align::Start => "text-left",
                        Align::End => "text-right tabular-nums",
                    };
                    let classes = format!("{ink} {align} {}", extra.as_deref().unwrap_or(""));
                    // Headers stay on one line; a long body cell wraps.
                    let blank = content == NO_VALUE;
                    let mut cell = text(content).app_class(Some(SharedString::from(classes)));
                    if header {
                        cell = cell.number_of_lines(1);
                    }
                    if let Some(label) = label {
                        // A blank cell's spoken label is its locale's "no value" (`Locale::spoken`).
                        if blank {
                            cell = missing_value(cell, &label);
                        }
                        cell = cell.label(label);
                    }
                    let note = note.map(|note| {
                        let ink = note_class.unwrap_or_else(|| "text-muted-foreground".into());
                        text(note)
                            .app_class(Some(SharedString::from(format!("text-xs {ink} {align}"))))
                    });
                    let line = match cue {
                        Some(reason) => view()
                            .app_class(cls(match column.align {
                                Align::Start => "flex-row items-center gap-1",
                                Align::End => "flex-row items-center justify-end gap-1",
                            }))
                            .child(cell)
                            .child(info_cue(reason))
                            .into_element(),
                        None => cell.into_element(),
                    };
                    view()
                        .flex_grow(column.grow)
                        .basis(px(0.0))
                        .child(line)
                        .children(note)
                },
            )
            .collect::<Vec<_>>(),
    )
}

/// A table of `columns` over `rows` (each a cell per column; extra cells are dropped).
pub fn table(columns: &[Column], rows: Vec<Vec<Cell>>) -> View {
    let header = line(
        columns,
        columns.iter().map(|c| Cell::new(c.label.clone())),
        true,
    );
    view().app_class(cls("gap-0")).child(header).children(
        rows.into_iter()
            .map(|cells| line(columns, cells.into_iter(), false))
            .collect::<Vec<_>>(),
    )
}
