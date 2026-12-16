//! `<NewsflashTimeline>`, `<UnusualMoveFeed>`, and `<MarketTickerStrip>`: Phase 3 7×24
//! fixed-income newsflash timeline, intraday unusual bond-movement feed, and horizontal benchmark
//! & alert ticker strip.

use nsh_core::prelude::*;

use super::labels::bond_labels;
use super::spec::{
    MarketTickerSnapshot, NewsflashDayGroup, NewsflashItem, NewsflashSnapshot, TickerBenchmarkItem,
    UnusualMoveKind, UnusualMoveSnapshot,
};
use super::{bond_chip, bond_price_text, unusual_move_class};
use crate::base::{Locale, PriceConvention, Tone, direction_class, missing_value, segmented};
use crate::cards::common::{caption, classes, cls, value_text};
use crate::cards::data::price_text;
use crate::core::format::{Direction, NO_VALUE, format_fixed};

const FILTER_ALL: usize = 0;
const FILTER_IMPORTANT: usize = 1;

// -----------------------------------------------------------------------------
// Pure helpers
// -----------------------------------------------------------------------------

/// Filters day-grouped newsflash entries, keeping only important items when `important_only` is
/// `true` and dropping empty day groups.
#[must_use]
pub fn filtered_groups(
    groups: &[NewsflashDayGroup],
    important_only: bool,
) -> Vec<(&str, Vec<&NewsflashItem>)> {
    groups
        .iter()
        .filter_map(|group| {
            let items: Vec<&NewsflashItem> = group
                .items
                .iter()
                .filter(|item| !important_only || item.important)
                .collect();
            (!items.is_empty()).then_some((group.day_label.as_str(), items))
        })
        .collect()
}

/// Counts `(total_items, important_items)` across all newsflash day groups.
#[must_use]
pub fn newsflash_counts(groups: &[NewsflashDayGroup]) -> (usize, usize) {
    let mut total = 0usize;
    let mut important = 0usize;
    for group in groups {
        total += group.items.len();
        important += group.items.iter().filter(|item| item.important).count();
    }
    (total, important)
}

/// Toggles the expanded newsflash item key: pressing the already-expanded item collapses it,
/// while pressing another item expands that item instead.
#[must_use]
pub fn toggle_expanded(
    current: Option<(usize, usize, usize)>,
    key: (usize, usize, usize),
) -> Option<(usize, usize, usize)> {
    if current == Some(key) {
        None
    } else {
        Some(key)
    }
}

/// Formats an intraday unusual bond move label and signed percentage in `locale` (e.g.
/// `Amplitude 4.20%`, `Rise +2.50%`, `Fall −3.10%`), or [`NO_VALUE`] when `value_percent` is
/// non-finite.
#[must_use]
pub fn format_unusual_move(kind: UnusualMoveKind, value_percent: f64, locale: Locale) -> String {
    if !value_percent.is_finite() {
        return NO_VALUE.to_owned();
    }
    let w = bond_labels(locale);
    let l = locale.format();
    let magnitude = value_percent.abs();
    match kind {
        UnusualMoveKind::Amplitude => {
            format!(
                "{} {}%",
                w.amplitude,
                format_fixed(Some(magnitude), 2, false, l)
            )
        }
        UnusualMoveKind::Rise => {
            format!("{} {}%", w.rise, format_fixed(Some(magnitude), 2, true, l))
        }
        UnusualMoveKind::Fall => {
            format!("{} {}%", w.fall, format_fixed(Some(-magnitude), 2, true, l))
        }
    }
}

/// Formats a benchmark quote level keeping its given significant digits, or [`NO_VALUE`] when
/// non-finite.
#[must_use]
pub fn format_benchmark_price(price: f64, locale: Locale) -> String {
    if !price.is_finite() {
        return NO_VALUE.to_owned();
    }
    price_text(Some(price), locale)
}

/// Formats a signed benchmark level change using Unicode minus `−`, or [`NO_VALUE`] when missing
/// or non-finite.
#[must_use]
pub fn format_signed_change(value: Option<f64>, locale: Locale) -> String {
    let Some(v) = value.filter(|v| v.is_finite()) else {
        return NO_VALUE.to_owned();
    };
    if v > 0.0 {
        format!("+{}", price_text(Some(v), locale))
    } else if v < 0.0 {
        format!("−{}", price_text(Some(v.abs()), locale))
    } else {
        price_text(Some(0.0), locale)
    }
}

