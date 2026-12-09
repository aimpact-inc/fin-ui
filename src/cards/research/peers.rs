//! `<PeerTable>`: a company against its peers, sortable by any figure.

use nsh_core::prelude::*;

use super::labels::research_labels;
use super::spec::{PeerRow, PeerTableSnapshot};
use crate::base::{Locale, PriceConvention, trend_line};
use crate::cards::common::{classes, cls};
use crate::cards::data::{currency_text, price_text};
use crate::cards::portfolio::{figure, signed_percent, tone};
use crate::core::format::{Figure, Measure, format_figure, format_percent_change_in};

/// The props of [`PeerTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PeerTableProps {
    /// The companies, as the tool returned them.
    pub snapshot: Prop<PeerTableSnapshot>,
    /// The language of the figures (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// The figure a sortable column reads.
fn key(column: usize, r: &PeerRow) -> Option<f64> {
    match column {
        1 => Some(r.price),
        2 => r.change_percent,
        3 => r.market_cap,
        4 => r.pe,
        5 => r.revenue_growth_percent,
        _ => None,
    }
}

/// The rows' order by `column`, largest first, missing last; column 0 keeps the tool's order.
#[must_use]
pub fn order(rows: &[PeerRow], column: usize) -> Vec<usize> {
    let mut at: Vec<usize> = (0..rows.len()).collect();
    if column > 0 {
        at.sort_by(
            |&a, &b| match (key(column, &rows[a]), key(column, &rows[b])) {
                (Some(x), Some(y)) => y.total_cmp(&x),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            },
        );
    }
    at
}

const GROW: [f32; 7] = [1.6, 1.0, 1.1, 1.1, 0.9, 1.1, 1.0];

/// One line per company (the subject shaded): price, today's move as a badge, market cap, P/E, revenue growth and a
/// trend. Pressing a figure's header sorts by it, largest first; pressing it again returns to the tool's order.
#[component]
pub fn PeerTable(props: PeerTableProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let sorted = signal(0usize);
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = research_labels(locale);
        let l = locale.format();
        props.snapshot.with(|s| {
            let trend = s
                .rows
                .iter()
                .any(|r| r.trend.as_ref().is_some_and(|t| t.len() > 1));
            let names = [w.company, w.price, w.today, w.market_cap, w.pe, w.growth];
            let by = sorted.get();
            let mut header: Vec<AnyElement> = names
                .iter()
                .enumerate()
                .map(|(i, name)| {
                    let label = if i > 0 && i == by {
                        format!("{name} ▼")
                    } else {
                        (*name).to_owned()
                    };
                    let cell = text(label)
                        .number_of_lines(1)
                        .app_class(cls("text-xs font-medium text-muted-foreground"));
                    if i == 0 {
                        cell.into_element()
                    } else {
                        view()
                            .role(AccessibilityRole::Button)
                            .accessible(true)
                            .on_press(move |_: &PressEvent| {
                                sorted.set(if sorted.get() == i { 0 } else { i })
                            })
                            .child(cell)
                            .into_element()
                    }
                })
                .collect();
            if trend {
                header.push(
                    text((w.trend)(s.trend_days.unwrap_or(30)))
                        .app_class(cls("text-xs font-medium text-muted-foreground"))
                        .into_element(),
                );
            }
            let line = |cells: Vec<AnyElement>, class: &'static str| {
                view().app_class(cls(class)).children(
                    cells
                        .into_iter()
                        .enumerate()
                        .map(|(i, c)| {
                            view()
                                .flex_grow(GROW[i])
                                .basis(px(0.0))
                                .app_class(cls(if i == 0 { "items-start" } else { "items-end" }))
                                .child(c)
                        })
                        .collect::<Vec<_>>(),
                )
            };
            let rows = order(&s.rows, by).into_iter().map(|i| {
                let r = &s.rows[i];
                let change = format_percent_change_in(r.change_percent, l);
                let tint = tone(r.change_percent, convention);
                let mut cells = vec![
                    view()
                        .child(
                            text(if i == 0 && s.first_is_subject {
                                format!("{} · {}", r.name, w.subject)
                            } else {
                                r.name.to_string()
                            })
                            .number_of_lines(1)
                            .app_class(cls("text-sm text-foreground")),
                        )
                        .child(
                            text(r.symbol.clone()).app_class(cls("text-xs text-muted-foreground")),
                        )
                        .into_element(),
                    figure(price_text(Some(r.price), locale), "text-foreground"),
                    view()
                        .app_class(classes(format!(
                            "rounded-md px-1.5 py-0.5 {}/15",
                            tint.replace("text-", "bg-")
                        )))
                        .child(text(change.text).app_class(classes(format!(
                            "text-xs font-semibold tabular-nums {tint}"
                        ))))
                        .into_element(),
                    figure(currency_text(r.market_cap, locale), "text-foreground"),
                    figure(
                        format_figure(Figure::new(Measure::Ratio, r.pe), l),
                        "text-foreground",
                    ),
                    figure(
                        signed_percent(r.revenue_growth_percent, locale),
                        tone(r.revenue_growth_percent, convention),
                    ),
                ];
                if trend {
                    cells.push(match &r.trend {
                        Some(v) if v.len() > 1 => trend_line(v, false, convention),
                        _ => figure("", ""),
                    });
                }
                line(
                    cells,
                    if i == 0 && s.first_is_subject {
                        "flex-row items-center gap-3 rounded-md bg-muted px-2 py-2"
                    } else {
                        "flex-row items-center gap-3 border-b border-border px-2 py-2"
                    },
                )
            });
            view()
                .child(line(
                    header,
                    "flex-row items-center gap-3 border-b border-border px-2 pb-1.5",
                ))
                .children(rows.collect::<Vec<_>>())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peer(pe: Option<f64>) -> PeerRow {
        PeerRow {
            pe,
            ..PeerRow::default()
        }
    }

    #[test]
    fn a_column_sorts_largest_first_missing_last() {
        let rows = [peer(Some(18.2)), peer(None), peer(Some(35.4))];
        assert_eq!(order(&rows, 4), vec![2, 0, 1]);
        assert_eq!(order(&rows, 0), vec![0, 1, 2]);
    }
}
