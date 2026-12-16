//! Fixed-income credit event, primary-market pipeline, tender offer, and underwriter league table
//! cards: [`DefaultBondCard`], [`NewIssueCard`], [`BondOfferCard`], and [`LeagueTable`].

use nsh_core::prelude::*;

use super::labels::bond_labels;
use super::spec::{
    BondOfferItem, BondOfferSnapshot, DefaultBondItem, DefaultBondSnapshot, LeagueTableRow,
    LeagueTableSnapshot, NewIssueItem, NewIssueSnapshot,
};
use super::{bond_chip, bond_fixed_text, bond_price_text, rating_tone};
use crate::base::{Locale, PriceConvention, Tone, direction_class, share_bar};
use crate::cards::common::{caption, classes, cls, value_text};
use crate::cards::data::currency_text;
use crate::core::format::{Delta, Direction, NO_VALUE, format_fixed, format_number};

// -----------------------------------------------------------------------------
// Shared pure helpers
// -----------------------------------------------------------------------------

fn opt_text(raw: Option<&str>) -> String {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(|| NO_VALUE.to_owned(), str::to_owned)
}

/// Maps a primary-market issue or tender-offer status label to a semantic badge [`Tone`].
#[must_use]
pub fn status_tone(status: &str) -> Tone {
    let lower = status.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return Tone::Outline;
    }
    if lower.contains("open")
        || lower.contains("active")
        || lower.contains("pricing")
        || lower.contains("book")
        || lower.contains("live")
        || status.contains("发行中")
        || status.contains("發行中")
        || status.contains("定价")
        || status.contains("定價")
        || status.contains("进行中")
        || status.contains("進行中")
    {
        return Tone::Primary;
    }
    if lower.contains("pending")
        || lower.contains("upcoming")
        || lower.contains("extended")
        || lower.contains("alert")
        || status.contains("待发")
        || status.contains("待發")
        || status.contains("延期")
        || status.contains("即将")
        || status.contains("即將")
    {
        return Tone::Warning;
    }
    if lower.contains("closed")
        || lower.contains("completed")
        || lower.contains("settled")
        || lower.contains("issued")
        || lower.contains("priced")
        || status.contains("已发")
        || status.contains("已發")
        || status.contains("已上市")
        || status.contains("已完成")
        || status.contains("已结束")
        || status.contains("已結束")
    {
        return Tone::Neutral;
    }
    Tone::Outline
}

/// Formats an optional monetary amount paired with an optional currency code, returning
/// [`NO_VALUE`] when `amount` is missing or non-finite.
#[must_use]
pub fn format_amount_with_currency(
    amount: Option<f64>,
    currency: Option<&str>,
    locale: Locale,
) -> String {
    let Some(v) = amount.filter(|v| v.is_finite()) else {
        return NO_VALUE.to_owned();
    };
    let formatted = currency_text(Some(v), locale);
    match currency.map(str::trim).filter(|c| !c.is_empty()) {
        Some(cur) => format!("{formatted} {cur}"),
        None => formatted,
    }
}

/// Combines a primary-market issue `scale` string with its optional `currency` code without
/// duplicating the currency if `scale` already contains it.
#[must_use]
pub fn format_scale_text(scale: Option<&str>, currency: Option<&str>) -> String {
    let Some(s) = scale.map(str::trim).filter(|s| !s.is_empty()) else {
        return NO_VALUE.to_owned();
    };
    match currency.map(str::trim).filter(|c| !c.is_empty()) {
        Some(cur) if !s.to_ascii_uppercase().contains(&cur.to_ascii_uppercase()) => {
            format!("{s} {cur}")
        }
        _ => s.to_owned(),
    }
}