/// Formats a signed benchmark percentage change to two decimal places (`+1.25%`, `−0.40%`,
/// `0.00%`), or [`NO_VALUE`] when missing or non-finite.
#[must_use]
pub fn format_signed_change_percent(value: Option<f64>, locale: Locale) -> String {
    let Some(v) = value.filter(|v| v.is_finite()) else {
        return NO_VALUE.to_owned();
    };
    format!("{}%", format_fixed(Some(v), 2, true, locale.format()))
}

/// Resolves a benchmark quote's semantic [`Direction`] from its finite `change` or
/// `change_percent`, returning `None` when neither is present and finite.
#[must_use]
pub fn benchmark_direction(item: &TickerBenchmarkItem) -> Option<Direction> {
    let value = item
        .change
        .filter(|v| v.is_finite())
        .or_else(|| item.change_percent.filter(|v| v.is_finite()))?;
    Some(if value > 0.0 {
        Direction::Up
    } else if value < 0.0 {
        Direction::Down
    } else {
        Direction::Flat
    })
}

/// Resolves the active alert index against `len`, wrapping out-of-range indices if the alert list
/// shrinks. Returns `None` when `len == 0`.
#[must_use]
pub const fn active_ticker_index(current: usize, len: usize) -> Option<usize> {
    if len == 0 { None } else { Some(current % len) }
}

/// Advances the alert ticker index by one, wrapping from `len - 1` back to `0`.
#[must_use]
pub const fn next_ticker_index(current: usize, len: usize) -> usize {
    if len <= 1 {
        0
    } else {
        let idx = current % len;
        if idx + 1 >= len { 0 } else { idx + 1 }
    }
}

/// Steps the alert ticker index backward by one, wrapping from `0` to `len - 1`.
#[must_use]
pub const fn prev_ticker_index(current: usize, len: usize) -> usize {
    if len <= 1 {
        0
    } else {
        let idx = current % len;
        if idx == 0 { len - 1 } else { idx - 1 }
    }
}

/// Formats the 1-based ticker position indicator (`1/3`), or [`NO_VALUE`] when `len == 0`.
#[must_use]
pub fn format_ticker_position(index: usize, len: usize) -> String {
    match active_ticker_index(index, len) {
        Some(active) => format!("{}/{len}", active + 1),
        None => NO_VALUE.to_owned(),
    }
}

// -----------------------------------------------------------------------------
// Shared view helpers
// -----------------------------------------------------------------------------

/// Renders a value with a dynamic class string, marking [`NO_VALUE`] with [`missing_value`] and
/// screen-reader spoken text.
fn styled_value(content: String, class: String, locale: Locale) -> Text {
    let spoken = locale.spoken(&content);
    let blank = content == NO_VALUE;
    let mut t = text(content).app_class(classes(class));
    if blank {
        t = missing_value(t, locale.no_value());
    }
    match spoken {
        Some(label) => t.label(label),
        None => t,
    }
}

/// Renders a tabular timestamp string, falling back to [`NO_VALUE`] / [`missing_value`] when
/// blank.
fn time_label(raw: &str, color_class: &'static str, locale: Locale) -> Text {
    let trimmed = raw.trim();
    let content = if trimmed.is_empty() {
        NO_VALUE.to_owned()
    } else {
        trimmed.to_owned()
    };
    styled_value(
        content,
        format!("text-xs font-medium tabular-nums {color_class}"),
        locale,
    )
    .number_of_lines(1)
}

/// Renders a compact muted empty-state placeholder using the locale's empty label.
fn empty_state(locale: Locale) -> View {
    view()
        .app_class(cls("items-center rounded-lg bg-muted px-3 py-4"))
        .child(text(bond_labels(locale).empty).app_class(cls("text-xs text-muted-foreground")))
}

/// Renders a date/day section header pill in tabular figures.
fn section_header(label: &str) -> View {
    view()
        .app_class(cls("self-start rounded-md bg-muted px-2 py-0.5"))
        .child(
            text(label.to_owned())
                .number_of_lines(1)
                .app_class(cls("text-xs font-semibold tabular-nums text-foreground")),
        )
}

