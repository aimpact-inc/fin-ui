//! `<BondQuoteHeader>`: a bond's identity pills, headline mid price, yield to maturity, session
//! change, and core fixed-income analytics tiles.

use nsh_core::prelude::*;

use super::labels::bond_labels;
use super::spec::BondQuoteSnapshot;
use super::{
    bond_chip, bond_fixed_text, bond_price_text, bond_yield_text, bps_delta, bps_text, rating_tone,
};
use crate::base::{Locale, PriceConvention, Tone, direction_class, missing_value};
use crate::cards::common::{caption, classes, cls, delta_text, value_text};
use crate::cards::portfolio::signed_percent;
use crate::core::format::{Delta, Direction, NO_VALUE};

/// The props of [`BondQuoteHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BondQuoteHeaderProps {
    /// The bond quote and key analytics, as the data tool returned them.
    pub snapshot: Prop<BondQuoteSnapshot>,
    /// The language the figures and labels are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// Formats a bond percentage change as a signed [`Delta`] (without directional triangles) using
/// [`signed_percent`], returning [`NO_VALUE`] with `direction: None` when missing or non-finite.
#[must_use]
pub(crate) fn percent_delta(value: Option<f64>, locale: Locale) -> Delta {
    let Some(v) = value.filter(|v| v.is_finite()) else {
        return Delta {
            direction: None,
            text: NO_VALUE.to_owned(),
        };
    };
    let text = signed_percent(Some(v), locale);
    let direction = if v > 0.0 {
        Direction::Up
    } else if v < 0.0 {
        Direction::Down
    } else {
        Direction::Flat
    };
    Delta {
        direction: Some(direction),
        text,
    }
}

/// Resolves the headline price text color under `convention` from the price change, or else
/// from the yield change in bps, which moves against the price. `text-foreground` when neither
/// is present.
#[must_use]
pub(crate) const fn price_ink(
    percent_dir: Option<Direction>,
    bps_dir: Option<Direction>,
    convention: PriceConvention,
) -> &'static str {
    let price_dir = match (percent_dir, bps_dir) {
        (Some(d), _) => d,
        (None, Some(Direction::Up)) => Direction::Down,
        (None, Some(Direction::Down)) => Direction::Up,
        (None, Some(Direction::Flat)) => Direction::Flat,
        (None, None) => return "text-foreground",
    };
    direction_class(Some(price_dir), convention)
}

/// Joins non-empty ISIN and issuer strings into one metadata line.
#[must_use]
pub(crate) fn identity_caption(isin: &str, issuer: &str, isin_label: &str) -> Option<String> {
    let clean_isin = isin.trim();
    let clean_issuer = issuer.trim();
    match (clean_isin.is_empty(), clean_issuer.is_empty()) {
        (true, true) => None,
        (false, true) => Some(format!("{isin_label} {clean_isin}")),
        (true, false) => Some(clean_issuer.to_owned()),
        (false, false) => Some(format!("{isin_label} {clean_isin} · {clean_issuer}")),
    }
}

/// Normalizes an optional string field, turning empty or legacy dash placeholders into [`NO_VALUE`].
#[must_use]
pub(crate) fn optional_text(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .filter(|v| !v.is_empty() && !matches!(*v, "-" | "--"))
        .unwrap_or(NO_VALUE)
        .to_owned()
}

/// A value text styled with a dynamic class string, marking [`NO_VALUE`] with [`missing_value`].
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

/// One rounded metric tile with a label, primary tabular figure, and optional secondary detail.
fn metric_tile(label: &'static str, figure: String, under: Option<String>, locale: Locale) -> View {
    view()
        .app_class(cls(
            "min-w-36 flex-1 basis-0 gap-0.5 rounded-lg bg-muted px-3 py-2",
        ))
        .child(
            text(label)
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground")),
        )
        .child(
            value_text(
                figure,
                "text-sm font-semibold tabular-nums text-foreground",
                locale,
            )
            .number_of_lines(1),
        )
        .children(under.filter(|u| !u.is_empty()).map(|u| {
            text(u)
                .number_of_lines(1)
                .app_class(cls("text-xs tabular-nums text-muted-foreground"))
        }))
}

