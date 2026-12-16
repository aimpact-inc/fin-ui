//! Peer comparison ranking bars and credit-rating distribution breakdown: [`PeerRankBars`] and
//! [`RatingDistributionBar`].

use nsh_core::prelude::*;

use super::labels::bond_labels;
use super::spec::{
    PeerRankItem, PeerRankSection, PeerRankSnapshot, RatingDistItem, RatingDistributionSnapshot,
};
use super::{bond_chip, rating_tone};
use crate::base::{Locale, Tone, segmented, share_bar};
use crate::cards::common::{caption, cls, value_text};
use crate::cards::data::computed_percent_text;
use crate::core::format::{NO_VALUE, format_number};
use crate::core::layout::bonds::{RankBar, rank_bars};

fn opt_text(raw: Option<&str>) -> String {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(|| NO_VALUE.to_owned(), str::to_owned)
}

fn empty_state(label: &'static str) -> View {
    view()
        .app_class(cls("items-center py-4"))
        .child(text(label).app_class(cls("text-sm text-muted-foreground")))
}

/// Formats a peer-ranking numeric value with its optional section unit (e.g. `5.42%`, `185 bp`,
/// `−0.15%`), or [`NO_VALUE`] when missing or non-finite.
#[must_use]
pub fn format_peer_value(value: Option<f64>, unit: Option<&str>, locale: Locale) -> String {
    let Some(v) = value.filter(|v| v.is_finite()) else {
        return NO_VALUE.to_owned();
    };
    let scaled = (v.abs() * 100.0).round() / 100.0;
    let rounded = if scaled.is_finite() { scaled } else { v.abs() };
    let sign = if v < 0.0 && rounded > 0.0 { "−" } else { "" };
    let digits = format_number(rounded, locale.format());
    match unit.map(str::trim).filter(|u| !u.is_empty()) {
        Some("%") => format!("{sign}{digits}%"),
        Some(u) => format!("{sign}{digits} {u}"),
        None => format!("{sign}{digits}"),
    }
}

/// Formats a rating distribution share percentage, or [`NO_VALUE`] when non-finite.
#[must_use]
pub fn format_rating_share(percent: f64, locale: Locale) -> String {
    if percent.is_finite() {
        computed_percent_text(percent, locale)
    } else {
        NO_VALUE.to_owned()
    }
}

/// Effective total bond count for a [`RatingDistributionSnapshot`]: uses `total_bonds` when
/// positive, otherwise falls back to the saturating sum of bucket counts.
#[must_use]
pub fn effective_total_bonds(snapshot: &RatingDistributionSnapshot) -> u32 {
    if snapshot.total_bonds > 0 {
        snapshot.total_bonds
    } else {
        snapshot
            .items
            .iter()
            .fold(0u32, |acc, item| acc.saturating_add(item.count))
    }
}

/// Maps a credit rating badge [`Tone`] to a semantic fill class for distribution bars.
#[must_use]
const fn rating_bar_fill(tone: Tone) -> &'static str {
    match tone {
        Tone::Primary => "bg-chart-1",
        Tone::Neutral => "bg-chart-2",
        Tone::Warning => "bg-warning",
        Tone::Outline => "bg-muted-foreground",
    }
}

// -----------------------------------------------------------------------------
// PeerRankBars
// -----------------------------------------------------------------------------

/// The props of [`PeerRankBars`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PeerRankBarsProps {
    /// Multi-section peer comparison rankings, as returned by the data tool.
    pub snapshot: Prop<PeerRankSnapshot>,
    /// The display language (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