/// Formats an offer start/end date window, returning `None` when both ends are blank.
#[must_use]
pub fn format_offer_window(start: Option<&str>, end: Option<&str>) -> Option<String> {
    let s = start.map(str::trim).filter(|v| !v.is_empty());
    let e = end.map(str::trim).filter(|v| !v.is_empty());
    match (s, e) {
        (Some(start), Some(end)) => Some(format!("{start} – {end}")),
        (Some(start), None) => Some(start.to_owned()),
        (None, Some(end)) => Some(end.to_owned()),
        (None, None) => None,
    }
}

/// Computes the signed difference `offer_price - mid_price` (in price points per 100 par) paired
/// with its semantic [`Direction`].
#[must_use]
pub fn offer_vs_mid_delta(
    offer_price: Option<f64>,
    mid_price: Option<f64>,
    locale: Locale,
) -> Option<Delta> {
    let (Some(offer), Some(mid)) = (
        offer_price.filter(|v| v.is_finite()),
        mid_price.filter(|v| v.is_finite()),
    ) else {
        return None;
    };
    let diff = offer - mid;
    if !diff.is_finite() {
        return None;
    }
    let text = format_fixed(Some(diff), 3, true, locale.format());
    let direction = if text.starts_with('+') {
        Direction::Up
    } else if text.starts_with('−') {
        Direction::Down
    } else {
        Direction::Flat
    };
    Some(Delta {
        direction: Some(direction),
        text,
    })
}

/// Toggles an accordion's expanded item index: pressing the currently open item collapses it.
#[must_use]
pub const fn toggle_expanded(current: Option<usize>, index: usize) -> Option<usize> {
    match current {
        Some(open) if open == index => None,
        _ => Some(index),
    }
}