/// Identity pills (currency, category, rating, status, ISIN, issuer), a 3-up hero strip for mid
/// price, YTM%, and change (% / bps), and responsive analytics tiles for coupon, maturity/remaining
/// years, clean price/accrued interest, and modified duration/G-Spread.
#[component]
pub fn BondQuoteHeader(props: BondQuoteHeaderProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = bond_labels(locale);
        props.snapshot.with(|s| {
            let mut pills: Vec<AnyElement> = Vec::new();
            let currency = s.currency.trim();
            if !currency.is_empty() {
                pills.push(bond_chip(currency.to_owned(), Tone::Outline).into_element());
            }
            if let Some(category) = s
                .category
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty())
            {
                pills.push(bond_chip(category.to_owned(), Tone::Neutral).into_element());
            }
            if let Some(rating) = s.rating.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
                pills.push(bond_chip(rating.to_owned(), rating_tone(rating)).into_element());
            }
            if let Some(status) = s.status.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
                pills.push(bond_chip(status.to_owned(), Tone::Neutral).into_element());
            }
            let meta = identity_caption(&s.isin, &s.issuer, w.isin);
            let identity = (!pills.is_empty() || meta.is_some()).then(|| {
                view()
                    .app_class(cls("gap-1.5"))
                    .children((!pills.is_empty()).then(|| {
                        view()
                            .app_class(cls("flex-row flex-wrap items-center gap-1.5"))
                            .children(pills)
                    }))
                    .children(meta.map(caption))
            });

            let pct = percent_delta(s.change_percent, locale);
            let bps = bps_delta(s.change_bps, locale);
            let ink = price_ink(pct.direction, bps.direction, convention);

            let mid_block = view()
                .app_class(cls("min-w-32 flex-1 basis-0 gap-0.5"))
                .child(
                    text(w.mid_price)
                        .number_of_lines(1)
                        .app_class(cls("text-xs text-muted-foreground")),
                )
                .child(
                    styled_value(
                        bond_price_text(s.price, locale),
                        format!("text-3xl font-semibold tabular-nums {ink}"),
                        locale,
                    )
                    .number_of_lines(1),
                );

            let ytm_block = view()
                .app_class(cls("min-w-24 flex-1 basis-0 gap-0.5"))
                .child(
                    text(w.ytm)
                        .number_of_lines(1)
                        .app_class(cls("text-xs text-muted-foreground")),
                )
                .child(
                    value_text(
                        bond_yield_text(s.ytm_percent, locale),
                        "text-xl font-semibold tabular-nums text-foreground",
                        locale,
                    )
                    .number_of_lines(1),
                );

            let (primary_change, secondary_change) = if pct.direction.is_some() {
                (&pct, bps.direction.is_some().then_some(&bps))
            } else if bps.direction.is_some() {
                (&bps, None)
            } else {
                (&pct, None)
            };

            let change_block = view()
                .app_class(cls("min-w-24 flex-1 basis-0 gap-0.5"))
                .child(
                    text(w.change)
                        .number_of_lines(1)
                        .app_class(cls("text-xs text-muted-foreground")),
                )
                .child(
                    delta_text(primary_change, locale, convention, "text-xl font-semibold")
                        .number_of_lines(1),
                )
                .children(secondary_change.map(|d| {
                    delta_text(d, locale, convention, "text-xs font-medium").number_of_lines(1)
                }));

            let hero = view()
                .app_class(cls("flex-row flex-wrap items-start gap-4"))
                .child(mid_block)
                .child(ytm_block)
                .child(change_block);

            let remaining_under = s.remaining_years.filter(|v| v.is_finite()).map(|y| {
                format!(
                    "{} {}",
                    w.remaining_term,
                    (w.years)(&bond_fixed_text(Some(y), 2, locale))
                )
            });
            let accrued_under = s.accrued_interest.filter(|v| v.is_finite()).map(|ai| {
                format!(
                    "{} {}",
                    w.accrued_interest,
                    bond_fixed_text(Some(ai), 3, locale)
                )
            });
            let g_spread_under = s
                .g_spread_bps
                .filter(|v| v.is_finite())
                .map(|gs| format!("{} {}", w.g_spread, bps_text(Some(gs), locale)));

            let tiles = view()
                .app_class(cls("flex-row flex-wrap gap-2"))
                .child(metric_tile(
                    w.coupon,
                    bond_yield_text(s.coupon_percent, locale),
                    None,
                    locale,
                ))
                .child(metric_tile(
                    w.maturity,
                    optional_text(s.maturity_date.as_deref()),
                    remaining_under,
                    locale,
                ))
                .child(metric_tile(
                    w.clean_price,
                    bond_price_text(s.clean_price, locale),
                    accrued_under,
                    locale,
                ))
                .child(metric_tile(
                    w.modified_duration,
                    bond_fixed_text(s.modified_duration, 2, locale),
                    g_spread_under,
                    locale,
                ));

            view()
                .app_class(cls("gap-3"))
                .children(identity)
                .child(hero)
                .child(tiles)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_delta_handles_signed_flat_missing_and_non_finite() {
        let up = percent_delta(Some(1.25), Locale::En);
        assert_eq!(up.direction, Some(Direction::Up));
        assert_eq!(up.text, "+1.25%");

        let down = percent_delta(Some(-0.42), Locale::ZhHans);
        assert_eq!(down.direction, Some(Direction::Down));
        assert_eq!(down.text, "−0.42%");

        let flat = percent_delta(Some(0.0), Locale::En);
        assert_eq!(flat.direction, Some(Direction::Flat));
        assert_eq!(flat.text, "±0%");

        let neg_zero = percent_delta(Some(-0.0), Locale::En);
        assert_eq!(neg_zero.direction, Some(Direction::Flat));
        assert_eq!(neg_zero.text, "±0%");

        for missing in [None, Some(f64::NAN), Some(f64::INFINITY)] {
            let d = percent_delta(missing, Locale::En);
            assert_eq!(d.direction, None);
            assert_eq!(d.text, NO_VALUE);
        }
    }

    #[test]
    fn price_ink_follows_convention_and_falls_back_to_foreground() {
        assert_eq!(
            price_ink(
                Some(Direction::Up),
                Some(Direction::Down),
                PriceConvention::GreenUp
            ),
            "text-price-up"
        );
        assert_eq!(
            price_ink(Some(Direction::Up), None, PriceConvention::RedUp),
            "text-price-down"
        );
        // A yield fall is a price rise.
        assert_eq!(
            price_ink(None, Some(Direction::Down), PriceConvention::RedUp),
            "text-price-down"
        );
        assert_eq!(
            price_ink(Some(Direction::Flat), None, PriceConvention::GreenUp),
            "text-foreground"
        );
        assert_eq!(
            price_ink(None, None, PriceConvention::GreenUp),
            "text-foreground"
        );
    }

    #[test]
    fn identity_caption_and_optional_text_normalize_blanks() {
        assert_eq!(
            identity_caption(" US912828ZT04 ", " U.S. Treasury ", "ISIN"),
            Some("ISIN US912828ZT04 · U.S. Treasury".to_owned())
        );
        assert_eq!(
            identity_caption("XS2000000001", "", "ISIN"),
            Some("ISIN XS2000000001".to_owned())
        );
        assert_eq!(
            identity_caption("", "Tencent Holdings", "ISIN"),
            Some("Tencent Holdings".to_owned())
        );
        assert_eq!(identity_caption("  ", " ", "ISIN"), None);

        assert_eq!(optional_text(Some(" 2030-05-15 ")), "2030-05-15");
        assert_eq!(optional_text(Some("")), NO_VALUE);
        assert_eq!(optional_text(Some("--")), NO_VALUE);
        assert_eq!(optional_text(Some("-")), NO_VALUE);
        assert_eq!(optional_text(None), NO_VALUE);
    }
}
