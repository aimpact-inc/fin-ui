//! The warrants and CBBCs on one underlying, filtered by kind and sorted by effective gearing. A code the data tool
//! has no terms for is still listed, its terms blank, and counted as not covered.

use nsh_core::prelude::*;

use super::labels::{WarrantLabels, warrant_labels};
use super::spec::{WarrantKind, WarrantRow, WarrantTableSnapshot};
use super::{kind_chip, kind_name};
use crate::base::{
    Locale, PriceConvention, broken_label, columns_pane, figures_width, segmented, share_bar,
    small_widths,
};
use crate::cards::common::cls;
use crate::cards::data::{percent_text, price_text};
use crate::cards::options::decimals;
use crate::cards::portfolio::{
    ROW_GAPS, Side, compact_head, figure, fitted_row, head, signed_percent, tone,
};
use crate::core::format::NO_VALUE;
use crate::core::layout::{ColumnFloors, TableFit};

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
/// The columns by place: the first two are the code and the kind, and the figures follow from [`FIGURES`] on.
const FIGURES: usize = 2;
const OUTSTANDING: usize = 5;
const LAST: usize = 9;

/// The room between a code and the issuer after it.
const ISSUER_GAP: f32 = 6.0;
/// The widest an issuer's name asks for under its code; a longer one takes more lines.
const ISSUER_MAX: f32 = 72.0;
/// What a kind's chip adds to its name: `px-1.5` on both sides.
const CHIP_INSET: f32 = 12.0;
/// The outstanding bar, and the room before its figure (`w-8`, `gap-1.5`, `w-12`).
const BAR: f32 = 32.0;
const BAR_GAP: f32 = 6.0;
const BAR_FIGURE: f32 = 48.0;

/// The heights of a table that scrolls, in points, which keep the codes level with their figures: the header with its
/// two lines, a row whose issuer takes one line, and what a second line adds.
const HEADER_HEIGHT: f32 = 39.0;
const ROW_HEIGHT: f32 = 55.0;
const ISSUER_LINE: f32 = 16.0;

fn headers(w: &WarrantLabels) -> [&'static str; 11] {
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
}

/// A row's figures as written, strike to today's change; a missing one is blank.
fn figures(r: &WarrantRow, w: &WarrantLabels, locale: Locale) -> [String; 9] {
    let percent =
        |v: Option<f64>| v.map_or_else(|| NO_VALUE.to_owned(), |v| percent_text(Some(v), locale));
    [
        price_text(r.strike, locale),
        r.call_level
            .map_or_else(|| NO_VALUE.to_owned(), |c| price_text(Some(c), locale)),
        r.expiry
            .as_ref()
            .map_or_else(|| NO_VALUE.to_owned(), |d| short_date(d)),
        percent(r.outstanding_percent),
        percent(r.premium_percent),
        r.effective_gearing.map_or_else(
            || NO_VALUE.to_owned(),
            |g| (w.times)(&decimals(Some(g), 1, locale)),
        ),
        percent(r.iv_percent),
        price_text(r.last, locale),
        signed_percent(r.change_percent, locale),
    ]
}