/// Maps a semantic move text token returned by [`unusual_move_class`] to its tinted pill
/// background token.
fn unusual_move_tint(color_class: &'static str) -> &'static str {
    match color_class {
        "text-price-up" => "bg-price-up/15",
        "text-price-down" => "bg-price-down/15",
        "text-warning" => "bg-warning/15",
        _ => "bg-muted",
    }
}

/// Maps an unusual move's semantic text token to its matching timeline dot background token.
fn unusual_move_dot_class(kind: UnusualMoveKind, convention: PriceConvention) -> &'static str {
    match unusual_move_class(kind, convention) {
        "text-price-up" => "bg-price-up",
        "text-price-down" => "bg-price-down",
        "text-warning" => "bg-warning",
        _ => "bg-muted-foreground",
    }
}

/// Renders a compact semantic pill showing the formatted unusual bond move with `tabular-nums`,
/// colored via [`unusual_move_class`].
fn unusual_move_pill(
    kind: UnusualMoveKind,
    value_percent: f64,
    locale: Locale,
    convention: PriceConvention,
) -> View {
    let move_text = format_unusual_move(kind, value_percent, locale);
    let (color_class, tint) = if move_text == NO_VALUE {
        ("text-muted-foreground", "bg-muted")
    } else {
        let ink = unusual_move_class(kind, convention);
        (ink, unusual_move_tint(ink))
    };
    view()
        .app_class(classes(format!(
            "shrink-0 self-start rounded-md px-2 py-0.5 {tint}"
        )))
        .child(
            styled_value(
                move_text,
                format!("text-xs font-medium tabular-nums {color_class}"),
                locale,
            )
            .number_of_lines(1),
        )
}

// -----------------------------------------------------------------------------
// 1. NewsflashTimeline
// -----------------------------------------------------------------------------