/// Computes the proportional `0.0..=100.0` bar width percentage for a league-table `score` against
/// `max_score`.
#[must_use]
pub fn league_bar_percent(score: f64, max_score: f64) -> f64 {
    if score.is_finite() && max_score.is_finite() && max_score > 0.0 && score > 0.0 {
        (score / max_score * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    }
}

fn metric_tile(label: &'static str, value: impl IntoElement) -> View {
    view()
        .app_class(cls("flex-1 basis-0 gap-1 rounded-lg bg-muted px-2.5 py-2"))
        .child(
            text(label)
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground")),
        )
        .child(value)
}

fn empty_state(label: &'static str) -> View {
    view()
        .app_class(cls("items-center py-4"))
        .child(text(label).app_class(cls("text-sm text-muted-foreground")))
}

// -----------------------------------------------------------------------------
// DefaultBondCard
// -----------------------------------------------------------------------------

/// The props of [`DefaultBondCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DefaultBondCardProps {
    /// Credit default bond list, as returned by the data tool.
    pub snapshot: Prop<DefaultBondSnapshot>,
    /// The display language (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

fn default_bond_item(
    idx: usize,
    item: &DefaultBondItem,
    is_open: bool,
    expanded: Signal<Option<usize>>,
    locale: Locale,
) -> View {
    let w = bond_labels(locale);
    let bond_type_chip = (!item.bond_type.trim().is_empty())
        .then(|| bond_chip(item.bond_type.clone(), Tone::Warning));
    let industry_chip =
        (!item.industry.trim().is_empty()).then(|| bond_chip(item.industry.clone(), Tone::Neutral));
    let isin_el = value_text(
        opt_text(Some(item.isin.as_str())),
        "text-xs tabular-nums text-muted-foreground",
        locale,
    )
    .number_of_lines(1);

    let header = view()
        .role(AccessibilityRole::Button)
        .accessible(true)
        .label(item.bond_name.clone())
        .on_press(move |_: &PressEvent| {
            expanded.set(toggle_expanded(expanded.get(), idx));
        })
        .app_class(cls("gap-1.5"))
        .child(
            view()
                .app_class(cls("flex-row items-start justify-between gap-2"))
                .child(
                    value_text(
                        opt_text(Some(item.bond_name.as_str())),
                        "min-w-0 flex-1 text-sm font-semibold text-foreground",
                        locale,
                    )
                    .number_of_lines(2),
                )
                .child(
                    text(if is_open { "▾" } else { "▸" })
                        .app_class(cls("shrink-0 text-xs text-muted-foreground")),
                ),
        )
        .child(
            view()
                .app_class(cls("flex-row flex-wrap items-center gap-1.5"))
                .child(isin_el)
                .children(bond_type_chip)
                .children(industry_chip),
        );

    let details = is_open.then(|| {
        let amount_str = format_amount_with_currency(item.amount, item.currency.as_deref(), locale);
        let progress = item
            .latest_progress
            .as_deref()
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(|p| {
                view()
                    .app_class(cls("gap-0.5 rounded-md bg-muted px-2.5 py-2"))
                    .child(
                        text(w.latest_progress)
                            .app_class(cls("text-xs font-medium text-muted-foreground")),
                    )
                    .child(text(p.to_owned()).app_class(cls("text-xs text-foreground")))
            });

        view()
            .app_class(cls("gap-2 border-t border-border pt-2.5"))
            .child(
                view()
                    .app_class(cls("flex-row gap-2"))
                    .child(metric_tile(
                        w.issuer,
                        value_text(
                            opt_text(Some(item.issuer.as_str())),
                            "text-sm font-medium text-foreground",
                            locale,
                        )
                        .number_of_lines(1),
                    ))
                    .child(metric_tile(
                        w.default_type,
                        value_text(
                            opt_text(Some(item.default_type.as_str())),
                            "text-sm font-medium text-warning",
                            locale,
                        )
                        .number_of_lines(1),
                    )),
            )
            .child(
                view()
                    .app_class(cls("flex-row gap-2"))
                    .child(metric_tile(
                        w.first_default_date,
                        value_text(
                            opt_text(Some(item.first_default_date.as_str())),
                            "text-sm font-medium tabular-nums text-foreground",
                            locale,
                        )
                        .number_of_lines(1),
                    ))
                    .child(metric_tile(
                        w.amount,
                        value_text(
                            amount_str,
                            "text-sm font-semibold tabular-nums text-foreground",
                            locale,
                        )
                        .number_of_lines(1),
                    )),
            )
            .children(progress)
    });

    view()
        .app_class(cls("gap-2.5 rounded-lg border border-border bg-card p-3"))
        .child(header)
        .children(details)
}

/// Expandable list of credit-defaulted bonds. Each header shows the bond name, ISIN, bond type,
/// and industry chips; pressing expands the issuer, default type, first default date, amount, and
/// latest restructuring progress.
#[component]
pub fn DefaultBondCard(props: DefaultBondCardProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let expanded = signal(Some(0usize));

    dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);
        let open = expanded.get();

        props.snapshot.with(|s| {
            if s.items.is_empty() {
                return empty_state(w.empty);
            }
            let cards: Vec<View> = s
                .items
                .iter()
                .enumerate()
                .map(|(idx, item)| {
                    default_bond_item(idx, item, open == Some(idx), expanded, locale)
                })
                .collect();
            view().app_class(cls("gap-2.5")).children(cards)
        })
    })
}

// -----------------------------------------------------------------------------
// NewIssueCard
// -----------------------------------------------------------------------------

/// The props of [`NewIssueCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NewIssueCardProps {
    /// Primary-market new bond pipeline entries, as returned by the data tool.
    pub snapshot: Prop<NewIssueSnapshot>,
    /// The display language (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