/// The least width of each column over every row, so that a filter does not move them.
fn floors(rows: &[WarrantRow], w: &WarrantLabels, locale: Locale) -> ColumnFloors {
    let written: Vec<[String; 9]> = rows.iter().map(|r| figures(r, w, locale)).collect();
    let (one_line, compact) = headers(w)
        .into_iter()
        .enumerate()
        .map(|(i, header)| {
            let [head, head_compact] = small_widths(header);
            let (cell, cell_compact) = match i {
                0 => rows
                    .iter()
                    .map(|r| {
                        let code = figures_width([r.code.as_str()], true);
                        let [issuer, wrapped] = small_widths(&r.issuer);
                        (
                            code + ISSUER_GAP + issuer,
                            code.max(wrapped.min(ISSUER_MAX)),
                        )
                    })
                    .fold((0.0, 0.0), |a: (f32, f32), b| (a.0.max(b.0), a.1.max(b.1))),
                1 => {
                    let chip = rows
                        .iter()
                        .filter_map(|r| r.kind)
                        .map(|k| small_widths(kind_name(k, w))[0] + CHIP_INSET)
                        .fold(0.0, f32::max);
                    (chip, chip)
                }
                _ => {
                    let figure =
                        figures_width(written.iter().map(|f| f[i - FIGURES].as_str()), i == LAST);
                    if i == OUTSTANDING {
                        (BAR + BAR_GAP + figure.max(BAR_FIGURE), figure.max(BAR))
                    } else {
                        (figure, figure)
                    }
                }
            };
            (head.max(cell), head_compact.max(cell_compact))
        })
        .unzip();
    ColumnFloors { one_line, compact }
}

/// An issuer as it stands beside columns that scroll: whole, on two lines where it is long.
fn fixed_issuer(r: &WarrantRow) -> SharedString {
    broken_label(&r.issuer, ISSUER_MAX)
}

/// The width of the code column beside columns that scroll, no narrower than `floor`.
fn fixed_width(rows: &[WarrantRow], floor: f32) -> f32 {
    rows.iter()
        .map(|r| {
            let [one, two] = small_widths(&r.issuer);
            if one > ISSUER_MAX { two } else { one }
        })
        .fold(floor, f32::max)
}

/// A product's code and its issuer, which goes under the code where the table is compact.
fn who(r: &WarrantRow, fit: TableFit) -> AnyElement {
    let code = text(r.code.clone())
        .number_of_lines(1)
        .app_class(cls("text-sm font-semibold tabular-nums text-foreground"));
    let issuer = text(if fit == TableFit::Scroll {
        fixed_issuer(r)
    } else {
        r.issuer.clone()
    });
    if fit.is_compact() {
        view()
            .app_class(cls("gap-0.5"))
            .child(code)
            .child(issuer.app_class(cls("text-xs text-muted-foreground")))
    } else {
        view()
            .app_class(cls("max-w-full flex-row items-baseline gap-1.5"))
            .child(code)
            .child(
                issuer
                    .number_of_lines(1)
                    .app_class(cls("min-w-0 shrink text-xs text-muted-foreground")),
            )
    }
    .into_element()
}

/// The outstanding share and its bar, which goes under the figure where the table is compact.
fn outstanding(percent: f64, written: String, fit: TableFit) -> AnyElement {
    let bar = share_bar(percent, "bg-chart-3", "w-8 shrink-0");
    if fit.is_compact() {
        view()
            .app_class(cls("items-end gap-1"))
            .child(figure(written, "text-foreground"))
            .child(bar)
    } else {
        view()
            .app_class(cls("flex-row items-center gap-1.5"))
            .child(bar)
            .child(text(written).number_of_lines(1).app_class(cls(
                "w-12 shrink-0 text-right text-sm tabular-nums text-foreground",
            )))
    }
    .into_element()
}

const fn side(column: usize) -> Side {
    if column < FIGURES {
        Side::Start
    } else {
        Side::End
    }
}

