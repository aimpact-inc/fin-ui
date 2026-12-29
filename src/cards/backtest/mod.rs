//! `<BacktestReport>`: a strategy's backtest, read top to bottom: its headline figures, the account's equity over its
//! drawdown, and the closed trades. Read-only: running the strategy and changing its settings stay in the host app.

pub mod labels;
pub mod model;
pub mod spec;

use nsh_core::{element::linked_signal, prelude::*};

use self::labels::{BacktestLabels, backtest_labels};
use self::model::{
    PAGE_TRADES, backtest_curve, backtest_trades, page_count, page_of, page_trades, trade_span,
};
use self::spec::{BacktestSnapshot, BacktestTrade};
use super::common::{caption, classes, cls, delta_text, tile, value_text};
use super::data::{
    computed_percent_text, drawdown_text, price_text, side_direction, signed_amount,
};
use super::labels::derivatives;
use crate::base::{Locale, PriceConvention, direction_class, info_cue};
use crate::charts::backtest::curves;
use crate::core::format::{Delta, NO_VALUE, format_fixed, format_percent_change_in};

/// The props of [`BacktestReport`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BacktestReportProps {
    /// The backtest, as the app's engine returned it.
    pub snapshot: Prop<BacktestSnapshot>,
    /// The picked trade's id: its row shows picked, the table turns to its page, and the equity curve shades the days
    /// it was open.
    pub selected: Prop<Option<SharedString>>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a gain takes; the locale's by default. A long takes a rise's color, a short a fall's.
    pub convention: Prop<Option<PriceConvention>>,
    /// What screen readers say of the equity curve.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// What the report tells the app.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BacktestReportEvent {
    /// The reader picked a trade, or pressed the picked one again to clear it (`null`): hand it back as `selected`.
    /// An app with a chart of the bars beside the report can show the trade there.
    #[args(id)]
    TradeSelect(Option<SharedString>),
}

const FIGURE: &str = "text-base font-semibold text-foreground tabular-nums";

/// A computed percent to hundredths, as a change.
fn percent_change(value: f64, locale: Locale) -> Delta {
    format_percent_change_in(Some((value * 100.0).round() / 100.0), locale.format())
}

/// The headline figures in two rows of four, which break on a narrow screen: what the account made and risked, then
/// how its trades went.
fn figures(s: &BacktestSnapshot, locale: Locale, convention: PriceConvention) -> View {
    let words = backtest_labels(locale);
    let curve = backtest_curve(s).ok();
    let trades = backtest_trades(s).ok();
    let plain = |v: String| value_text(v, FIGURE, locale);
    let ratio = |v: Option<f64>| plain(format_fixed(v, 2, false, locale.format()));
    let amount = |v: Option<f64>| {
        delta_text(
            &signed_amount(v, s.decimals, locale),
            locale,
            convention,
            "text-base font-semibold",
        )
    };
    let row = || view().app_class(cls("flex-row flex-wrap gap-x-4 gap-y-3"));
    let no_losses = trades.is_some_and(|t| t.trades > 0 && t.losses == 0);
    view()
        .app_class(cls("gap-3"))
        .child(
            row()
                .child(
                    tile(
                        words.net_profit,
                        amount(curve.as_ref().map(|c| c.net_profit)),
                    )
                    .children(curve.as_ref().map(|c| {
                        delta_text(
                            &percent_change(c.return_percent, locale),
                            locale,
                            convention,
                            "text-xs",
                        )
                    })),
                )
                .child(tile(
                    derivatives(locale).max_drawdown,
                    plain(curve.as_ref().map_or(NO_VALUE.to_owned(), |c| {
                        drawdown_text(c.max_drawdown.value, locale)
                    })),
                ))
                .child(tile(
                    words.sharpe,
                    ratio(curve.as_ref().and_then(|c| c.sharpe)),
                ))
                .child(tile(
                    words.profit_factor,
                    view()
                        .app_class(cls("flex-row items-center gap-1"))
                        .child(ratio(trades.and_then(|t| t.profit_factor)))
                        .children(no_losses.then(|| info_cue(words.no_losses))),
                )),
        )
        .child(
            row()
                .child(tile(
                    words.trades,
                    plain(trades.map_or(NO_VALUE.to_owned(), |t| t.trades.to_string())),
                ))
                .child(
                    tile(
                        words.win_rate,
                        plain(
                            trades
                                .and_then(|t| t.win_rate)
                                .map_or(NO_VALUE.to_owned(), |r| {
                                    computed_percent_text(r * 100.0, locale)
                                }),
                        ),
                    )
                    .children(
                        trades
                            .filter(|t| t.trades > 0)
                            .map(|t| caption((words.won_lost)(t.wins, t.losses))),
                    ),
                )
                .child(tile(
                    words.average_win,
                    amount(trades.and_then(|t| t.average_win)),
                ))
                .child(tile(
                    words.average_loss,
                    amount(trades.and_then(|t| t.average_loss)),
                )),
        )
}