fn new_issue_item(item: &NewIssueItem, locale: Locale) -> View {
    let w = bond_labels(locale);
    let status_el = (!item.status.trim().is_empty())
        .then(|| bond_chip(item.status.clone(), status_tone(&item.status)));

    let rating_val = match item
        .rating
        .as_deref()
        .map(str::trim)
        .filter(|r| !r.is_empty())
    {
        Some(r) => bond_chip(r.to_owned(), rating_tone(r)).into_element(),
        None => value_text(
            NO_VALUE.to_owned(),
            "text-sm font-semibold text-foreground",
            locale,
        )
        .number_of_lines(1)
        .into_element(),
    };

    let tenor_val = value_text(
        opt_text(item.tenor.as_deref()),
        "text-sm font-semibold tabular-nums text-foreground",
        locale,
    )
    .number_of_lines(1);

    let scale_val = value_text(
        format_scale_text(item.scale.as_deref(), item.currency.as_deref()),
        "text-sm font-semibold tabular-nums text-foreground",
        locale,
    )
    .number_of_lines(1);

    let coupon_val = value_text(
        opt_text(item.coupon.as_deref()),
        "text-sm font-semibold tabular-nums text-foreground",
        locale,
    )
    .number_of_lines(1);

    let pricing_line = item
        .pricing_date
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .map(|d| {
            view()
                .app_class(cls("flex-row items-baseline justify-between gap-2"))
                .child(text(w.pricing_date).app_class(cls("text-xs text-muted-foreground")))
                .child(
                    text(d.to_owned())
                        .number_of_lines(1)
                        .app_class(cls("text-xs tabular-nums text-foreground")),
                )
        });

    let underwriter_names: Vec<&str> = item
        .underwriters
        .iter()
        .map(|u| u.as_str().trim())
        .filter(|u| !u.is_empty())
        .collect();
    let underwriters_line = (!underwriter_names.is_empty()).then(|| {
        view()
            .app_class(cls("flex-row items-baseline gap-1.5"))
            .child(text(w.underwriters).app_class(cls("shrink-0 text-xs text-muted-foreground")))
            .child(
                text(underwriter_names.join(" · "))
                    .app_class(cls("min-w-0 flex-1 text-xs text-foreground")),
            )
    });

    let has_footer = pricing_line.is_some() || underwriters_line.is_some();
    let footer = has_footer.then(|| {
        view()
            .app_class(cls("gap-1 border-t border-border pt-2"))
            .children(pricing_line)
            .children(underwriters_line)
    });

    view()
        .app_class(cls("gap-2.5 rounded-lg border border-border bg-card p-3"))
        .child(
            view()
                .app_class(cls("flex-row items-start justify-between gap-2"))
                .child(
                    view()
                        .app_class(cls("min-w-0 flex-1 gap-0.5"))
                        .child(
                            value_text(
                                opt_text(Some(item.bond_name.as_str())),
                                "text-sm font-semibold text-foreground",
                                locale,
                            )
                            .number_of_lines(2),
                        )
                        .child(
                            value_text(
                                opt_text(Some(item.issuer.as_str())),
                                "text-xs text-muted-foreground",
                                locale,
                            )
                            .number_of_lines(1),
                        ),
                )
                .children(status_el),
        )
        .child(
            view()
                .app_class(cls("gap-2"))
                .child(
                    view()
                        .app_class(cls("flex-row gap-2"))
                        .child(metric_tile(w.rating, rating_val))
                        .child(metric_tile(w.tenor, tenor_val)),
                )
                .child(
                    view()
                        .app_class(cls("flex-row gap-2"))
                        .child(metric_tile(w.scale, scale_val))
                        .child(metric_tile(w.coupon, coupon_val)),
                ),
        )
        .children(footer)
}

/// Primary-market new bond issue pipeline cards showing issuer, bond name, status badge, a 2×2
/// tile grid for rating, tenor, issue size and coupon, pricing date, and syndicate underwriters.
#[component]
pub fn NewIssueCard(props: NewIssueCardProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);

        props.snapshot.with(|s| {
            if s.items.is_empty() {
                return empty_state(w.empty);
            }
            let cards: Vec<View> = s
                .items
                .iter()
                .map(|item| new_issue_item(item, locale))
                .collect();
            view().app_class(cls("gap-2.5")).children(cards)
        })
    })
}

// -----------------------------------------------------------------------------
// BondOfferCard
// -----------------------------------------------------------------------------

