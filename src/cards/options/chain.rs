//! `<OptionChain>`: an expiry's calls and puts side by side around their strikes, in-the-money sides shaded and the
//! underlying's price drawn between the strikes it falls between.

use nsh_core::prelude::*;

use super::labels::{OptionLabels, option_labels};
use super::spec::{OptionChainRow, OptionChainSnapshot, OptionQuote};
use super::{decimals, expiry_label, iv_text};
use crate::base::{
    Locale, PriceConvention, broken_label, columns_pane, figures_width, segmented, small_widths,
};
use crate::cards::common::{classes, cls};
use crate::cards::data::{count_text, price_text};
use crate::cards::portfolio::{signed_percent, tone};
use crate::core::layout::{ColumnFloors, TableFit};

/// The props of [`OptionChain`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OptionChainProps {
    /// The chain, as the data tool returned it.
    pub snapshot: Prop<OptionChainSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// Which sides show.
const BOTH: usize = 0;
const CALLS: usize = 1;
const PUTS: usize = 2;

/// The shares of a side's columns, outermost first: open interest, IV, delta, change, last. The change takes the
/// most, since `+26.93%` is the widest figure.
const GROWS: [f32; 5] = [1.0, 1.15, 0.75, 1.2, 1.0];
const SIDE: f32 = 5.1;
const STRIKE: f32 = 0.8;

/// What a cell's padding adds to its text, in points: `[one line, compact]`. A figure keeps its distance to the edge it
/// lines up on, and gives way on the other.
const INSETS: [f32; 2] = [16.0, 12.0];

/// The heights of a chain that scrolls, in points, which keep the strikes level with their quotes: the sides' titles,
/// a header of one line and what a second adds, a row, and the underlying's price.
const TITLE_HEIGHT: f32 = 20.0;
const HEADER_HEIGHT: f32 = 27.0;
const HEADER_LINE: f32 = 16.0;
const ROW_HEIGHT: f32 = 37.0;
const SPOT_HEIGHT: f32 = 20.0;

/// The columns' least widths under one [`TableFit`], a side's in the order of [`GROWS`].
#[derive(Debug, Clone, PartialEq, Default)]
struct Widths {
    calls: Vec<f32>,
    strike: f32,
    puts: Vec<f32>,
}

impl Widths {
    /// `floors` holds the sides that show around the strike: calls, strike, puts.
    fn of(floors: &ColumnFloors, fit: TableFit, sides: usize) -> Self {
        let mut rest = floors.of(fit).iter().copied();
        let calls = if sides == PUTS { 0 } else { GROWS.len() };
        Self {
            calls: rest.by_ref().take(calls).collect(),
            strike: rest.next().unwrap_or_default(),
            puts: rest.collect(),
        }
    }
}

/// How the chain is laid out, shared by its header and its rows.
#[derive(Debug, Clone, PartialEq, Default)]
struct Plan {
    fit: TableFit,
    sides: usize,
    widths: Widths,
    /// The room a side has to scroll in; 0 where the whole chain fits.
    pane: f32,
}

impl Plan {
    /// Whether some compact header takes two lines.
    fn two_line_header(&self, w: &OptionLabels) -> bool {
        let words = side_words(w);
        let widths = &self.widths;
        words
            .iter()
            .zip(&widths.calls)
            .chain(words.iter().zip(&widths.puts))
            .chain([(&w.strike, &widths.strike)])
            .any(|(word, floor)| broken_label(word, floor - INSETS[1]).contains('\n'))
    }
}

/// A cell of `grow` share, no narrower than `floor`, holding `content`.
fn cell(content: AnyElement, grow: f32, floor: f32, class: &'static str) -> AnyElement {
    view()
        .flex_grow(grow)
        .basis(px(0.0))
        .min_w(px(floor))
        .app_class(cls(class))
        .child(content)
        .into_element()
}

