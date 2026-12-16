//! The fixed-income bond cards and charts: bond quote header, dealer quotes, risk analytics,
//! terms, OTC quote book, calculator, analytical matrices/charts, credit events, primary-market
//! pipelines, league tables, rankings, newsflash, and unusual-move monitors.

pub mod calculator;
pub mod credit_events;
pub mod credit_heatmap;
pub mod dealer_quotes;
pub mod labels;
pub mod newsflash;
pub mod peer_rank;
pub mod pricing_matrix;
pub mod quote;
pub mod quote_book;
pub mod rating_changes;
pub mod risk;
pub mod spec;
pub mod terms;

use nsh_core::prelude::*;

use self::spec::{QuoteSide, RatingDirection, UnusualMoveKind};
use crate::base::{Locale, PriceConvention, Tone, direction_class};
use crate::cards::common::classes;
use crate::core::format::{Delta, Direction, NO_VALUE, format_fixed};

/// A bond yield or coupon formatted to two decimal places so columns align: `5.42%`, `−0.15%`,
/// or [`NO_VALUE`] when missing or non-finite.
#[must_use]
pub fn bond_yield_text(value: Option<f64>, locale: Locale) -> String {
    value.filter(|v| v.is_finite()).map_or_else(
        || NO_VALUE.to_owned(),
        |v| format!("{}%", format_fixed(Some(v), 2, false, locale.format())),
    )
}

/// A bond price formatted to three decimal places (per 100 par): `98.450`, or [`NO_VALUE`] when
/// missing or non-finite.
#[must_use]
pub fn bond_price_text(value: Option<f64>, locale: Locale) -> String {
    bond_fixed_text(value, 3, locale)
}

/// A fixed-income numeric value to `places` decimals, or [`NO_VALUE`] when missing or non-finite.
#[must_use]
pub fn bond_fixed_text(value: Option<f64>, places: u8, locale: Locale) -> String {
    let finite = value.filter(|v| v.is_finite());
    format_fixed(finite, places, false, locale.format())
}

/// An unsigned basis-point level (such as G-Spread) to one decimal: `185.0 bp`, `−12.5 bp`,
/// or [`NO_VALUE`] when missing or non-finite.
#[must_use]
pub fn bps_text(value: Option<f64>, locale: Locale) -> String {
    value.filter(|v| v.is_finite()).map_or_else(
        || NO_VALUE.to_owned(),
        |v| format!("{} bp", format_fixed(Some(v), 1, false, locale.format())),
    )
}

/// A signed basis-point change to one decimal using Unicode minus `−`: `+12.5 bp`, `−4.0 bp`,
/// `0.0 bp`, or [`NO_VALUE`] when missing or non-finite.
#[must_use]
pub fn bps_change_text(value: Option<f64>, locale: Locale) -> String {
    value.filter(|v| v.is_finite()).map_or_else(
        || NO_VALUE.to_owned(),
        |v| format!("{} bp", format_fixed(Some(v), 1, true, locale.format())),
    )
}

/// A signed basis-point change paired with its semantic [`Direction`] for convention-colored text.
#[must_use]
pub fn bps_delta(value: Option<f64>, locale: Locale) -> Delta {
    let Some(v) = value.filter(|v| v.is_finite()) else {
        return Delta {
            direction: None,
            text: NO_VALUE.to_owned(),
        };
    };
    let text = bps_change_text(Some(v), locale);
    let direction = if text.starts_with('+') {
        Direction::Up
    } else if text.starts_with('−') {
        Direction::Down
    } else {
        Direction::Flat
    };
    Delta {
        direction: Some(direction),
        text,
    }
}