/// The props of [`BondOfferCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BondOfferCardProps {
    /// Active and recent bond tender/exchange offers, as returned by the data tool.
    pub snapshot: Prop<BondOfferSnapshot>,
    /// The display language (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a positive/negative price spread vs. mid takes; follows the locale by default.
    pub convention: Prop<Option<PriceConvention>>,
}

fn bond_offer_item(item: &BondOfferItem, locale: Locale, convention: PriceConvention) -> View {
    let w = bond_labels(locale);
    let category_chip =
        (!item.category.trim().is_empty()).then(|| bond_chip(item.category.clone(), Tone::Primary));
    let status_chip = item
        .status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| bond_chip(s.to_owned(), status_tone(s)));

    let offer_price_str = bond_price_text(item.offer_price, locale);
    let mid_price_str = bond_price_text(item.mid_price, locale);
    let spread_el = offer_vs_mid_delta(item.offer_price, item.mid_price, locale).map(|d| {
        let ink = direction_class(d.direction, convention);
        text(format!("{} {}", w.premium_discount, d.text))
            .number_of_lines(1)
            .app_class(classes(format!("text-xs tabular-nums {ink}")))
    });

    let offer_tile = view()
        .app_class(cls(
            "flex-1 basis-0 gap-0.5 rounded-lg bg-muted px-2.5 py-2",
        ))
        .child(
            text(w.offer_price)
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground")),
        )
        .child(
            value_text(
                offer_price_str,
                "text-sm font-semibold tabular-nums text-foreground",
                locale,
            )
            .number_of_lines(1),
        )
        .children(spread_el);

    let mid_tile = metric_tile(
        w.mid_price,
        value_text(
            mid_price_str,
            "text-sm font-semibold tabular-nums text-foreground",
            locale,
        )
        .number_of_lines(1),
    );

    let industry_tile = metric_tile(
        w.sector,
        value_text(
            opt_text(item.industry.as_deref()),
            "text-sm font-medium text-foreground",
            locale,
        )
        .number_of_lines(1),
    );

    let window_line = format_offer_window(item.start_date.as_deref(), item.end_date.as_deref())
        .map(|win| {
            view()
                .app_class(cls(
                    "flex-row items-baseline justify-between gap-2 border-t border-border pt-2",
                ))
                .child(text(w.offer_window).app_class(cls("text-xs text-muted-foreground")))
                .child(
                    text(win)
                        .number_of_lines(1)
                        .app_class(cls("text-xs tabular-nums text-muted-foreground")),
                )
        });

    view()
        .app_class(cls("gap-2.5 rounded-lg border border-border bg-card p-3"))
        .child(
            view()
                .app_class(cls("gap-1"))
                .child(
                    view()
                        .app_class(cls(
                            "flex-row flex-wrap items-center justify-between gap-1.5",
                        ))
                        .child(
                            value_text(
                                opt_text(Some(item.issuer.as_str())),
                                "min-w-0 flex-1 text-xs font-medium text-muted-foreground",
                                locale,
                            )
                            .number_of_lines(1),
                        )
                        .child(
                            view()
                                .app_class(cls("shrink-0 flex-row items-center gap-1.5"))
                                .children(category_chip)
                                .children(status_chip),
                        ),
                )
                .child(
                    value_text(
                        opt_text(Some(item.bond_name.as_str())),
                        "text-sm font-semibold text-foreground",
                        locale,
                    )
                    .number_of_lines(2),
                ),
        )
        .child(
            view()
                .app_class(cls("flex-row gap-2"))
                .child(offer_tile)
                .child(mid_tile)
                .child(industry_tile),
        )
        .children(window_line)
}

/// Tender, exchange, and consent solicitation offer cards displaying issuer, category and status
/// chips, bond name, 3-up metrics (offer price with spread vs. mid, mid price, industry), and the
/// offer date window.
#[component]
pub fn BondOfferCard(props: BondOfferCardProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = bond_labels(locale);

        props.snapshot.with(|s| {
            if s.items.is_empty() {
                return empty_state(w.empty);
            }
            let cards: Vec<View> = s
                .items
                .iter()
                .map(|item| bond_offer_item(item, locale, convention))
                .collect();
            view().app_class(cls("gap-2.5")).children(cards)
        })
    })
}