/// The props of [`NewsflashTimeline`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NewsflashTimelineProps {
    /// The day-grouped 7×24 newsflash timeline, as the data tool returned it.
    pub snapshot: Prop<NewsflashSnapshot>,
    /// The language of the chrome (English by default); headlines stay in the tool's words.
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// A 7×24 fixed-income newsflash timeline with an `All` / `Important only` segmented filter,
/// day-grouped sections, a left vertical timeline rail with status dots, press-to-expand
/// summaries, tag chips, and source captions.
#[component]
pub fn NewsflashTimeline(props: NewsflashTimelineProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let filter = signal(FILTER_ALL);
    let expanded = signal(None::<(usize, usize, usize)>);

    let switch = dynamic(move || {
        let w = bond_labels(props.locale.get());
        props.snapshot.with(|s| {
            let (total, important) = newsflash_counts(&s.groups);
            segmented(
                [
                    (FILTER_ALL, SharedString::from(format!("{} {total}", w.all))),
                    (
                        FILTER_IMPORTANT,
                        SharedString::from(format!("{} {important}", w.important_only)),
                    ),
                ],
                filter,
            )
        })
    });

    let list = dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);
        let mode = filter.get().min(FILTER_IMPORTANT);
        let important_only = mode == FILTER_IMPORTANT;
        let active_expanded = expanded.get();

        props.snapshot.with(|s| {
            let groups = filtered_groups(&s.groups, important_only);
            if groups.is_empty() {
                return empty_state(locale);
            }

            let sections = groups
                .into_iter()
                .enumerate()
                .map(|(group_idx, (day_label, items))| {
                    let count = items.len();
                    let rows = items
                        .into_iter()
                        .enumerate()
                        .map(|(item_idx, item)| {
                            let is_last = item_idx + 1 == count;
                            let key = (mode, group_idx, item_idx);
                            let summary = item
                                .summary
                                .as_deref()
                                .map(str::trim)
                                .filter(|text| !text.is_empty());
                            let has_summary = summary.is_some();
                            let is_expanded = has_summary && active_expanded == Some(key);

                            let dot_class = if item.important {
                                "bg-warning"
                            } else {
                                "bg-muted-foreground"
                            };
                            let time_ink = if item.important {
                                "text-warning"
                            } else {
                                "text-muted-foreground"
                            };

                            let rail = view()
                                .app_class(cls("w-3 shrink-0 items-center self-stretch"))
                                .child(view().app_class(classes(format!(
                                    "mt-1 h-2 w-2 shrink-0 rounded-full {dot_class}"
                                ))))
                                .child(view().app_class(cls("mt-1 w-px flex-1 bg-border")));

                            let meta = view()
                                .app_class(cls("flex-row items-center justify-between gap-2"))
                                .child(
                                    view()
                                        .app_class(cls("flex-row items-center gap-2"))
                                        .child(time_label(&item.time, time_ink, locale))
                                        .children(
                                            item.important
                                                .then(|| bond_chip(w.important, Tone::Warning)),
                                        ),
                                )
                                .children(has_summary.then(|| {
                                    text(if is_expanded { "▾" } else { "▸" })
                                        .app_class(cls("text-xs text-muted-foreground"))
                                }));

                            let tag_chips: Vec<View> = item
                                .tags
                                .as_ref()
                                .into_iter()
                                .flat_map(|tags| tags.iter())
                                .filter_map(|tag| {
                                    let trimmed = tag.trim();
                                    (!trimmed.is_empty())
                                        .then(|| bond_chip(trimmed.to_owned(), Tone::Neutral))
                                })
                                .collect();
                            let source = item
                                .source
                                .as_deref()
                                .map(str::trim)
                                .filter(|src| !src.is_empty())
                                .map(|src| caption((w.source_prefix)(src)));
                            let footer = (!tag_chips.is_empty() || source.is_some()).then(|| {
                                view()
                                    .app_class(cls(
                                        "flex-row flex-wrap items-center gap-1.5 pt-0.5",
                                    ))
                                    .children(tag_chips)
                                    .children(source)
                            });

                            let content_class = if is_last {
                                "min-w-0 flex-1 gap-1 pb-2"
                            } else {
                                "min-w-0 flex-1 gap-1 border-b border-border pb-3 mb-2"
                            };
                            let content = view()
                                .app_class(cls(content_class))
                                .child(meta)
                                .child(
                                    text(item.title.clone())
                                        .app_class(cls("text-sm font-semibold text-foreground")),
                                )
                                .children(summary.filter(|_| is_expanded).map(|body| {
                                    text(body.to_owned())
                                        .app_class(cls("text-xs text-muted-foreground"))
                                }))
                                .children(footer);

                            let mut row = view()
                                .app_class(cls(if has_summary {
                                    "flex-row gap-3 rounded-md hover:bg-accent"
                                } else {
                                    "flex-row gap-3"
                                }))
                                .child(rail)
                                .child(content);
                            if has_summary {
                                row = row
                                    .role(AccessibilityRole::Button)
                                    .accessible(true)
                                    .on_press(move |_: &PressEvent| {
                                        expanded.set(toggle_expanded(expanded.get(), key));
                                    });
                            }
                            row
                        })
                        .collect::<Vec<_>>();

                    view()
                        .app_class(cls("gap-2"))
                        .child(section_header(day_label))
                        .child(view().children(rows))
                })
                .collect::<Vec<_>>();

            view().app_class(cls("gap-3")).children(sections)
        })
    });

    view().app_class(cls("gap-3")).child(switch).child(list)
}

// -----------------------------------------------------------------------------
// 2. UnusualMoveFeed
// -----------------------------------------------------------------------------

/// The props of [`UnusualMoveFeed`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UnusualMoveFeedProps {
    /// The date-grouped unusual bond move feed, as the data tool returned it.
    pub snapshot: Prop<UnusualMoveSnapshot>,
    /// The language of the chrome and figures (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// Date-grouped intraday unusual bond-movement feed showing a left time rail, bond name, optional