/// Maps a credit rating label (S&P, Fitch, Moody's, or domestic scale) to a semantic badge [`Tone`].
///
/// - High investment grade (`AAA`–`A-`, `Aaa`–`A3`): [`Tone::Primary`]
/// - Lower investment grade (`BBB+`–`BBB-`, `Baa1`–`Baa3`): [`Tone::Neutral`]
/// - High yield / speculative / distressed / default (`BB`/`Ba` and below, `C`, `D`, `SD`, `RD`):
///   [`Tone::Warning`]
/// - Unrated or unknown (`NR`, `WR`, blank): [`Tone::Outline`]
#[must_use]
pub fn rating_tone(rating: &str) -> Tone {
    let token = rating
        .trim()
        .split(|ch: char| ch.is_whitespace() || ch == '/' || ch == '(')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();

    if token.is_empty() || matches!(token.as_str(), "NR" | "WR" | "NA" | "N/A" | "-" | "--") {
        return Tone::Outline;
    }

    if token.starts_with("BBB") || token.starts_with("BAA") {
        return Tone::Neutral;
    }

    if token.starts_with("AA")
        || matches!(
            token.as_str(),
            "A" | "A+" | "A-" | "A1" | "A2" | "A3" | "A-1+" | "A-1" | "A-2" | "A-3"
        )
    {
        return Tone::Primary;
    }

    if token.starts_with("BB")
        || token.starts_with("BA")
        || token.starts_with("CC")
        || token.starts_with("CA")
        || matches!(
            token.as_str(),
            "B" | "B+"
                | "B-"
                | "B1"
                | "B2"
                | "B3"
                | "C"
                | "DDD"
                | "DD"
                | "D"
                | "SD"
                | "RD"
                | "DEFAULT"
        )
    {
        return Tone::Warning;
    }

    Tone::Outline
}

/// The semantic text color class of a bid or ask quote under `convention`: bids take a rise's
/// color, asks take a fall's color.
#[must_use]
pub const fn quote_side_class(side: QuoteSide, convention: PriceConvention) -> &'static str {
    let direction = match side {
        QuoteSide::Bid => Direction::Up,
        QuoteSide::Ask => Direction::Down,
    };
    direction_class(Some(direction), convention)
}

/// The semantic text color class of a credit rating action under `convention`.
#[must_use]
pub const fn rating_direction_class(
    direction: RatingDirection,
    convention: PriceConvention,
) -> &'static str {
    match direction {
        RatingDirection::Upgrade => direction_class(Some(Direction::Up), convention),
        RatingDirection::Downgrade => direction_class(Some(Direction::Down), convention),
        RatingDirection::Watch => "text-warning",
        RatingDirection::Affirm => "text-muted-foreground",
    }
}

/// The semantic text color class of an unusual bond move alert under `convention`.
#[must_use]
pub const fn unusual_move_class(
    kind: UnusualMoveKind,
    convention: PriceConvention,
) -> &'static str {
    match kind {
        UnusualMoveKind::Rise => direction_class(Some(Direction::Up), convention),
        UnusualMoveKind::Fall => direction_class(Some(Direction::Down), convention),
        UnusualMoveKind::Amplitude => "text-warning",
    }
}

/// A compact chip styled strictly with semantic NSH tokens for ratings, categories, statuses, and
/// tags.
#[must_use]
pub fn bond_chip(label: impl Into<SharedString>, tone: Tone) -> View {
    let (frame, ink) = match tone {
        Tone::Neutral => ("bg-secondary", "text-secondary-foreground"),
        Tone::Outline => ("border border-border", "text-foreground"),
        Tone::Primary => ("bg-primary/15", "text-primary"),
        Tone::Warning => ("bg-warning/15", "text-warning"),
    };
    view()
        .app_class(classes(format!(
            "shrink-0 self-start rounded-md px-1.5 py-0.5 {frame}"
        )))
        .child(
            text(label.into())
                .number_of_lines(1)
                .app_class(classes(format!("text-xs font-medium {ink}"))),
        )
}