/// A side's cells as one group, so that its title spans exactly them. It starts from their padding, as each cell would
/// on its own, and grows by their shares.
fn side_group(cells: Vec<AnyElement>, floors: &[f32], fit: TableFit) -> AnyElement {
    let inset = INSETS[usize::from(fit.is_compact())];
    view()
        .flex_grow(SIDE)
        .basis(px(inset * GROWS.len() as f32))
        .min_w(px(floors.iter().sum::<f32>()))
        .app_class(cls("flex-row"))
        .children(cells)
        .into_element()
}

fn figure(content: String, class: &str) -> AnyElement {
    text(content)
        .number_of_lines(1)
        .app_class(classes(format!("text-sm tabular-nums {class}")))
        .into_element()
}

/// A quote's five figures as written, in the order of [`GROWS`]; a missing one is blank.
fn figures(q: &OptionQuote, places: u8, locale: Locale) -> [String; 5] {
    [
        count_text(q.open_interest, locale),
        iv_text(q.iv_percent, locale),
        decimals(q.delta, 2, locale),
        if q.change_percent.is_some() {
            signed_percent(q.change_percent, locale)
        } else {
            String::new()
        },
        decimals(q.last, places, locale),
    ]
}

/// A side's headers in the order of [`GROWS`].
fn side_words(w: &OptionLabels) -> [&'static str; 5] {
    [w.open_interest, w.iv, w.delta, w.change, w.last]
}

/// The least widths of the columns that show: calls, strike, puts.
fn floors(rows: &[OptionChainRow], sides: usize, w: &OptionLabels, locale: Locale) -> ColumnFloors {
    let places = price_places(rows);
    let side = |quote: fn(&OptionChainRow) -> Option<&OptionQuote>| {
        let written: Vec<[String; 5]> = rows
            .iter()
            .filter_map(quote)
            .map(|q| figures(q, places, locale))
            .collect();
        side_words(w)
            .into_iter()
            .enumerate()
            .map(|(i, word)| {
                let last = i + 1 == GROWS.len();
                let figure = figures_width(written.iter().map(|f| f[i].as_str()), last);
                small_widths(word).map(|head| head.max(figure))
            })
            .collect::<Vec<_>>()
    };
    let strikes: Vec<String> = rows
        .iter()
        .map(|r| price_text(Some(r.strike), locale))
        .collect();
    let strike = figures_width(strikes.iter().map(String::as_str), true);
    let mut columns = Vec::new();
    if sides != PUTS {
        columns.extend(side(|r| r.call.as_ref()));
    }
    columns.push(small_widths(w.strike).map(|head| head.max(strike)));
    if sides != CALLS {
        columns.extend(side(|r| r.put.as_ref()));
    }
    let (one_line, compact) = columns
        .into_iter()
        .map(|[one, two]| (one + INSETS[0], two + INSETS[1]))
        .unzip();
    ColumnFloors { one_line, compact }
}

/// A side's five figures, outermost first for calls (open interest … last) and innermost first for puts.
fn side_cells(
    quote: Option<&OptionQuote>,
    shaded: bool,
    puts: bool,
    plan: &Plan,
    places: u8,
    locale: Locale,
    convention: PriceConvention,
) -> AnyElement {
    let q = quote.cloned().unwrap_or_default();
    let floors = if puts {
        &plan.widths.puts
    } else {
        &plan.widths.calls
    };
    let class = match (shaded, plan.fit.is_compact()) {
        (true, true) => "items-end justify-center self-stretch bg-primary/10 py-2 pl-1 pr-2",
        (false, true) => "items-end justify-center self-stretch py-2 pl-1 pr-2",
        (true, false) => "items-end justify-center self-stretch bg-primary/10 px-2 py-2",
        (false, false) => "items-end justify-center self-stretch px-2 py-2",
    };
    let inks = [
        "text-muted-foreground",
        "text-foreground",
        "text-foreground",
        tone(q.change_percent, convention),
        "font-semibold text-foreground",
    ];
    let mut cells: Vec<AnyElement> = figures(&q, places, locale)
        .into_iter()
        .zip(inks)
        .zip(GROWS)
        .enumerate()
        .map(|(i, ((content, ink), grow))| cell(figure(content, ink), grow, floors[i], class))
        .collect();
    if puts {
        cells.reverse();
    }
    side_group(cells, floors, plan.fit)
}