fn peer_rank_row(bar: RankBar, item: &PeerRankItem, unit: Option<&str>, locale: Locale) -> View {
    let w = bond_labels(locale);
    let emphasized = item.is_current || (bar.value.is_some() && bar.rank <= 3);
    let (badge_frame, badge_ink) = if emphasized {
        (
            "w-7 shrink-0 items-center justify-center rounded-md bg-primary/15 py-0.5",
            "text-xs font-semibold tabular-nums text-primary",
        )
    } else {
        (
            "w-7 shrink-0 items-center justify-center rounded-md bg-secondary py-0.5",
            "text-xs font-medium tabular-nums text-muted-foreground",
        )
    };

    let row_class = if item.is_current {
        "flex-row items-center gap-2.5 rounded-md bg-muted px-2 py-2"
    } else {
        "flex-row items-center gap-2.5 border-b border-border px-2 py-2"
    };

    let name_class = if item.is_current {
        "min-w-0 flex-1 text-sm font-semibold text-foreground"
    } else {
        "min-w-0 flex-1 text-sm font-medium text-foreground"
    };

    let current_chip = item
        .is_current
        .then(|| bond_chip(w.current_badge, Tone::Primary));

    let sub_el = item
        .sub_label
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            text(s.to_owned())
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground"))
        });

    let bar_fill = if item.is_current {
        "bg-primary"
    } else {
        "bg-chart-1"
    };
    let bar_track_class = if item.is_current {
        "w-full bg-card"
    } else {
        "w-full"
    };

    let value_str = format_peer_value(bar.value, unit, locale);
    let secondary_el = item
        .secondary
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            text(s.to_owned())
                .number_of_lines(1)
                .app_class(cls("text-right text-xs tabular-nums text-muted-foreground"))
        });

    view()
        .app_class(cls(row_class))
        .child(
            view()
                .app_class(cls(badge_frame))
                .child(text(bar.rank.to_string()).app_class(cls(badge_ink))),
        )
        .child(
            view()
                .app_class(cls("min-w-0 flex-1 gap-1"))
                .child(
                    view()
                        .app_class(cls("flex-row items-center gap-1.5"))
                        .child(
                            value_text(opt_text(Some(item.name.as_str())), name_class, locale)
                                .number_of_lines(1),
                        )
                        .children(current_chip),
                )
                .children(sub_el)
                .child(share_bar(bar.ratio * 100.0, bar_fill, bar_track_class)),
        )
        .child(
            view()
                .app_class(cls("shrink-0 items-end gap-0.5"))
                .child(
                    value_text(
                        value_str,
                        "text-right text-sm font-semibold tabular-nums text-foreground",
                        locale,
                    )
                    .number_of_lines(1),
                )
                .children(secondary_el),
        )
}

fn peer_rank_section(section: &PeerRankSection, show_title: bool, locale: Locale) -> View {
    let w = bond_labels(locale);
    if section.items.is_empty() {
        return empty_state(w.empty);
    }

    let values: Vec<Option<f64>> = section.items.iter().map(|item| item.value).collect();
    let ranked = rank_bars(&values, section.ascending.unwrap_or(false));

    let title_el = (show_title && !section.title.trim().is_empty()).then(|| {
        text(section.title.clone()).app_class(cls("text-sm font-semibold text-foreground"))
    });
    let subtitle_el = section
        .subtitle
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| caption(s.to_owned()));

    let header = (title_el.is_some() || subtitle_el.is_some()).then(|| {
        view()
            .app_class(cls("gap-0.5"))
            .children(title_el)
            .children(subtitle_el)
    });

    let rows: Vec<View> = ranked
        .into_iter()
        .map(|bar| {
            let item = &section.items[bar.index];
            peer_rank_row(bar, item, section.unit.as_deref(), locale)
        })
        .collect();

    view()
        .app_class(cls("gap-2"))
        .children(header)
        .child(view().app_class(cls("gap-0.5")).children(rows))
}

/// Multi-dimension peer comparison ranking bars. Switches between ranking sections via a segmented
/// control when more than one section is provided, ranks peers via [`rank_bars`], draws
/// horizontal proportional bars with rank badges and formatted values, and highlights the subject
/// (`is_current`) row.
#[component]
pub fn PeerRankBars(props: PeerRankBarsProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let selected = signal(0usize);

    let switch = dynamic(move || {
        props.snapshot.with(|s| {
            (s.sections.len() > 1).then(|| {
                segmented(
                    s.sections.iter().map(|sec| sec.title.clone()).enumerate(),
                    selected,
                )
            })
        })
    });

    let body = dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);
        props.snapshot.with(|s| {
            if s.sections.is_empty() {
                return empty_state(w.empty);
            }
            let at = selected.get().min(s.sections.len().saturating_sub(1));
            peer_rank_section(&s.sections[at], s.sections.len() == 1, locale)
        })
    });

    view().app_class(cls("gap-3")).child(switch).child(body)
}

// -----------------------------------------------------------------------------
// RatingDistributionBar
// -----------------------------------------------------------------------------

