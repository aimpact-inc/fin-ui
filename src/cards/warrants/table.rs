//! The warrants and CBBCs on one underlying, filtered by kind and sorted by effective gearing. A code the data tool
//! has no terms for is still listed, its terms blank, and counted as not covered.

use nsh_core::prelude::*;

use super::labels::warrant_labels;
use super::spec::{WarrantKind, WarrantRow, WarrantTableSnapshot};
use super::{kind_chip, kind_name};
use crate::base::{Locale, PriceConvention, segmented, share_bar};
use crate::cards::common::cls;
use crate::cards::data::{percent_text, price_text};
use crate::cards::options::decimals;
use crate::cards::portfolio::{Side, figure, head, row, signed_percent, tone};
use crate::core::format::NO_VALUE;

#[derive(Debug, Clone, PartialEq, Props)]
pub struct WarrantTableProps {
    /// The list, as the data tool returned it.
    pub snapshot: Prop<WarrantTableSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

const KINDS: [WarrantKind; 4] = [
    WarrantKind::CallWarrant,
    WarrantKind::PutWarrant,
    WarrantKind::BullCbbc,
    WarrantKind::BearCbbc,
];

/// The filter keys: 0 is everything, `1 + i` is `KINDS[i]`.
const ALL: usize = 0;

/// The rows a filter keeps, most geared first; rows without gearing go last, in the tool's order.
fn chosen(rows: &[WarrantRow], filter: usize) -> Vec<&WarrantRow> {
    let mut kept: Vec<&WarrantRow> = rows
        .iter()
        .filter(|r| filter == ALL || r.kind == Some(KINDS[filter - 1]))
        .collect();
    kept.sort_by(|a, b| match (a.effective_gearing, b.effective_gearing) {
        (Some(x), Some(y)) => y.abs().total_cmp(&x.abs()),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });
    kept
}

/// A date as the table has room for: `27-01-26`.
fn short_date(date: &str) -> String {
    date.get(2..10).unwrap_or(date).to_owned()
}

const GROWS: [f32; 11] = [1.4, 0.9, 0.8, 0.8, 1.25, 1.4, 0.8, 1.0, 0.8, 0.8, 0.85];

/// Code and issuer, kind, strike, call level, expiry, outstanding share (with a bar), premium, effective gearing,
/// implied volatility, last price and today's change, under a kind filter with counts.
#[component]
pub fn WarrantTable(props: WarrantTableProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let filter = signal(ALL);
    let switch = dynamic(move || {
        let w = warrant_labels(props.locale.get());
        props.snapshot.with(|s| {
            let mut options = vec![(
                ALL,
                SharedString::from(format!("{} {}", w.all, s.rows.len())),
            )];
            options.extend(KINDS.iter().enumerate().filter_map(|(i, k)| {
                let n = s.rows.iter().filter(|r| r.kind == Some(*k)).count();
                (n > 0).then(|| {
                    (
                        i + 1,
                        SharedString::from(format!("{} {n}", kind_name(*k, w))),
                    )
                })
            }));
            segmented(options, filter)
        })
    });
    let table = dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = warrant_labels(locale);
        props.snapshot.with(|s| {
            let pct = |v: Option<f64>| {
                v.map_or_else(|| NO_VALUE.to_owned(), |v| percent_text(Some(v), locale))
            };
            let blank = || figure("", "text-muted-foreground");
            let uncovered = s.rows.iter().filter(|r| r.kind.is_none()).count();
            let header = row(
                [
                    w.code_issuer,
                    w.kind,
                    w.strike,
                    w.call_level,
                    w.expiry,
                    w.outstanding,
                    w.premium,
                    w.gearing,
                    w.iv,
                    w.last,
                    w.today,
                ]
                .into_iter()
                .zip(GROWS)
                .enumerate()
                .map(|(i, (label, grow))| {
                    (
                        grow,
                        if i < 2 { Side::Start } else { Side::End },
                        head(label),
                    )
                })
                .collect(),
                true,
            );
            let lines = chosen(&s.rows, filter.get()).into_iter().map(|r| {
                let who = view()
                    .app_class(cls("flex-row items-baseline gap-1.5"))
                    .child(
                        text(r.code.clone())
                            .number_of_lines(1)
                            .app_class(cls("text-sm font-semibold tabular-nums text-foreground")),
                    )
                    .child(
                        text(r.issuer.clone())
                            .number_of_lines(1)
                            .app_class(cls("text-xs text-muted-foreground")),
                    )
                    .into_element();
                let kind = r
                    .kind
                    .map_or_else(blank, |k| kind_chip(k, w, convention).into_element());
                let outstanding = match r.outstanding_percent {
                    Some(v) => view()
                        .app_class(cls("flex-row items-center gap-1.5"))
                        .child(share_bar(v, "bg-chart-3", "w-8 shrink-0"))
                        .child(
                            text(percent_text(Some(v), locale))
                                .number_of_lines(1)
                                .app_class(cls(
                                    "w-12 shrink-0 text-right text-sm tabular-nums text-foreground",
                                )),
                        )
                        .into_element(),
                    None => blank(),
                };
                let cells = vec![
                    who,
                    kind,
                    figure(price_text(r.strike, locale), "text-foreground"),
                    r.call_level.map_or_else(blank, |c| {
                        figure(price_text(Some(c), locale), "text-foreground")
                    }),
                    figure(
                        r.expiry
                            .as_ref()
                            .map_or_else(|| NO_VALUE.to_owned(), |d| short_date(d)),
                        "text-muted-foreground",
                    ),
                    outstanding,
                    figure(pct(r.premium_percent), "text-foreground"),
                    figure(
                        r.effective_gearing.map_or_else(
                            || NO_VALUE.to_owned(),
                            |g| (w.times)(&decimals(Some(g), 1, locale)),
                        ),
                        "text-foreground",
                    ),
                    figure(pct(r.iv_percent), "text-foreground"),
                    figure(price_text(r.last, locale), "font-semibold text-foreground"),
                    figure(
                        signed_percent(r.change_percent, locale),
                        tone(r.change_percent, convention),
                    ),
                ];
                row(
                    cells
                        .into_iter()
                        .zip(GROWS)
                        .enumerate()
                        .map(|(i, (cell, grow))| {
                            (grow, if i < 2 { Side::Start } else { Side::End }, cell)
                        })
                        .collect(),
                    false,
                )
                .into_element()
            });
            let mut notes = vec![w.by_gearing.to_owned()];
            if uncovered > 0 {
                notes.push((w.not_covered)(uncovered));
            }
            notes.push((w.priced)(&s.pricing_as_of));
            notes.push((w.outstanding_on)(&s.outstanding_as_of));
            view()
                .app_class(cls("gap-3"))
                .child(view().child(header).children(lines.collect::<Vec<_>>()))
                .child(text(notes.join(" · ")).app_class(cls("text-xs text-muted-foreground")))
        })
    });
    view().app_class(cls("gap-3")).child(switch).child(table)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(code: &'static str, kind: Option<WarrantKind>, gearing: Option<f64>) -> WarrantRow {
        WarrantRow {
            code: code.into(),
            kind,
            effective_gearing: gearing,
            ..WarrantRow::default()
        }
    }

    #[test]
    fn filters_by_kind_and_sorts_by_gearing_with_blanks_last() {
        let rows = [
            r("a", Some(WarrantKind::CallWarrant), Some(5.0)),
            r("b", None, None),
            r("c", Some(WarrantKind::PutWarrant), Some(-9.0)),
            r("d", Some(WarrantKind::CallWarrant), Some(8.0)),
        ];
        let codes = |f| {
            chosen(&rows, f)
                .iter()
                .map(|r| r.code.to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(codes(ALL), ["c", "d", "a", "b"]);
        assert_eq!(codes(1), ["d", "a"]);
        assert_eq!(codes(2), ["c"]);
    }
}