/// A column header, on two lines where the chain is compact and its column, no narrower than `floor`, needs them.
fn heading(word: &'static str, align: &'static str, floor: f32, fit: TableFit) -> AnyElement {
    let (label, lines, align) = if fit.is_compact() {
        (broken_label(word, floor - INSETS[1]), 2, align)
    } else {
        (word.into(), 1, "")
    };
    text(label)
        .number_of_lines(lines)
        .app_class(classes(format!(
            "text-xs font-medium text-muted-foreground {align}"
        )))
        .into_element()
}

fn heads(words: &[&'static str; 5], puts: bool, plan: &Plan) -> AnyElement {
    let floors = if puts {
        &plan.widths.puts
    } else {
        &plan.widths.calls
    };
    let class = if plan.fit.is_compact() {
        "items-end justify-end pl-1 pr-2"
    } else {
        "items-end px-2"
    };
    let mut cells: Vec<AnyElement> = words
        .iter()
        .zip(GROWS)
        .enumerate()
        .map(|(i, (word, grow))| {
            let floor = floors[i];
            cell(
                heading(word, "text-right", floor, plan.fit),
                grow,
                floor,
                class,
            )
        })
        .collect();
    if puts {
        cells.reverse();
    }
    side_group(cells, floors, plan.fit)
}

/// The strike between the sides.
fn strike_cell(content: AnyElement, plan: &Plan) -> AnyElement {
    cell(
        content,
        STRIKE,
        plan.widths.strike,
        if plan.fit.is_compact() {
            "items-center justify-center self-stretch bg-muted px-1.5 py-2"
        } else {
            "items-center justify-center self-stretch bg-muted px-2 py-2"
        },
    )
}

/// The line drawn where the underlying's price falls between two strikes.
fn spot_line(label: String) -> View {
    view()
        .app_class(cls("flex-row items-center gap-2"))
        .child(view().app_class(cls("h-0.5 flex-1 bg-primary")))
        .child(
            view()
                .app_class(cls("rounded-md bg-primary px-2 py-0.5"))
                .child(text(label).app_class(cls(
                    "text-xs font-semibold tabular-nums text-primary-foreground",
                ))),
        )
        .child(view().app_class(cls("h-0.5 flex-1 bg-primary")))
}

/// The decimals a column of last prices takes: the most any of them carries, between 2 and 4, so the column lines
/// up and no quoted digit is lost.
fn price_places(rows: &[OptionChainRow]) -> u8 {
    rows.iter()
        .flat_map(|r| [r.call.as_ref(), r.put.as_ref()])
        .filter_map(|q| q.and_then(|q| q.last))
        .map(|v| {
            (2u8..4)
                .find(|p| {
                    let scaled = v * 10f64.powi(i32::from(*p));
                    (scaled.round() - scaled).abs() < 1e-6
                })
                .unwrap_or(4)
        })
        .max()
        .unwrap_or(2)
}

/// One line of the chain: what each part that shows holds.
struct Line {
    calls: Option<AnyElement>,
    strike: AnyElement,
    puts: Option<AnyElement>,
    class: &'static str,
    /// Its height where the parts stand in panes of their own.
    height: f32,
}

/// The chain as one table, the underlying's price above line `at`.
fn whole(lines: Vec<Line>, at: usize, spot: String) -> View {
    let mut lines: Vec<View> = lines
        .into_iter()
        .map(|line| {
            view()
                .app_class(cls(line.class))
                .children(line.calls)
                .child(line.strike)
                .children(line.puts)
        })
        .collect();
    lines.insert(at, spot_line(spot));
    view().children(lines)
}

/// The strikes standing still between the sides, each of which scrolls sideways under its title, the first line, from
/// the columns next to the strike, or from where the user left them (`moved`, calls then puts). The underlying's price
/// goes above line `at`, across them all.
fn split(lines: Vec<Line>, at: usize, spot: String, plan: &Plan, moved: [Signal<f32>; 2]) -> View {
    let above: f32 = lines[..at].iter().map(|line| line.height).sum();
    let mut panes = [Vec::new(), Vec::new(), Vec::new()];
    for line in lines {
        let parts = [line.calls, Some(line.strike), line.puts];
        for (pane, part) in panes.iter_mut().zip(parts) {
            pane.push(
                view()
                    .h(px(line.height))
                    .app_class(cls(line.class))
                    .children(part),
            );
        }
    }
    for pane in &mut panes {
        pane.insert(at, view().h(px(SPOT_HEIGHT)));
    }
    let [calls, strikes, puts] = panes;
    let side = |mut rows: Vec<View>, floors: &[f32], from_end: bool, moved| {
        let title = rows.remove(0);
        let width = floors.iter().sum::<f32>().max(plan.pane);
        let start = if from_end { width - plan.pane } else { 0.0 };
        view().flex_1().child(title).child(columns_pane(
            view().w(px(width)).children(rows),
            start,
            moved,
        ))
    };
    view()
        .relative()
        .child(
            view()
                .flex_row()
                .children(
                    (plan.sides != PUTS).then(|| side(calls, &plan.widths.calls, true, moved[0])),
                )
                .child(
                    view()
                        .w(px(plan.widths.strike))
                        .flex_shrink_0()
                        .children(strikes),
                )
                .children(
                    (plan.sides != CALLS).then(|| side(puts, &plan.widths.puts, false, moved[1])),
                ),
        )
        .child(
            view()
                .absolute()
                .top(px(above))
                .left(px(0.0))
                .right(px(0.0))
                .pointer_events(PointerEvents::None)
                .child(spot_line(spot)),
        )
}

fn quote_line(
    row: &OptionChainRow,
    spot: f64,
    plan: &Plan,
    places: u8,
    locale: Locale,
    convention: PriceConvention,
) -> Line {
    let side =
        |quote, shaded, puts| side_cells(quote, shaded, puts, plan, places, locale, convention);
    Line {
        calls: (plan.sides != PUTS).then(|| side(row.call.as_ref(), row.strike < spot, false)),
        strike: strike_cell(
            figure(
                price_text(Some(row.strike), locale),
                "font-semibold text-foreground",
            ),
            plan,
        ),
        puts: (plan.sides != CALLS).then(|| side(row.put.as_ref(), row.strike > spot, true)),
        class: "flex-row border-b border-border",
        height: ROW_HEIGHT,
    }
}

/// An expiry's calls (left) and puts (right) around their strikes: open interest, implied volatility, Delta, today's
/// change and last price on each side; in-the-money sides shaded and the underlying's price drawn as a line between
/// the strikes it falls between. Switches pick the expiry and whether both sides show. Where the columns do not fit on
/// one line, headers take two and the cells stand closer. Where they do not fit then either, each side scrolls sideways
/// beside the strikes.
#[component]
pub fn OptionChain(props: OptionChainProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let expiry = signal(0usize);
    let sides = signal(BOTH);
    let switches = dynamic(move || {
        let locale = props.locale.get();
        let w = option_labels(locale);
        props.snapshot.with(|s| {
            (!s.expiries.is_empty()).then(|| {
                view()
                    .app_class(cls("flex-row flex-wrap items-center gap-3"))
                    .child(segmented(
                        s.expiries
                            .iter()
                            .enumerate()
                            .map(|(i, e)| (i, expiry_label(&e.date, e.days, locale))),
                        expiry,
                    ))
                    .child(view().app_class(cls("flex-1")))
                    .child(segmented(
                        [w.both_sides, w.calls_only, w.puts_only]
                            .into_iter()
                            .map(SharedString::from)
                            .enumerate(),
                        sides,
                    ))
            })
        })
    });
    let width = signal(0.0_f32);
    let floors = computed(move || {
        let locale = props.locale.get();
        props.snapshot.with(|s| {
            let at = expiry.get().min(s.expiries.len().saturating_sub(1));
            s.expiries
                .get(at)
                .map(|e| floors(&e.rows, sides.get(), option_labels(locale), locale))
                .unwrap_or_default()
        })
    });
    let plan = computed(move || {
        floors.with(|f| {
            let width = width.get();
            let fit = f.fit(width, [0.0; 2]);
            let sides = sides.get();
            let widths = Widths::of(f, fit, sides);
            let pane = if fit == TableFit::Scroll {
                (width - widths.strike) / if sides == BOTH { 2.0 } else { 1.0 }
            } else {
                0.0
            };
            Plan {
                fit,
                sides,
                widths,
                pane,
            }
        })
    });
    let moved = [signal(0.0_f32), signal(0.0_f32)];
    let chain = dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = option_labels(locale);
        props.snapshot.with(|s| {
            let at = expiry.get().min(s.expiries.len().saturating_sub(1));
            let Some(chosen) = s.expiries.get(at) else {
                return view().into_element();
            };
            let plan = plan.get();
            let shown = plan.sides;
            let side_words = side_words(w);
            let header = Line {
                calls: (shown != PUTS).then(|| heads(&side_words, false, &plan)),
                strike: cell(
                    heading(w.strike, "text-center", plan.widths.strike, plan.fit),
                    STRIKE,
                    plan.widths.strike,
                    if plan.fit.is_compact() {
                        "items-center justify-end px-1.5"
                    } else {
                        "items-center px-2"
                    },
                ),
                puts: (shown != CALLS).then(|| heads(&side_words, true, &plan)),
                class: "flex-row border-b border-border pb-1.5 pt-1",
                height: if plan.two_line_header(w) {
                    HEADER_HEIGHT + HEADER_LINE
                } else {
                    HEADER_HEIGHT
                },
            };
            let title = |word: &'static str, floors: &[f32]| {
                let floor = if plan.fit == TableFit::Scroll {
                    0.0
                } else {
                    floors.iter().sum()
                };
                cell(
                    text(word)
                        .app_class(cls("text-sm font-semibold text-foreground"))
                        .into_element(),
                    SIDE,
                    floor,
                    "items-center",
                )
            };
            let titles = Line {
                calls: (shown != PUTS).then(|| title(w.calls, &plan.widths.calls)),
                strike: cell(view().into_element(), STRIKE, plan.widths.strike, ""),
                puts: (shown != CALLS).then(|| title(w.puts, &plan.widths.puts)),
                class: "flex-row",
                height: TITLE_HEIGHT,
            };
            let places = price_places(&chosen.rows);
            let mut lines = vec![titles, header];
            // The price goes above the first strike at or past it, or under the last row when every strike is below
            // it, so it shows whether it falls between strikes, on one, or outside the chain.
            let at = chosen
                .rows
                .iter()
                .position(|r| r.strike >= s.spot)
                .unwrap_or(chosen.rows.len());
            let at = lines.len() + at;
            lines.extend(
                chosen
                    .rows
                    .iter()
                    .map(|row| quote_line(row, s.spot, &plan, places, locale, convention)),
            );
            let spot = (w.spot)(&price_text(Some(s.spot), locale));
            view()
                .app_class(cls("gap-3"))
                .child(
                    view()
                        .app_class(cls("flex-row items-center gap-2"))
                        .child(view().app_class(cls("size-3 rounded-sm bg-primary/10")))
                        .child(
                            text(w.in_the_money).app_class(cls("text-xs text-muted-foreground")),
                        ),
                )
                .child(if plan.fit == TableFit::Scroll {
                    split(lines, at, spot, &plan, moved)
                } else {
                    whole(lines, at, spot)
                })
                .into_element()
        })
    });
    view()
        .app_class(cls("gap-3"))
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .child(switches)
        .child(chain)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(last: f64) -> OptionChainRow {
        OptionChainRow {
            strike: 100.0,
            call: Some(OptionQuote {
                last: Some(last),
                ..OptionQuote::default()
            }),
            put: None,
        }
    }

    #[test]
    fn prices_take_the_most_decimals_any_carries() {
        assert_eq!(price_places(&[row(6.0), row(1.5)]), 2);
        assert_eq!(price_places(&[row(6.0), row(0.015)]), 3);
        assert_eq!(price_places(&[row(0.12345)]), 4);
        assert_eq!(price_places(&[]), 2);
    }
}