/// Code and issuer, kind, strike, call level, expiry, outstanding share (with a bar), premium, effective gearing,
/// implied volatility, last price and today's change, under a kind filter with counts. Where they do not fit on one
/// line, headers take two, the issuer goes under its code and the bar under its figure. Where they do not fit then
/// either, they scroll sideways beside the codes.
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
    let width = signal(0.0_f32);
    let floors = computed(move || {
        let locale = props.locale.get();
        props
            .snapshot
            .with(|s| floors(&s.rows, warrant_labels(locale), locale))
    });
    let fit = computed(move || {
        let gaps = ROW_GAPS.map(|gap| gap * (GROWS.len() - 1) as f32);
        floors.with(|f| f.fit(width.get(), gaps))
    });
    let moved = signal(0.0_f32);
    let table = dynamic(move || {
        let locale = props.locale.get();
        let fit = fit.get();
        let floors = floors.with(|f| f.of(fit).to_vec());
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = warrant_labels(locale);
        props.snapshot.with(|s| {
            // A line's code cell, `height` tall, where it stands beside figures that scroll, and the rest of the line.
            let line = |cells: Vec<AnyElement>, header: bool, height: f32| {
                let mut cells: Vec<_> = cells
                    .into_iter()
                    .zip(GROWS)
                    .enumerate()
                    .map(|(i, (cell, grow))| (grow, side(i), cell))
                    .collect();
                if fit == TableFit::Scroll {
                    let figures = cells.split_off(1);
                    (
                        Some(fitted_row(cells, header, fit, &[]).h(px(height))),
                        fitted_row(figures, header, fit, &floors[1..]).h(px(height)),
                    )
                } else {
                    (None, fitted_row(cells, header, fit, &floors))
                }
            };
            let blank = || figure("", "text-muted-foreground");
            let uncovered = s.rows.iter().filter(|r| r.kind.is_none()).count();
            let header = line(
                headers(w)
                    .into_iter()
                    .enumerate()
                    .map(|(i, label)| {
                        if fit.is_compact() {
                            compact_head(label, side(i), floors[i])
                        } else {
                            head(label)
                        }
                    })
                    .collect(),
                true,
                HEADER_HEIGHT,
            );
            let lines = chosen(&s.rows, filter.get()).into_iter().map(|r| {
                let kind = r
                    .kind
                    .map_or_else(blank, |k| kind_chip(k, w, convention).into_element());
                let [
                    strike,
                    call_level,
                    expiry,
                    share,
                    premium,
                    gearing,
                    iv,
                    last,
                    change,
                ] = figures(r, w, locale);
                line(
                    vec![
                        who(r, fit),
                        kind,
                        figure(strike, "text-foreground"),
                        figure(call_level, "text-foreground"),
                        figure(expiry, "text-muted-foreground"),
                        r.outstanding_percent
                            .map_or_else(blank, |v| outstanding(v, share, fit)),
                        figure(premium, "text-foreground"),
                        figure(gearing, "text-foreground"),
                        figure(iv, "text-foreground"),
                        figure(last, "font-semibold text-foreground"),
                        figure(change, tone(r.change_percent, convention)),
                    ],
                    false,
                    if fixed_issuer(r).contains('\n') {
                        ROW_HEIGHT + ISSUER_LINE
                    } else {
                        ROW_HEIGHT
                    },
                )
            });
            let (codes, figures): (Vec<_>, Vec<_>) = std::iter::once(header).chain(lines).unzip();
            let table = if fit == TableFit::Scroll {
                let gap = ROW_GAPS[1];
                let codes_width = fixed_width(&s.rows, floors[0]) + gap;
                let columns = &floors[1..];
                let content = columns.iter().sum::<f32>() + gap * (columns.len() - 1) as f32;
                view()
                    .flex_row()
                    .child(
                        view()
                            .w(px(codes_width))
                            .flex_shrink_0()
                            .children(codes.into_iter().flatten().collect::<Vec<_>>()),
                    )
                    .child(columns_pane(
                        figures,
                        content,
                        width.get_untracked() - codes_width,
                        false,
                        moved,
                    ))
            } else {
                view().children(figures)
            };
            let mut notes = vec![w.by_gearing.to_owned()];
            if uncovered > 0 {
                notes.push((w.not_covered)(uncovered));
            }
            notes.push((w.priced)(&s.pricing_as_of));
            notes.push((w.outstanding_on)(&s.outstanding_as_of));
            view()
                .app_class(cls("gap-3"))
                .child(table)
                .child(text(notes.join(" · ")).app_class(cls("text-xs text-muted-foreground")))
        })
    });
    view()
        .app_class(cls("gap-3"))
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .child(switch)
        .child(table)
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
