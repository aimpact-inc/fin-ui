//! `<ValuationSensitivityCard>`: a two-way valuation grid, such as value per share by WACC and terminal growth. A cell
//! above the reference reads as a price above it, in the convention's color; the base case is boxed and bold.

use nsh_core::prelude::*;

use super::common::{caption, classes, cls};
use super::data::{axis_text, cell_text, is_base_cell, reference_change};
use super::labels::{disclosures, labels};
use super::spec::{ValuationSensitivitySnapshot, missing_reason};
use crate::base::{Locale, PriceConvention, direction_class, info_cue, missing_value};
use crate::core::format::NO_VALUE;

/// The props of [`ValuationSensitivityCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ValuationSensitivityCardProps {
    /// The grid, as the data tool returned it.
    pub snapshot: Prop<ValuationSensitivitySnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// The row assumption down, the column assumption across.
#[component]
pub fn ValuationSensitivityCard(
    props: ValuationSensitivityCardProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let words = labels(locale);
        props.snapshot.with(|s| {
            let title = [Some(s.metric.label.to_string()), s.currency.as_ref().map(ToString::to_string)]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" ");
            let heading = match &s.reference {
                Some(r) => format!("{title} · {}", (words.labelled)(&r.label, &cell_text(s, Some(r.value), locale))),
                None => title,
            };
            let header = view()
                .app_class(cls("flex-row items-center gap-1 border-b border-border pb-1"))
                .child(view().app_class(cls("w-20 shrink-0")))
                .children(
                    s.columns
                        .values
                        .iter()
                        .map(|&v| {
                            text(axis_text(&s.columns, v, locale))
                                .app_class(cls("flex-1 text-right text-xs font-medium text-muted-foreground tabular-nums"))
                        })
                        .collect::<Vec<_>>(),
                );
            let rows = s
                .rows
                .values
                .iter()
                .enumerate()
                .map(|(row, &row_value)| {
                    let row_label = format!("{} {}", s.rows.label, axis_text(&s.rows, row_value, locale));
                    view()
                        .app_class(cls("flex-row items-center gap-1"))
                        .child(
                            text(axis_text(&s.rows, row_value, locale))
                                .app_class(cls("w-20 shrink-0 text-xs font-medium text-muted-foreground tabular-nums")),
                        )
                        .children(
                            s.columns
                                .values
                                .iter()
                                .enumerate()
                                .map(|(column, &column_value)| {
                                    let value = s.values.get(row).and_then(|r| r.get(column)).copied().flatten();
                                    let shown = cell_text(s, value, locale);
                                    let change = reference_change(value, s.reference.as_ref());
                                    let base = is_base_cell(s, row, column);
                                    let color = change
                                        .as_ref()
                                        .and_then(|c| c.direction)
                                        .map_or("text-foreground", |d| direction_class(Some(d), convention));
                                    let at = (words.at)(
                                        &row_label,
                                        &format!("{} {}", s.columns.label, axis_text(&s.columns, column_value, locale)),
                                    );
                                    let mut said = vec![locale.spoken(&shown).map_or_else(|| shown.clone(), |l| l.to_string())];
                                    if let (Some(c), Some(r)) = (&change, &s.reference)
                                        && c.direction.is_some()
                                    {
                                        said.push((words.against)(&c.text, &r.label));
                                    }
                                    let mut spoken = format!("{at}: {}", said.join(", "));
                                    if base {
                                        spoken = format!("{spoken}: {}", words.base_case);
                                    }
                                    let cue = (shown == NO_VALUE)
                                        .then(|| {
                                            let (row, column) = (row.to_string(), column.to_string());
                                            missing_reason(s.missing_reasons.as_ref(), &["values", &row, &column])
                                        })
                                        .flatten()
                                        .map(|r| info_cue(disclosures(locale).missing(r)));
                                    // A row only when a cue sits beside the value: in a row, an empty
                                    // blank-cell text shrinks to zero width and leaves its label unreachable.
                                    view()
                                        .app_class(classes(format!(
                                            "flex-1 rounded-sm border px-1 py-0.5 {}{}",
                                            if base { "border-foreground bg-muted" } else { "border-transparent" },
                                            if cue.is_some() { " flex-row items-center justify-end gap-1" } else { "" }
                                        )))
                                        .child({
                                            let blank = shown == NO_VALUE;
                                            let value = text(shown).label(spoken).app_class(classes(format!(
                                                "text-right text-xs tabular-nums {color}{}",
                                                if base { " font-semibold" } else { "" }
                                            )));
                                            if blank { missing_value(value, locale.no_value()) } else { value }
                                        })
                                        .children(cue)
                                })
                                .collect::<Vec<_>>(),
                        )
                })
                .collect::<Vec<_>>();
            view()
                .app_class(cls("gap-2"))
                .child(caption(heading))
                .child(
                    view()
                        .app_class(cls("flex-row items-center gap-1"))
                        .child(text(s.rows.label.clone()).number_of_lines(1).app_class(cls("w-20 shrink-0 text-xs text-muted-foreground")))
                        .child(
                            text(s.columns.label.clone())
                                .number_of_lines(1)
                                .app_class(cls("flex-1 text-center text-xs text-muted-foreground")),
                        ),
                )
                .child(view().app_class(cls("gap-0.5")).child(header).children(rows))
        })
    })
}