// -----------------------------------------------------------------------------
// LeagueTable
// -----------------------------------------------------------------------------

/// The props of [`LeagueTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LeagueTableProps {
    /// Underwriter, bookrunner, or dealer league table, as returned by the data tool.
    pub snapshot: Prop<LeagueTableSnapshot>,
    /// The display language (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

fn league_row(
    row: &LeagueTableRow,
    max_score: f64,
    show_deals: bool,
    show_volume: bool,
    locale: Locale,
) -> View {
    let top_three = (1..=3).contains(&row.rank);
    let (badge_frame, badge_ink, bar_fill) = if top_three {
        (
            "w-7 shrink-0 items-center justify-center rounded-md bg-primary/15 py-0.5",
            "text-xs font-semibold tabular-nums text-primary",
            "bg-primary",
        )
    } else {
        (
            "w-7 shrink-0 items-center justify-center rounded-md bg-muted py-0.5",
            "text-xs font-medium tabular-nums text-muted-foreground",
            "bg-chart-1",
        )
    };

    let bar_pct = league_bar_percent(row.score, max_score);
    let score_text = bond_fixed_text(Some(row.score), 2, locale);

    let deals_el = show_deals.then(|| {
        let content = row.deal_count.map_or_else(
            || NO_VALUE.to_owned(),
            |n| format_number(f64::from(n), locale.format()),
        );
        value_text(
            content,
            "w-12 shrink-0 text-right text-xs tabular-nums text-muted-foreground",
            locale,
        )
        .number_of_lines(1)
    });

    let volume_el = show_volume.then(|| {
        let content = currency_text(row.volume.filter(|v| v.is_finite()), locale);
        value_text(
            content,
            "w-20 shrink-0 text-right text-xs tabular-nums text-muted-foreground",
            locale,
        )
        .number_of_lines(1)
    });

    view()
        .app_class(cls(
            "flex-row items-center gap-2.5 border-b border-border py-2",
        ))
        .child(
            view()
                .app_class(cls(badge_frame))
                .child(text(row.rank.to_string()).app_class(cls(badge_ink))),
        )
        .child(
            view()
                .app_class(cls("min-w-0 flex-1 gap-1"))
                .child(
                    value_text(
                        opt_text(Some(row.name.as_str())),
                        "text-sm font-medium text-foreground",
                        locale,
                    )
                    .number_of_lines(1),
                )
                .child(share_bar(bar_pct, bar_fill, "w-full")),
        )
        .child(
            value_text(
                score_text,
                "w-16 shrink-0 text-right text-sm font-semibold tabular-nums text-foreground",
                locale,
            )
            .number_of_lines(1),
        )
        .children(deals_el)
        .children(volume_el)
}