/// issuer and price, and a semantic move pill (`Amplitude`, `Rise`, or `Fall`) colored via
/// [`unusual_move_class`].
#[component]
pub fn UnusualMoveFeed(props: UnusualMoveFeedProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = bond_labels(locale);

        props.snapshot.with(|s| {
            let non_empty_groups: Vec<_> = s
                .groups
                .iter()
                .filter(|group| !group.items.is_empty())
                .collect();
            if non_empty_groups.is_empty() {
                return empty_state(locale);
            }

            let sections = non_empty_groups
                .into_iter()
                .map(|group| {
                    let count = group.items.len();
                    let rows = group
                        .items
                        .iter()
                        .enumerate()
                        .map(|(idx, item)| {
                            let is_last = idx + 1 == count;
                            let dot_class = unusual_move_dot_class(item.kind, convention);

                            let rail = view()
                                .app_class(cls(
                                    "w-12 shrink-0 items-center self-stretch gap-1 pt-0.5",
                                ))
                                .child(view().app_class(classes(format!(
                                    "h-2 w-2 shrink-0 rounded-full {dot_class}"
                                ))))
                                .child(time_label(&item.time, "text-muted-foreground", locale))
                                .child(view().app_class(cls("w-px flex-1 bg-border")));

                            let issuer = item
                                .issuer
                                .as_deref()
                                .map(str::trim)
                                .filter(|name| !name.is_empty())
                                .map(|name| {
                                    text(name.to_owned())
                                        .number_of_lines(1)
                                        .app_class(cls("text-xs text-muted-foreground"))
                                });

                            let price_row = item.price.map(|p| {
                                let formatted = bond_price_text(Some(p), locale);
                                view()
                                    .app_class(cls("flex-row items-baseline gap-1"))
                                    .child(caption(w.price))
                                    .child(
                                        value_text(
                                            formatted,
                                            "text-xs font-medium tabular-nums text-foreground",
                                            locale,
                                        )
                                        .number_of_lines(1),
                                    )
                            });

                            let body_class = if is_last {
                                "min-w-0 flex-1 flex-row items-start justify-between gap-2 pb-2"
                            } else {
                                "min-w-0 flex-1 flex-row items-start justify-between gap-2 border-b border-border pb-3 mb-2"
                            };
                            let body = view()
                                .app_class(cls(body_class))
                                .child(
                                    view()
                                        .app_class(cls("min-w-0 flex-1 gap-0.5"))
                                        .child(
                                            text(item.bond_name.clone())
                                                .number_of_lines(1)
                                                .app_class(cls(
                                                    "text-sm font-semibold text-foreground",
                                                )),
                                        )
                                        .children(issuer),
                                )
                                .child(
                                    view()
                                        .app_class(cls("shrink-0 items-end gap-1"))
                                        .child(unusual_move_pill(
                                            item.kind,
                                            item.value_percent,
                                            locale,
                                            convention,
                                        ))
                                        .children(price_row),
                                );

                            view().app_class(cls("flex-row gap-2")).child(rail).child(body)
                        })
                        .collect::<Vec<_>>();

                    view()
                        .app_class(cls("gap-2"))
                        .child(section_header(&group.date_label))
                        .child(view().children(rows))
                })
                .collect::<Vec<_>>();

            view().app_class(cls("gap-3")).children(sections)
        })
    })
}

// -----------------------------------------------------------------------------
// 3. MarketTickerStrip
// -----------------------------------------------------------------------------

/// The props of [`MarketTickerStrip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MarketTickerStripProps {
    /// The benchmark quotes and intraday unusual-move alerts, as the data tool returned them.
    pub snapshot: Prop<MarketTickerSnapshot>,
    /// The language of the chrome and figures (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// Renders one compact benchmark KPI tile inside the horizontal benchmark strip.
fn benchmark_tile(item: &TickerBenchmarkItem, locale: Locale, convention: PriceConvention) -> View {
    let price_str = format_benchmark_price(item.price, locale);
    let ink = direction_class(benchmark_direction(item), convention);
    let has_change = item.change.is_some();
    let has_percent = item.change_percent.is_some();

    let delta_row = if has_change || has_percent {
        view()
            .app_class(cls("flex-row items-baseline gap-1.5"))
            .children(has_change.then(|| {
                styled_value(
                    format_signed_change(item.change, locale),
                    format!("text-xs font-medium tabular-nums {ink}"),
                    locale,
                )
                .number_of_lines(1)
            }))
            .children(has_percent.then(|| {
                styled_value(
                    format_signed_change_percent(item.change_percent, locale),
                    format!("text-xs font-medium tabular-nums {ink}"),
                    locale,
                )
                .number_of_lines(1)
            }))
    } else {
        view().app_class(cls("flex-row items-baseline")).child(
            value_text(
                NO_VALUE.to_owned(),
                "text-xs font-medium tabular-nums text-muted-foreground",
                locale,
            )
            .number_of_lines(1),
        )
    };

    view()
        .app_class(cls("min-w-36 shrink-0 gap-1 rounded-lg bg-muted px-3 py-2"))
        .child(
            text(item.name.clone())
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground")),
        )
        .child(
            value_text(
                price_str,
                "text-base font-semibold tabular-nums text-foreground",
                locale,
            )
            .number_of_lines(1),
        )
        .child(delta_row)
}