/// A cell of the trades table: its share of the width and its content, figures at the end.
fn cell(grow: f32, end: bool, content: impl IntoElement) -> View {
    view()
        .flex_grow(grow)
        .basis(px(0.0))
        .app_class(cls(if end { "items-end" } else { "items-start" }))
        .child(content)
}

const SIDE: f32 = 0.7;
const FILL: f32 = 1.4;
const SIGNAL: f32 = 1.6;
const RETURN: f32 = 1.0;
const PNL: f32 = 1.3;

fn header(words: &BacktestLabels, side: &'static str, signals: bool) -> View {
    let head = |grow, end, label: &'static str| {
        let label = text(label)
            .number_of_lines(1)
            .app_class(cls("text-xs font-medium text-muted-foreground"));
        cell(grow, end, label)
    };
    view()
        .app_class(cls(
            "flex-row items-center gap-3 border-b border-border px-2 pb-1.5",
        ))
        .child(head(SIDE, false, side))
        .child(head(FILL, false, words.entry))
        .child(head(FILL, false, words.exit))
        .children(signals.then(|| head(SIGNAL, false, words.signal)))
        .child(head(RETURN, true, words.trade_return))
        .child(head(PNL, true, words.pnl))
}

/// When a fill was made: its day, with the time of day when it carries one.
fn when(at: &str) -> String {
    match (at.get(..10), at.get(11..16)) {
        (Some(day), Some(time)) => format!("{day} {time}"),
        _ => at.to_owned(),
    }
}

fn trade_row(
    trade: &BacktestTrade,
    decimals: u16,
    signals: bool,
    locale: Locale,
    convention: PriceConvention,
    selected: Prop<Option<SharedString>>,
    cx: Scope<BacktestReportEvent>,
) -> AnyElement {
    let words = backtest_labels(locale);
    let side = derivatives(locale).side(trade.side);
    let price = |v| price_text(Some(v), locale);
    let gain = percent_change(trade.return_percent, locale);
    let pnl = signed_amount(Some(trade.pnl), decimals, locale);
    let fill = |at: &str, v: f64| {
        view()
            .child(
                text(price(v))
                    .number_of_lines(1)
                    .app_class(cls("text-sm tabular-nums text-foreground")),
            )
            .child(caption(when(at)).number_of_lines(1))
    };
    let spoken = format!(
        "{side}, {} {} {}, {} {} {}, {} {}, {} {}",
        words.entry,
        price(trade.entry_price),
        when(&trade.entry_date),
        words.exit,
        price(trade.exit_price),
        when(&trade.exit_date),
        words.trade_return,
        gain.text,
        words.pnl,
        pnl.text,
    );
    let on = {
        let id = trade.id.clone();
        move || selected.get().as_ref() == Some(&id)
    };
    let id = trade.id.clone();
    nsh_base::button()
        .accessibility_label(Some(spoken.into()))
        .selected(on.clone())
        .app_class(move || {
            cls(if on() {
                "flex-row items-center gap-3 border-b border-border bg-accent px-2 py-1.5 focus-visible:ring-2 focus-visible:ring-ring"
            } else {
                "flex-row items-center gap-3 border-b border-border px-2 py-1.5 hover:bg-muted active:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
            })
        })
        .on_press(move || {
            let again = selected.get_untracked().as_ref() == Some(&id);
            cx.emit(BacktestReportEvent::TradeSelect(
                (!again).then(|| id.clone()),
            ));
        })
        .child(cell(
            SIDE,
            false,
            text(side).app_class(classes(format!(
                "text-sm {}",
                direction_class(Some(side_direction(trade.side)), convention)
            ))),
        ))
        .child(cell(
            FILL,
            false,
            fill(&trade.entry_date, trade.entry_price),
        ))
        .child(cell(FILL, false, fill(&trade.exit_date, trade.exit_price)))
        .children(signals.then(|| {
            cell(
                SIGNAL,
                false,
                text(trade.signal.clone().unwrap_or_default())
                    .number_of_lines(2)
                    .app_class(cls("text-sm text-foreground")),
            )
        }))
        .child(cell(
            RETURN,
            true,
            delta_text(&gain, locale, convention, "text-sm"),
        ))
        .child(cell(
            PNL,
            true,
            delta_text(&pnl, locale, convention, "text-sm"),
        ))
        .into_element()
}