/// Ranked underwriter, bookrunner, or counsel league table with emphasized top-3 rank badges,
/// institution names, proportional score progress bars, formatted scores, and optional deal count
/// and volume columns.
#[component]
pub fn LeagueTable(props: LeagueTableProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);

        props.snapshot.with(|s| {
            if s.rows.is_empty() {
                return empty_state(w.empty);
            }

            let show_deals = s.rows.iter().any(|r| r.deal_count.is_some());
            let show_volume = s.rows.iter().any(|r| r.volume.is_some());
            let max_score = s
                .rows
                .iter()
                .map(|r| r.score)
                .filter(|v| v.is_finite() && *v > 0.0)
                .fold(0.0_f64, f64::max);

            let period_caption = s
                .period_label
                .as_deref()
                .map(str::trim)
                .filter(|p| !p.is_empty())
                .map(|p| caption(p.to_owned()));

            let volume_heading = match s
                .volume_unit
                .as_deref()
                .map(str::trim)
                .filter(|u| !u.is_empty())
            {
                Some(unit) => format!("{} ({unit})", w.volume),
                None => w.volume.to_owned(),
            };

            let header = view()
                .app_class(cls(
                    "flex-row items-center gap-2.5 border-b border-border pb-1.5",
                ))
                .child(text(w.rank).number_of_lines(1).app_class(cls(
                    "w-7 shrink-0 text-center text-xs font-medium text-muted-foreground",
                )))
                .child(text(w.institution).number_of_lines(1).app_class(cls(
                    "min-w-0 flex-1 text-xs font-medium text-muted-foreground",
                )))
                .child(
                    text(s.score_label.clone())
                        .number_of_lines(1)
                        .app_class(cls(
                            "w-16 shrink-0 text-right text-xs font-medium text-muted-foreground",
                        )),
                )
                .children(show_deals.then(|| {
                    text(w.deals).number_of_lines(1).app_class(cls(
                        "w-12 shrink-0 text-right text-xs font-medium text-muted-foreground",
                    ))
                }))
                .children(show_volume.then(|| {
                    text(volume_heading).number_of_lines(1).app_class(cls(
                        "w-20 shrink-0 text-right text-xs font-medium text-muted-foreground",
                    ))
                }));

            let rows: Vec<View> = s
                .rows
                .iter()
                .map(|r| league_row(r, max_score, show_deals, show_volume, locale))
                .collect();

            view()
                .app_class(cls("gap-2"))
                .children(period_caption)
                .child(view().child(header).children(rows))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_expanded_opens_and_collapses_items() {
        assert_eq!(toggle_expanded(None, 0), Some(0));
        assert_eq!(toggle_expanded(Some(0), 0), None);
        assert_eq!(toggle_expanded(Some(0), 2), Some(2));
    }

    #[test]
    fn scale_and_offer_window_formatting() {
        assert_eq!(format_scale_text(Some("500M"), Some("USD")), "500M USD");
        assert_eq!(format_scale_text(Some("USD 500M"), Some("USD")), "USD 500M");
        assert_eq!(format_scale_text(None, Some("USD")), "");

        assert_eq!(
            format_offer_window(Some("2026-04-01"), Some("2026-04-15")).as_deref(),
            Some("2026-04-01 – 2026-04-15")
        );
        assert_eq!(
            format_offer_window(Some("2026-04-01"), None).as_deref(),
            Some("2026-04-01")
        );
        assert_eq!(format_offer_window(None, None), None);
    }

    #[test]
    fn offer_vs_mid_and_league_bar_helpers() {
        let up = offer_vs_mid_delta(Some(99.5), Some(98.25), Locale::En).expect("delta");
        assert_eq!(up.direction, Some(Direction::Up));
        assert_eq!(up.text, "+1.250");

        let down = offer_vs_mid_delta(Some(97.0), Some(98.5), Locale::En).expect("delta");
        assert_eq!(down.direction, Some(Direction::Down));
        assert_eq!(down.text, "−1.500");

        assert_eq!(offer_vs_mid_delta(None, Some(98.5), Locale::En), None);

        assert_eq!(league_bar_percent(50.0, 100.0), 50.0);
        assert_eq!(league_bar_percent(120.0, 100.0), 100.0);
        assert_eq!(league_bar_percent(f64::NAN, 100.0), 0.0);
        assert_eq!(league_bar_percent(10.0, 0.0), 0.0);
    }

    #[test]
    fn status_tone_classifies_en_and_zh_labels() {
        assert_eq!(status_tone("Bookbuilding"), Tone::Primary);
        assert_eq!(status_tone("发行中"), Tone::Primary);
        assert_eq!(status_tone("Pending"), Tone::Warning);
        assert_eq!(status_tone("Completed"), Tone::Neutral);
        assert_eq!(status_tone(""), Tone::Outline);
    }
}