/// Horizontal scrollable strip of benchmark KPI tiles paired with a pressable intraday alert
/// ticker bar that cycles through unusual bond moves.
#[component]
pub fn MarketTickerStrip(props: MarketTickerStripProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let alert_index = signal(0usize);

    let benchmarks = dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = bond_labels(locale);
        props.snapshot.with(|s| {
            if s.benchmarks.is_empty() && s.alerts.is_empty() {
                return empty_state(locale);
            }
            if s.benchmarks.is_empty() {
                return view();
            }
            let tiles = s
                .benchmarks
                .iter()
                .map(|item| benchmark_tile(item, locale, convention))
                .collect::<Vec<_>>();
            view()
                .app_class(cls("gap-1.5"))
                .child(caption(w.benchmarks))
                .child(
                    scroll()
                        .horizontal()
                        .child(view().app_class(cls("flex-row gap-2")).children(tiles)),
                )
        })
    });

    let ticker = dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = bond_labels(locale);
        let current = alert_index.get();

        props.snapshot.with(|s| {
            let count = s.alerts.len();
            let Some(active) = active_ticker_index(current, count) else {
                return view();
            };
            let alert = &s.alerts[active];
            let position = format_ticker_position(active, count);

            let mut alert_body = view()
                .app_class(cls("min-w-0 flex-1 flex-row items-center gap-2"))
                .child(bond_chip(w.alerts, Tone::Primary))
                .child(
                    text(alert.bond_name.clone())
                        .number_of_lines(1)
                        .app_class(cls("min-w-0 flex-1 text-sm font-medium text-foreground")),
                )
                .child(unusual_move_pill(
                    alert.kind,
                    alert.value_percent,
                    locale,
                    convention,
                ));

            if count > 1 {
                alert_body = alert_body
                    .role(AccessibilityRole::Button)
                    .accessible(true)
                    .on_press(move |_: &PressEvent| {
                        alert_index.set(next_ticker_index(alert_index.get(), count));
                    });
            }

            let controls = if count > 1 {
                view()
                    .app_class(cls("shrink-0 flex-row items-center gap-1"))
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .accessible(true)
                            .on_press(move |_: &PressEvent| {
                                alert_index.set(prev_ticker_index(alert_index.get(), count));
                            })
                            .app_class(cls("rounded-md px-1.5 py-0.5 hover:bg-accent"))
                            .child(
                                text("‹")
                                    .app_class(cls("text-xs font-medium text-muted-foreground")),
                            ),
                    )
                    .child(
                        text(position)
                            .number_of_lines(1)
                            .app_class(cls("text-xs tabular-nums text-muted-foreground")),
                    )
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .accessible(true)
                            .on_press(move |_: &PressEvent| {
                                alert_index.set(next_ticker_index(alert_index.get(), count));
                            })
                            .app_class(cls("rounded-md px-1.5 py-0.5 hover:bg-accent"))
                            .child(
                                text("›")
                                    .app_class(cls("text-xs font-medium text-muted-foreground")),
                            ),
                    )
            } else {
                view().app_class(cls("shrink-0")).child(
                    text(position)
                        .number_of_lines(1)
                        .app_class(cls("text-xs tabular-nums text-muted-foreground")),
                )
            };

            let bar = view()
                .app_class(cls(
                    "flex-row items-center gap-2 rounded-lg border border-border bg-card px-3 py-2",
                ))
                .child(alert_body)
                .child(controls);

            if s.benchmarks.is_empty() {
                bar
            } else {
                view().app_class(cls("pt-2")).child(bar)
            }
        })
    });

    view().child(benchmarks).child(ticker)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_newsflash_item(id: &'static str, important: bool) -> NewsflashItem {
        NewsflashItem {
            id: id.into(),
            time: "09:30".into(),
            title: format!("Headline {id}").into(),
            summary: Some(format!("Summary for {id}").into()),
            source: Some("Duration Wire".into()),
            important,
            tags: Some(vec!["Rates".into()]),
        }
    }

    #[test]
    fn filtered_groups_handles_all_important_only_and_empty_days() {
        let groups = vec![
            NewsflashDayGroup {
                day_label: "2026-04-17".into(),
                items: vec![
                    sample_newsflash_item("1", true),
                    sample_newsflash_item("2", false),
                ],
            },
            NewsflashDayGroup {
                day_label: "2026-04-16".into(),
                items: vec![sample_newsflash_item("3", false)],
            },
            NewsflashDayGroup {
                day_label: "2026-04-15".into(),
                items: Vec::new(),
            },
            NewsflashDayGroup {
                day_label: "2026-04-14".into(),
                items: vec![sample_newsflash_item("4", true)],
            },
        ];

        assert_eq!(newsflash_counts(&groups), (4, 2));

        let all = filtered_groups(&groups, false);
        assert_eq!(all.len(), 3);
        assert_eq!(all[0].0, "2026-04-17");
        assert_eq!(all[0].1.len(), 2);
        assert_eq!(all[1].0, "2026-04-16");
        assert_eq!(all[1].1.len(), 1);
        assert_eq!(all[2].0, "2026-04-14");
        assert_eq!(all[2].1.len(), 1);

        let important = filtered_groups(&groups, true);
        assert_eq!(important.len(), 2);
        assert_eq!(important[0].0, "2026-04-17");
        assert_eq!(important[0].1.len(), 1);
        assert_eq!(important[0].1[0].id.as_str(), "1");
        assert_eq!(important[1].0, "2026-04-14");
        assert_eq!(important[1].1[0].id.as_str(), "4");

        let no_important = vec![NewsflashDayGroup {
            day_label: "2026-04-16".into(),
            items: vec![sample_newsflash_item("3", false)],
        }];
        assert!(filtered_groups(&no_important, true).is_empty());
    }

    #[test]
    fn toggle_expanded_switches_and_collapses() {
        let first = (FILTER_ALL, 0, 0);
        let second = (FILTER_ALL, 0, 1);
        assert_eq!(toggle_expanded(None, first), Some(first));
        assert_eq!(toggle_expanded(Some(first), second), Some(second));
        assert_eq!(toggle_expanded(Some(second), second), None);
    }

    #[test]
    fn format_unusual_move_covers_kinds_locales_and_non_finite() {
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Amplitude, 4.2, Locale::En),
            "Amplitude 4.20%"
        );
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Amplitude, -4.2, Locale::En),
            "Amplitude 4.20%"
        );
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Rise, 2.5, Locale::En),
            "Rise +2.50%"
        );
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Fall, 3.1, Locale::En),
            "Fall −3.10%"
        );
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Fall, -3.1, Locale::En),
            "Fall −3.10%"
        );
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Rise, 0.0, Locale::En),
            "Rise 0.00%"
        );
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Fall, -0.0, Locale::En),
            "Fall 0.00%"
        );

        assert_eq!(
            format_unusual_move(UnusualMoveKind::Amplitude, 3.5, Locale::ZhHans),
            "振幅 3.50%"
        );
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Rise, 2.15, Locale::ZhHans),
            "急涨 +2.15%"
        );
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Fall, 1.8, Locale::ZhHans),
            "急跌 −1.80%"
        );
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Rise, 2.15, Locale::ZhHant),
            "急漲 +2.15%"
        );
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Amplitude, 3.5, Locale::ZhHk),
            "波幅 3.50%"
        );
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Rise, 2.15, Locale::ZhHk),
            "急升 +2.15%"
        );
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Fall, 1.8, Locale::ZhHk),
            "急跌 −1.80%"
        );

        assert_eq!(
            format_unusual_move(UnusualMoveKind::Amplitude, f64::NAN, Locale::En),
            NO_VALUE
        );
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Rise, f64::INFINITY, Locale::ZhHans),
            NO_VALUE
        );
        assert_eq!(
            format_unusual_move(UnusualMoveKind::Fall, f64::NEG_INFINITY, Locale::ZhHk),
            NO_VALUE
        );
    }

    #[test]
    fn unusual_move_visual_tokens_follow_price_convention() {
        assert_eq!(
            unusual_move_dot_class(UnusualMoveKind::Rise, PriceConvention::GreenUp),
            "bg-price-up"
        );
        assert_eq!(
            unusual_move_dot_class(UnusualMoveKind::Rise, PriceConvention::RedUp),
            "bg-price-down"
        );
        assert_eq!(
            unusual_move_dot_class(UnusualMoveKind::Fall, PriceConvention::GreenUp),
            "bg-price-down"
        );
        assert_eq!(
            unusual_move_dot_class(UnusualMoveKind::Fall, PriceConvention::RedUp),
            "bg-price-up"
        );
        assert_eq!(
            unusual_move_dot_class(UnusualMoveKind::Amplitude, PriceConvention::GreenUp),
            "bg-warning"
        );
        assert_eq!(unusual_move_tint("text-price-up"), "bg-price-up/15");
        assert_eq!(unusual_move_tint("text-price-down"), "bg-price-down/15");
        assert_eq!(unusual_move_tint("text-warning"), "bg-warning/15");
        assert_eq!(unusual_move_tint("text-muted-foreground"), "bg-muted");
    }

    #[test]
    fn ticker_cycling_wraps_forward_backward_and_handles_edge_lengths() {
        assert_eq!(active_ticker_index(0, 0), None);
        assert_eq!(next_ticker_index(0, 0), 0);
        assert_eq!(prev_ticker_index(0, 0), 0);
        assert_eq!(format_ticker_position(0, 0), NO_VALUE);

        assert_eq!(active_ticker_index(0, 1), Some(0));
        assert_eq!(next_ticker_index(0, 1), 0);
        assert_eq!(prev_ticker_index(0, 1), 0);
        assert_eq!(format_ticker_position(0, 1), "1/1");

        assert_eq!(next_ticker_index(0, 3), 1);
        assert_eq!(next_ticker_index(1, 3), 2);
        assert_eq!(next_ticker_index(2, 3), 0);
        assert_eq!(prev_ticker_index(0, 3), 2);
        assert_eq!(prev_ticker_index(2, 3), 1);
        assert_eq!(prev_ticker_index(1, 3), 0);

        // Out-of-bounds index after alerts list shrinks wraps safely.
        assert_eq!(active_ticker_index(5, 3), Some(2));
        assert_eq!(next_ticker_index(5, 3), 0);
        assert_eq!(prev_ticker_index(5, 3), 1);
        assert_eq!(format_ticker_position(5, 3), "3/3");
    }

    #[test]
    fn benchmark_formatting_and_direction_handle_signs_and_missing() {
        assert_eq!(format_benchmark_price(4.285, Locale::En), "4.285");
        assert_eq!(format_benchmark_price(19420.5, Locale::En), "19,420.5");
        assert_eq!(format_benchmark_price(f64::NAN, Locale::En), NO_VALUE);
        assert_eq!(format_benchmark_price(f64::INFINITY, Locale::En), NO_VALUE);

        assert_eq!(format_signed_change(Some(0.035), Locale::En), "+0.035");
        assert_eq!(format_signed_change(Some(-0.12), Locale::En), "−0.12");
        assert_eq!(format_signed_change(Some(1250.5), Locale::En), "+1,250.5");
        assert_eq!(format_signed_change(Some(0.0), Locale::En), "0");
        assert_eq!(format_signed_change(Some(-0.0), Locale::En), "0");
        assert_eq!(format_signed_change(None, Locale::En), NO_VALUE);
        assert_eq!(format_signed_change(Some(f64::NAN), Locale::En), NO_VALUE);

        assert_eq!(
            format_signed_change_percent(Some(1.25), Locale::En),
            "+1.25%"
        );
        assert_eq!(
            format_signed_change_percent(Some(-0.4), Locale::ZhHans),
            "−0.40%"
        );
        assert_eq!(
            format_signed_change_percent(Some(-0.001), Locale::En),
            "0.00%"
        );
        assert_eq!(format_signed_change_percent(None, Locale::En), NO_VALUE);
        assert_eq!(
            format_signed_change_percent(Some(f64::INFINITY), Locale::En),
            NO_VALUE
        );

        let up = TickerBenchmarkItem {
            name: "US 10Y".into(),
            price: 4.285,
            change: Some(0.045),
            change_percent: Some(1.06),
        };
        assert_eq!(benchmark_direction(&up), Some(Direction::Up));

        let fallback_down = TickerBenchmarkItem {
            name: "CGB 10Y".into(),
            price: 2.31,
            change: None,
            change_percent: Some(-0.85),
        };
        assert_eq!(benchmark_direction(&fallback_down), Some(Direction::Down));

        let flat = TickerBenchmarkItem {
            name: "Bund 10Y".into(),
            price: 2.45,
            change: Some(0.0),
            change_percent: None,
        };
        assert_eq!(benchmark_direction(&flat), Some(Direction::Flat));

        let missing = TickerBenchmarkItem {
            name: "JGB 10Y".into(),
            price: 1.05,
            change: Some(f64::NAN),
            change_percent: None,
        };
        assert_eq!(benchmark_direction(&missing), None);
    }
}