/// A compact chip tinted from a semantic `text-*` class (such as [`quote_side_class`],
/// [`rating_direction_class`], or [`unusual_move_class`]).
#[must_use]
pub fn tinted_chip(label: impl Into<SharedString>, color_class: &'static str) -> View {
    let tint = if matches!(color_class, "text-muted-foreground" | "text-foreground") {
        "bg-muted".to_owned()
    } else {
        format!("{}/15", color_class.replace("text-", "bg-"))
    };
    view()
        .app_class(classes(format!(
            "shrink-0 self-start rounded-md px-1.5 py-0.5 {tint}"
        )))
        .child(
            text(label.into())
                .number_of_lines(1)
                .app_class(classes(format!("text-xs font-medium {color_class}"))),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yield_and_bps_formatting() {
        assert_eq!(bond_yield_text(Some(5.42), Locale::En), "5.42%");
        assert_eq!(bond_yield_text(Some(4.0), Locale::ZhHans), "4.00%");
        assert_eq!(bond_yield_text(Some(-0.15), Locale::En), "−0.15%");
        assert_eq!(bond_yield_text(None, Locale::En), "");
        assert_eq!(bond_yield_text(Some(f64::NAN), Locale::En), "");

        assert_eq!(bond_price_text(Some(98.45), Locale::En), "98.450");
        assert_eq!(bond_price_text(None, Locale::En), "");

        assert_eq!(bps_text(Some(185.0), Locale::En), "185.0 bp");
        assert_eq!(bps_change_text(Some(12.5), Locale::En), "+12.5 bp");
        assert_eq!(bps_change_text(Some(-4.0), Locale::ZhHans), "−4.0 bp");
        assert_eq!(bps_change_text(Some(0.0), Locale::En), "0.0 bp");
        assert_eq!(bps_change_text(Some(-0.01), Locale::En), "0.0 bp");
        assert_eq!(bps_change_text(None, Locale::En), "");

        let up = bps_delta(Some(8.2), Locale::En);
        assert_eq!(up.direction, Some(Direction::Up));
        assert_eq!(up.text, "+8.2 bp");
        let flat = bps_delta(Some(-0.01), Locale::En);
        assert_eq!(flat.direction, Some(Direction::Flat));
        assert_eq!(flat.text, "0.0 bp");
        let missing = bps_delta(None, Locale::En);
        assert_eq!(missing.direction, None);
        assert_eq!(missing.text, "");
    }

    #[test]
    fn credit_rating_tone_classification() {
        for r in ["AAA", "Aaa", "AA+", "AA-", "Aa2", "A+", "A", "A3"] {
            assert_eq!(rating_tone(r), Tone::Primary, "expected Primary for {r}");
        }
        for r in ["BBB+", "BBB", "BBB-", "Baa1", "Baa3", "BBB- (Negative)"] {
            assert_eq!(rating_tone(r), Tone::Neutral, "expected Neutral for {r}");
        }
        for r in [
            "BB+", "Ba2", "B-", "B3", "CCC+", "Caa1", "Ca", "D", "SD", "RD",
        ] {
            assert_eq!(rating_tone(r), Tone::Warning, "expected Warning for {r}");
        }
        for r in ["", "NR", "WR", "N/A", "--", "无评级"] {
            assert_eq!(rating_tone(r), Tone::Outline, "expected Outline for {r}");
        }
    }

    #[test]
    fn quote_side_and_action_classes_follow_convention() {
        assert_eq!(
            quote_side_class(QuoteSide::Bid, PriceConvention::GreenUp),
            "text-price-up"
        );
        assert_eq!(
            quote_side_class(QuoteSide::Ask, PriceConvention::GreenUp),
            "text-price-down"
        );
        assert_eq!(
            quote_side_class(QuoteSide::Bid, PriceConvention::RedUp),
            "text-price-down"
        );
        assert_eq!(
            quote_side_class(QuoteSide::Ask, PriceConvention::RedUp),
            "text-price-up"
        );
        assert_eq!(
            rating_direction_class(RatingDirection::Watch, PriceConvention::GreenUp),
            "text-warning"
        );
        assert_eq!(
            rating_direction_class(RatingDirection::Affirm, PriceConvention::GreenUp),
            "text-muted-foreground"
        );
        assert_eq!(
            unusual_move_class(UnusualMoveKind::Amplitude, PriceConvention::GreenUp),
            "text-warning"
        );
    }

    #[test]
    fn all_four_locales_are_populated() {
        for locale in [Locale::En, Locale::ZhHans, Locale::ZhHant, Locale::ZhHk] {
            let w = labels::bond_labels(locale);
            assert!(!w.ytm.is_empty());
            assert!(!w.coupon.is_empty());
            assert!(!w.calculator.is_empty());
            assert!(!(w.bond_count)(3).is_empty());
            assert!(!(w.bids_count)(2).is_empty());
            assert!(!(w.heatmap_note)("5").is_empty());
        }
        // Regional terminology distinctions
        assert_eq!(labels::bond_labels(Locale::ZhHans).ytm, "到期收益率");
        assert_eq!(labels::bond_labels(Locale::ZhHant).ytm, "到期殖利率");
        assert_eq!(labels::bond_labels(Locale::ZhHk).ytm, "到期孳息率");
    }
}
