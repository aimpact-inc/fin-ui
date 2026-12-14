//! `<OptionChain>`: an expiry's calls and puts side by side around their strikes, in-the-money sides shaded and the
//! underlying's price drawn between the strikes it falls between.

use nsh_core::prelude::*;

use super::labels::option_labels;
use super::spec::{OptionChainRow, OptionChainSnapshot, OptionQuote};
use super::{decimals, expiry_label, iv_text};
use crate::base::{Locale, PriceConvention, segmented};
use crate::cards::common::{classes, cls};
use crate::cards::data::{count_text, price_text};
use crate::cards::portfolio::{signed_percent, tone};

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

/// A cell of `grow` share holding `content`.
fn cell(content: AnyElement, grow: f32, class: &'static str) -> AnyElement {
    view()
        .flex_grow(grow)
        .basis(px(0.0))
        .app_class(cls(class))
        .child(content)
        .into_element()
}

fn figure(content: String, class: &str) -> AnyElement {
    text(content)
        .number_of_lines(1)
        .app_class(classes(format!("text-sm tabular-nums {class}")))
        .into_element()
}

/// A side's five figures, outermost first for calls (open interest … last) and innermost first for puts.
fn side_cells(
    quote: Option<&OptionQuote>,
    shaded: bool,
    mirrored: bool,
    places: u8,
    locale: Locale,
    convention: PriceConvention,
) -> Vec<AnyElement> {
    let q = quote.cloned().unwrap_or_default();
    let at = |content: AnyElement, grow: f32| {
        cell(
            content,
            grow,
            if shaded {
                "items-end justify-center self-stretch bg-primary/10 px-2 py-2"
            } else {
                "items-end justify-center self-stretch px-2 py-2"
            },
        )
    };
    let mut cells = vec![
        at(
            figure(count_text(q.open_interest, locale), "text-muted-foreground"),
            GROWS[0],
        ),
        at(
            figure(iv_text(q.iv_percent, locale), "text-foreground"),
            GROWS[1],
        ),
        at(
            figure(decimals(q.delta, 2, locale), "text-foreground"),
            GROWS[2],
        ),
        at(
            figure(
                if q.change_percent.is_some() {
                    signed_percent(q.change_percent, locale)
                } else {
                    String::new()
                },
                tone(q.change_percent, convention),
            ),
            GROWS[3],
        ),
        at(
            figure(
                decimals(q.last, places, locale),
                "font-semibold text-foreground",
            ),
            GROWS[4],
        ),
    ];
    if mirrored {
        cells.reverse();
    }
    cells
}

fn heads(words: &[&'static str], mirrored: bool) -> Vec<AnyElement> {
    let mut cells: Vec<AnyElement> = words
        .iter()
        .zip(GROWS)
        .map(|(w, g)| {
            cell(
                text(*w)
                    .number_of_lines(1)
                    .app_class(cls("text-xs font-medium text-muted-foreground"))
                    .into_element(),
                g,
                "items-end px-2",
            )
        })
        .collect();
    if mirrored {
        cells.reverse();
    }
    cells
}

/// The strike between the sides.
fn strike_cell(content: AnyElement) -> AnyElement {
    cell(
        content,
        STRIKE,
        "items-center justify-center self-stretch bg-muted px-2 py-2",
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

fn line(
    row: &OptionChainRow,
    spot: f64,
    sides: usize,
    places: u8,
    locale: Locale,
    convention: PriceConvention,
) -> View {
    let mut cells = Vec::new();
    if sides != PUTS {
        cells.extend(side_cells(
            row.call.as_ref(),
            row.strike < spot,
            false,
            places,
            locale,
            convention,
        ));
    }
    cells.push(strike_cell(figure(
        price_text(Some(row.strike), locale),
        "font-semibold text-foreground",
    )));
    if sides != CALLS {
        cells.extend(side_cells(
            row.put.as_ref(),
            row.strike > spot,
            true,
            places,
            locale,
            convention,
        ));
    }
    view()
        .app_class(cls("flex-row border-b border-border"))
        .children(cells)
}

/// An expiry's calls (left) and puts (right) around their strikes: open interest, implied volatility, Delta, today's
/// change and last price on each side; in-the-money sides shaded and the underlying's price drawn as a line between
/// the strikes it falls between. Switches pick the expiry and whether both sides show.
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
    let chain = dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = option_labels(locale);
        props.snapshot.with(|s| {
            let at = expiry.get().min(s.expiries.len().saturating_sub(1));
            let Some(chosen) = s.expiries.get(at) else {
                return view().into_element();
            };
            let shown = sides.get();
            let side_words = [w.open_interest, w.iv, w.delta, w.change, w.last];
            let mut header = Vec::new();
            if shown != PUTS {
                header.extend(heads(&side_words, false));
            }
            header.push(cell(
                text(w.strike)
                    .number_of_lines(1)
                    .app_class(cls("text-xs font-medium text-muted-foreground"))
                    .into_element(),
                STRIKE,
                "items-center px-2",
            ));
            if shown != CALLS {
                header.extend(heads(&side_words, true));
            }
            let titles = view()
                .app_class(cls("flex-row"))
                .children((shown != PUTS).then(|| {
                    cell(
                        text(w.calls)
                            .app_class(cls("text-sm font-semibold text-foreground"))
                            .into_element(),
                        SIDE,
                        "items-center",
                    )
                }))
                .child(cell(view().into_element(), STRIKE, ""))
                .children((shown != CALLS).then(|| {
                    cell(
                        text(w.puts)
                            .app_class(cls("text-sm font-semibold text-foreground"))
                            .into_element(),
                        SIDE,
                        "items-center",
                    )
                }));
            let places = price_places(&chosen.rows);
            let mut lines: Vec<AnyElement> = Vec::new();
            // The price goes above the first strike at or past it, or under the last row when every strike is below
            // it, so it shows whether it falls between strikes, on one, or outside the chain.
            let at = chosen
                .rows
                .iter()
                .position(|r| r.strike >= s.spot)
                .unwrap_or(chosen.rows.len());
            for (i, row) in chosen.rows.iter().enumerate() {
                if i == at {
                    lines.push(
                        spot_line((w.spot)(&price_text(Some(s.spot), locale))).into_element(),
                    );
                }
                lines.push(line(row, s.spot, shown, places, locale, convention).into_element());
            }
            if at == chosen.rows.len() {
                lines.push(spot_line((w.spot)(&price_text(Some(s.spot), locale))).into_element());
            }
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
                .child(
                    view()
                        .child(titles)
                        .child(
                            view()
                                .app_class(cls("flex-row border-b border-border pb-1.5 pt-1"))
                                .children(header),
                        )
                        .children(lines),
                )
                .into_element()
        })
    });
    view().app_class(cls("gap-3")).child(switches).child(chain)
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