/// The props of [`RatingDistributionBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RatingDistributionBarProps {
    /// Credit rating distribution buckets, as returned by the data tool.
    pub snapshot: Prop<RatingDistributionSnapshot>,
    /// The display language (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

fn rating_dist_row(item: &RatingDistItem, locale: Locale) -> View {
    let w = bond_labels(locale);
    let rating_trimmed = item.rating.as_str().trim();
    let tone = rating_tone(rating_trimmed);
    let chip_el = if rating_trimmed.is_empty() {
        value_text(NO_VALUE.to_owned(), "text-xs text-muted-foreground", locale)
            .number_of_lines(1)
            .into_element()
    } else {
        bond_chip(item.rating.clone(), tone).into_element()
    };

    let pct_str = format_rating_share(item.percent, locale);
    let count_str = (w.bonds_short)(item.count);

    view()
        .app_class(cls(
            "flex-row items-center gap-2.5 border-b border-border py-1.5",
        ))
        .child(
            view()
                .app_class(cls("w-16 shrink-0 flex-row items-center"))
                .child(chip_el),
        )
        .child(share_bar(item.percent, rating_bar_fill(tone), "flex-1"))
        .child(
            value_text(
                pct_str,
                "w-14 shrink-0 text-right text-sm font-medium tabular-nums text-foreground",
                locale,
            )
            .number_of_lines(1),
        )
        .child(text(count_str).number_of_lines(1).app_class(cls(
            "w-12 shrink-0 text-right text-xs tabular-nums text-muted-foreground",
        )))
}

/// Credit rating distribution rows displaying each rating chip (colored via [`rating_tone`]), a
/// horizontal proportional bar, formatted share percentage, bond count, and a total bonds footer
/// caption.
#[component]
pub fn RatingDistributionBar(
    props: RatingDistributionBarProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);

        props.snapshot.with(|s| {
            if s.items.is_empty() {
                return empty_state(w.empty);
            }

            let total = effective_total_bonds(s);
            let rows: Vec<View> = s
                .items
                .iter()
                .map(|item| rating_dist_row(item, locale))
                .collect();

            view()
                .app_class(cls("gap-2"))
                .child(view().children(rows))
                .child(caption((w.total_bonds)(total)))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peer_value_formats_units_and_missing_values() {
        assert_eq!(
            format_peer_value(Some(5.42), Some("%"), Locale::En),
            "5.42%"
        );
        assert_eq!(
            format_peer_value(Some(-0.15), Some("%"), Locale::En),
            "−0.15%"
        );
        assert_eq!(
            format_peer_value(Some(185.0), Some("bp"), Locale::ZhHans),
            "185 bp"
        );
        assert_eq!(format_peer_value(Some(1250.5), None, Locale::En), "1,250.5");
        assert_eq!(format_peer_value(Some(-0.001), Some("%"), Locale::En), "0%");
        assert_eq!(format_peer_value(None, Some("%"), Locale::En), "");
        assert_eq!(format_peer_value(Some(f64::NAN), Some("%"), Locale::En), "");
    }

    #[test]
    fn rating_distribution_share_and_total_helpers() {
        assert_eq!(format_rating_share(32.5, Locale::En), "32.5%");
        assert_eq!(format_rating_share(0.004, Locale::En), "<0.01%");
        assert_eq!(format_rating_share(f64::INFINITY, Locale::En), "");

        let explicit = RatingDistributionSnapshot {
            as_of: "2026-04-15".into(),
            total_bonds: 120,
            items: vec![
                RatingDistItem {
                    rating: "AAA".into(),
                    percent: 50.0,
                    count: 60,
                },
                RatingDistItem {
                    rating: "AA+".into(),
                    percent: 30.0,
                    count: 36,
                },
            ],
        };
        assert_eq!(effective_total_bonds(&explicit), 120);

        let inferred = RatingDistributionSnapshot {
            total_bonds: 0,
            ..explicit
        };
        assert_eq!(effective_total_bonds(&inferred), 96);

        assert_eq!(rating_bar_fill(rating_tone("AAA")), "bg-chart-1");
        assert_eq!(rating_bar_fill(rating_tone("BBB+")), "bg-chart-2");
        assert_eq!(rating_bar_fill(rating_tone("BB-")), "bg-warning");
        assert_eq!(rating_bar_fill(rating_tone("NR")), "bg-muted-foreground");
    }
}