/// The headline figures, the equity curve over its drawdown, and the closed trades, newest first, a page at a time.
/// Pressing a trade asks the app to pick it, and the picked trade's days are shaded on the curve. An equity series
/// the core rejects leaves its figures and curves blank; the trades still show.
#[component]
pub fn BacktestReport(
    props: BacktestReportProps,
    cx: Scope<BacktestReportEvent>,
) -> impl IntoElement {
    let snapshot = props.snapshot;
    let selected = props.selected;
    let locale = props.locale;
    let given = props.convention;
    let label = props.accessibility_label;
    let convention = move || PriceConvention::resolve(given.get(), locale.get());

    // The picked trade and its page: a new snapshot counts only when it moves the trade to another page, so a refresh
    // leaves a reader who turned away where they are.
    let picked = computed(move || {
        let id = selected.get()?;
        let page = snapshot.with(|s| page_of(&s.trades, &id))?;
        Some((id, page))
    });
    // The page follows the picked trade; clearing the pick leaves the reader on the page they are reading.
    let read = stored(0_usize);
    let turned = linked_signal(move || {
        let to = picked.get().map(|(_, page)| page);
        read.with(|page| {
            *page = to.unwrap_or(*page);
            *page
        })
    });
    let count = computed(move || snapshot.with(|s| s.trades.len()));
    // A shorter list of trades can leave the page the reader turned to past its end.
    let page = computed(move || turned.get().min(page_count(count.get()) - 1));

    let table = dynamic(move || {
        let locale = locale.get();
        let convention = convention();
        let words = backtest_labels(locale);
        snapshot.with(|s| {
            if s.trades.is_empty() {
                return caption(words.no_trades).into_element();
            }
            let signals = s.trades.iter().any(|t| t.signal.is_some());
            scroll()
                .horizontal()
                .child(
                    view()
                        .app_class(cls(if signals {
                            "min-w-160 grow"
                        } else {
                            "min-w-128 grow"
                        }))
                        .child(header(words, derivatives(locale).side, signals))
                        .children(
                            page_trades(&s.trades, page.get())
                                .map(|t| {
                                    trade_row(
                                        t, s.decimals, signals, locale, convention, selected, cx,
                                    )
                                })
                                .collect::<Vec<_>>(),
                        ),
                )
                .into_element()
        })
    });
    let turn = move |word: fn(&BacktestLabels) -> &'static str,
                     off: fn(usize, usize) -> bool,
                     to: fn(usize) -> usize| {
        nsh_base::button()
            .disabled(move || off(page.get(), page_count(count.get())))
            .app_class(cls(
                "rounded-md px-2 py-1 hover:bg-muted active:bg-accent disabled:opacity-50 focus-visible:ring-2 focus-visible:ring-ring",
            ))
            .on_press(move || {
                let next = to(page.get_untracked());
                read.with(|page| *page = next);
                turned.set(next);
            })
            .child(
                text(move || SharedString::from(word(backtest_labels(locale.get()))))
                    .app_class(cls("text-xs font-medium text-foreground")),
            )
    };
    let paged = computed(move || page_count(count.get()) > 1);
    let pager = dynamic(move || {
        paged.get().then(|| {
            view()
                .app_class(cls("flex-row items-center justify-end gap-2"))
                .child(
                    text(move || {
                        let (page, all) = (page.get(), count.get());
                        let from = page * PAGE_TRADES;
                        SharedString::from((backtest_labels(locale.get()).showing)(
                            from + 1,
                            (from + PAGE_TRADES).min(all),
                            all,
                        ))
                    })
                    .app_class(cls("text-xs tabular-nums text-muted-foreground")),
                )
                .child(turn(|w| w.newer, |page, _| page == 0, |page| page - 1))
                .child(turn(
                    |w| w.older,
                    |page, pages| page + 1 >= pages,
                    |page| page + 1,
                ))
        })
    });

    view()
        .app_class(cls("gap-4"))
        .child(dynamic(move || {
            let (locale, convention) = (locale.get(), convention());
            snapshot.with(|s| {
                view()
                    .app_class(cls("gap-2"))
                    .child(caption(s.currency.clone()))
                    .child(figures(s, locale, convention))
            })
        }))
        .child(dynamic(move || {
            let (locale, convention) = (locale.get(), convention());
            snapshot.with(|s| match backtest_curve(s) {
                Ok(curve) => {
                    let held = selected.get().and_then(|id| {
                        let trade = s.trades.iter().find(|t| t.id == id)?;
                        trade_span(&curve.dates, trade)
                    });
                    curves(
                        &curve,
                        s.initial_capital,
                        s.decimals,
                        held,
                        locale,
                        convention,
                        label.get(),
                    )
                    .into_element()
                }
                Err(_) => value_text(NO_VALUE.to_owned(), FIGURE, locale).into_element(),
            })
        }))
        .child(view().app_class(cls("gap-2")).child(table).child(pager))
}
