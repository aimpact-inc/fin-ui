//! Finance figure, delta, and CSV value formatting.
//!
//! First ported from `byok-sdk`'s finance formatter (`format.ts`, `labels.ts`, and `noValue.ts`,
//! our own MIT code); fin-ui now owns these rules and their expected outputs in
//! `tests/fixtures/format.json`. Numbers follow JavaScript `Intl.NumberFormat` and IEEE 754 decimal
//! rounding semantics across `en`, `zh-Hans`, and `zh-Hant` without external ICU crates.
//! [`Measure::Price`] and [`Measure::Quantity`] are fin-ui's own rules for crypto prices and holdings.

mod decimal;

pub use decimal::format_number;

use decimal::{subtract, to_fixed_number, to_precision_number};

/// Displayed text for a missing value (`byok-sdk` ADR-056 O7, ADR-053 D7.2–D7.4):
/// empty string rather than a dash that could be misread as a value.
pub const NO_VALUE: &str = "";

/// Supported display locales matching `RoleLocale` in `byok-sdk`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    /// English (`en`): K / M / B / T scales, ` d`, ` pp`.
    En,
    /// Simplified Chinese (`zh-Hans`): 万 / 亿 / 万亿 scales, ` 天`, ` 个百分点`.
    ZhHans,
    /// Traditional Chinese (`zh-Hant`): 萬 / 億 / 萬億 scales, ` 天`, ` 個百分點`.
    ZhHant,
}

impl Locale {
    /// Parses a BCP 47 tag (`"en"`, `"zh-Hans"`, `"zh-Hant"`).
    #[must_use]
    pub fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "en" => Some(Self::En),
            "zh-Hans" => Some(Self::ZhHans),
            "zh-Hant" => Some(Self::ZhHant),
            _ => None,
        }
    }

    /// Returns the canonical BCP 47 tag for this locale.
    #[must_use]
    pub const fn as_tag(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::ZhHans => "zh-Hans",
            Self::ZhHant => "zh-Hant",
        }
    }
}

/// Locale-specific labels required by figure and delta formatting (`labels.ts` in `byok-sdk`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FormatLabels {
    /// Threshold-and-suffix pairs for shortening large numbers, ordered smallest to largest.
    pub scales: &'static [(f64, &'static str)],
    /// Suffix appended to [`Measure::Days`] figures.
    pub days: &'static str,
    /// Suffix appended to percentage-point changes (`pp`).
    pub points: &'static str,
    /// Suffix appended to [`Measure::Bps`] basis-point figures (` bp`).
    pub bps: &'static str,
}

const EN_LABELS: FormatLabels = FormatLabels {
    scales: &[(1e3, "K"), (1e6, "M"), (1e9, "B"), (1e12, "T")],
    days: " d",
    points: " pp",
    bps: " bp",
};

const ZH_HANS_LABELS: FormatLabels = FormatLabels {
    scales: &[(1e4, "万"), (1e8, "亿"), (1e12, "万亿")],
    days: " 天",
    points: " 个百分点",
    bps: " bp",
};

const ZH_HANT_LABELS: FormatLabels = FormatLabels {
    scales: &[(1e4, "萬"), (1e8, "億"), (1e12, "萬億")],
    days: " 天",
    points: " 個百分點",
    bps: " bp",
};

/// Returns the formatting labels for `locale`.
#[must_use]
pub const fn labels(locale: Locale) -> &'static FormatLabels {
    match locale {
        Locale::En => &EN_LABELS,
        Locale::ZhHans => &ZH_HANS_LABELS,
        Locale::ZhHant => &ZH_HANT_LABELS,
    }
}

/// Unit scale declared alongside an [`Measure::Amount`] figure (`AmountUnit` in `byok-sdk`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AmountUnit {
    /// Unscaled (`1`).
    One,
    /// Thousands (`1e3`).
    Thousand,
    /// Ten-thousands (`1e4`, 万 / 萬).
    TenThousand,
    /// Millions (`1e6`).
    Million,
    /// Hundred-millions (`1e8`, 亿 / 億).
    HundredMillion,
    /// Trillions (`1e12`, 万亿 / 萬億).
    Trillion,
}

impl AmountUnit {
    /// Numeric multiplier represented by this unit.
    #[must_use]
    pub const fn size(self) -> f64 {
        match self {
            Self::One => 1.0,
            Self::Thousand => 1e3,
            Self::TenThousand => 1e4,
            Self::Million => 1e6,
            Self::HundredMillion => 1e8,
            Self::Trillion => 1e12,
        }
    }
}

/// Declared figure kind (`Measure` in `byok-sdk` ADR-053 D7.4). Only `Amount` carries an [`AmountUnit`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Measure {
    /// Monetary or balance-sheet amount with an explicit unit scale, shortened with locale scales.
    Amount(AmountUnit),
    /// Per-share figure (e.g., price, EPS), keeping all significant digits without shortening.
    PerShare,
    /// Percentage value (`1.23` means `1.23%`), keeping all significant digits without shortening.
    Percent,
    /// Ratio or valuation multiple (e.g., P/E, EV/EBITDA), suffixed with `×`.
    Ratio,
    /// Discrete count (e.g., shares, holders), shortened with locale scales.
    Count,
    /// Duration in days (e.g., DSO, DIO), suffixed with the locale's day label.
    Days,
    /// Market price rounded to `sig_digits` significant digits (`1..=17`), never dropping an integer digit:
    /// `67,432.15` at 4 shows `67,432`, not `67,430`. Four or more leading fractional zeros collapse into a
    /// subscript count, `0.00000183` -> `0.0₅183`; [`spoken_digits`] writes them out for screen readers.
    Price { sig_digits: u8 },
    /// Holding of an asset cut (never rounded up) to `decimals` places (`0..=100`) with trailing zeros trimmed,
    /// so a balance never shows more than is held: `0.99996` at 4 is `0.9999`. A non-zero holding below the last
    /// place shows as a floor (`<0.0001`), never as `0`. The caller supplies the asset symbol.
    Quantity { decimals: u8 },
    /// A rate already in percent at exactly `places` decimals (`0..=100`) with its sign always written, as a funding
    /// rate is quoted: `0.01` at 4 is `+0.0100%`. Unlike [`Measure::Percent`] it keeps trailing zeros, so rates line
    /// up, and has no `<0.01%` floor, which would hide a typical funding rate.
    Rate { places: u8 },
    /// A difference between two percentages, in percentage points (`2` -> `2 pp` / `2 个百分点` / `2 個百分點`),
    /// keeping all significant digits.
    Points,
    /// Basis points (`25` -> `25 bp`, `-5.5` -> `−5.5 bp`, `0` -> `0 bp`), keeping all significant digits.
    Bps,
}

impl Measure {
    /// The measure a difference of two figures of this measure is written in: two percentages or rates differ in
    /// percentage points, anything else in its own measure.
    #[must_use]
    pub const fn difference(self) -> Self {
        match self {
            Self::Percent | Self::Rate { .. } => Self::Points,
            other => other,
        }
    }
}

/// A single finance figure: its declared [`Measure`] and optional numeric value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Figure {
    pub measure: Measure,
    pub value: Option<f64>,
}

impl Figure {
    /// Constructs a [`Figure`].
    #[must_use]
    pub const fn new(measure: Measure, value: Option<f64>) -> Self {
        Self { measure, value }
    }
}

/// Two values of one [`Measure`] compared as `current - previous`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Comparison {
    pub measure: Measure,
    pub current: Option<f64>,
    pub previous: Option<f64>,
}

impl Comparison {
    /// Constructs a [`Comparison`].
    #[must_use]
    pub const fn new(measure: Measure, current: Option<f64>, previous: Option<f64>) -> Self {
        Self {
            measure,
            current,
            previous,
        }
    }
}

/// Sign direction of a delta (`PriceDirection` in `byok-sdk`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
    Flat,
}

impl Direction {
    /// Leading directional mark and sign prefix (`▲ +`, `▼ −`, `• ±`).
    #[must_use]
    pub const fn mark(self) -> &'static str {
        match self {
            Self::Up => "▲ +",
            Self::Down => "▼ −",
            Self::Flat => "• ±",
        }
    }
}

/// Formatted change with its semantic [`Direction`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delta {
    /// `None` when the underlying value is missing, which is not a flat move.
    pub direction: Option<Direction>,
    pub text: String,
}

/// Unit of a precomputed change value (`ChangeUnit` in `byok-sdk`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChangeUnit {
    /// Relative percentage change (`1.23` -> `▲ +1.23%`).
    Percent,
    /// Percentage-point difference (`2` -> `▲ +2 pp` / `▲ +2 个百分点` / `▲ +2 個百分點`).
    Pp,
    /// Absolute difference formatted using the figure's own [`Measure`].
    Abs,
}

/// Shortens a non-negative magnitude using the locale's scale thresholds, rounding to 2 decimals.
///
/// After rounding at each threshold, `shown = rounded * size`
/// determines whether the figure promotes into the next scale (e.g. `999,999` -> `1M`, not `1,000K`).
fn scaled(magnitude: f64, locale: Locale) -> String {
    let mut text = format_number(magnitude, locale);
    let mut shown = magnitude;
    for &(size, suffix) in labels(locale).scales {
        if shown < size {
            break;
        }
        let rounded = to_fixed_number(magnitude / size, 2);
        text = format!("{}{suffix}", format_number(rounded, locale));
        shown = rounded * size;
    }
    text
}

/// Leading fractional zeros from which a price writes their count as a subscript (`0.0₅183`).
const SUBSCRIPT_FROM_ZEROS: usize = 4;

const SUBSCRIPT_DIGITS: [char; 10] = ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'];

/// Rounds a non-negative price to `sig_digits` significant digits, or to its integer digits when it has more.
fn price(magnitude: f64, sig_digits: u8, locale: Locale) -> String {
    assert!(
        (1..=17).contains(&sig_digits),
        "Price sig_digits must be in 1..=17, got {sig_digits}"
    );
    if !magnitude.is_finite() {
        return format_number(magnitude, locale);
    }
    // binary64 carries at most 17 significant digits, so a longer integer part has nothing left to round.
    let integer_digits = if magnitude >= 1.0 {
        format!("{:.0}", magnitude.trunc()).len()
    } else {
        0
    };
    let precision = usize::from(sig_digits).max(integer_digits).min(17);
    let text = format_number(to_precision_number(magnitude, precision), locale);
    // Counted after rounding: 0.00009999 at 3 digits is 0.0001, three zeros and no subscript.
    let Some(fraction) = text.strip_prefix("0.") else {
        return text;
    };
    let zeros = fraction.len() - fraction.trim_start_matches('0').len();
    if zeros < SUBSCRIPT_FROM_ZEROS {
        return text;
    }
    let count: String = zeros
        .to_string()
        .bytes()
        .map(|digit| SUBSCRIPT_DIGITS[usize::from(digit - b'0')])
        .collect();
    format!("0.0{count}{}", &fraction[zeros..])
}

/// Cuts a non-negative finite holding to `decimals` places: the digits of its shortest decimal past the last place
/// are dropped, so no binary noise (`0.29` as `0.28999…`) loses a unit.
fn cut(magnitude: f64, decimals: usize) -> f64 {
    let digits = magnitude.to_string();
    match digits.split_once('.') {
        Some((whole, fraction)) if fraction.len() > decimals => {
            let kept = &fraction[..decimals];
            let text = if kept.is_empty() {
                whole.to_owned()
            } else {
                format!("{whole}.{kept}")
            };
            text.parse().expect("a cut decimal parses")
        }
        _ => magnitude,
    }
}

/// Cuts a non-negative holding to `decimals` places. The floor sits here, beside the cut, so a delta that cuts to
/// nothing also reads `▲ +<0.0001` rather than `▲ +0`.
fn quantity(magnitude: f64, decimals: u8, locale: Locale) -> String {
    assert!(
        decimals <= 100,
        "Quantity decimals must be in 0..=100, got {decimals}"
    );
    if !magnitude.is_finite() {
        return format_number(magnitude, locale);
    }
    let rounded = cut(magnitude, usize::from(decimals));
    if rounded == 0.0 && magnitude > 0.0 {
        let floor = match decimals {
            0 => "1".to_owned(),
            places => format!("0.{}1", "0".repeat(usize::from(places) - 1)),
        };
        return format!("<{floor}");
    }
    format_number(rounded, locale)
}

/// The text with each subscript zero count of a [`Measure::Price`] written out (`0.0₅183` -> `0.00000183`),
/// for what a screen reader says; `None` when the text has none and reads as shown.
#[must_use]
pub fn spoken_digits(text: &str) -> Option<String> {
    let subscript = |ch: char| SUBSCRIPT_DIGITS.iter().position(|&digit| digit == ch);
    if !text.chars().any(|ch| subscript(ch).is_some()) {
        return None;
    }
    let mut out = String::with_capacity(text.len() + 16);
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        // The shown zero comes right before its count, which includes it.
        if ch == '0' && chars.peek().copied().and_then(subscript).is_some() {
            let mut zeros = 0;
            while let Some(digit) = chars.peek().copied().and_then(subscript) {
                zeros = zeros * 10 + digit;
                chars.next();
            }
            out.extend(std::iter::repeat_n('0', zeros));
        } else {
            out.push(ch);
        }
    }
    Some(out)
}

fn format_magnitude(measure: Measure, magnitude: f64, locale: Locale) -> String {
    match measure {
        Measure::Amount(unit) => {
            // 15 significant digits remove binary product noise: 1.005 * 1e3 -> 1,005.
            scaled(to_precision_number(magnitude * unit.size(), 15), locale)
        }
        Measure::Count => scaled(magnitude, locale),
        Measure::PerShare => format_number(magnitude, locale),
        Measure::Percent => format!("{}%", format_number(magnitude, locale)),
        Measure::Ratio => format!("{}×", format_number(magnitude, locale)),
        Measure::Days => format!(
            "{}{}",
            format_number(magnitude, locale),
            labels(locale).days
        ),
        Measure::Price { sig_digits } => price(magnitude, sig_digits, locale),
        Measure::Quantity { decimals } => quantity(magnitude, decimals, locale),
        Measure::Rate { places } => {
            format!("{}%", fixed(magnitude, usize::from(places), false, locale))
        }
        Measure::Points => format!(
            "{}{}",
            format_number(magnitude, locale),
            labels(locale).points
        ),
        Measure::Bps => format!("{}{}", format_number(magnitude, locale), labels(locale).bps),
    }
}

fn format_delta(value: Option<f64>, format_mag: impl FnOnce(f64) -> String) -> Delta {
    let Some(v) = value else {
        return Delta {
            direction: None,
            text: NO_VALUE.to_owned(),
        };
    };
    let direction = if v > 0.0 {
        Direction::Up
    } else if v < 0.0 {
        Direction::Down
    } else {
        Direction::Flat
    };
    Delta {
        direction: Some(direction),
        text: format!("{}{}", direction.mark(), format_mag(v.abs())),
    }
}

/// Returns a figure's unscaled numeric value as exported to CSV (`figureValue` in `byok-sdk`).
///
/// For [`Measure::Amount`], multiplies by `unit.size()` and rounds to 15 significant digits
/// (`ECMA-262 §21.1.3.5`) to eliminate binary multiplication noise (e.g. `1.5` `HundredMillion`
/// becomes `150_000_000.0`). Other kinds return `figure.value` unchanged; missing values return `None`.
#[must_use]
pub fn figure_value(figure: Figure) -> Option<f64> {
    let value = figure.value?;
    Some(match figure.measure {
        Measure::Amount(unit) => to_precision_number(value * unit.size(), 15),
        Measure::PerShare
        | Measure::Percent
        | Measure::Ratio
        | Measure::Count
        | Measure::Days
        | Measure::Price { .. }
        | Measure::Quantity { .. }
        | Measure::Rate { .. }
        | Measure::Points
        | Measure::Bps => value,
    })
}

/// Formats a [`Figure`] for display in `locale` (`formatFigure` in `byok-sdk`).
///
/// Uses Unicode minus sign U+2212 (`−`) for negative values, returns [`NO_VALUE`] (`""`) when
/// missing, and applies locale-specific scaling for [`Measure::Amount`] and [`Measure::Count`].
/// A non-zero [`Measure::Percent`] below 0.01 in magnitude shows as `<0.01%` / `−<0.01%`. A [`Measure::Rate`]
/// writes a `+` before a positive value that survives rounding.
#[must_use]
pub fn format_figure(figure: Figure, locale: Locale) -> String {
    let Some(value) = figure.value else {
        return NO_VALUE.to_owned();
    };
    if let Measure::Rate { places } = figure.measure {
        return format!("{}%", fixed(value, usize::from(places), true, locale));
    }
    let sign = if value < 0.0 { "−" } else { "" };
    let magnitude = value.abs();
    // A disclosed level such as a 0.004% stake must not read as no stake. Display only: figure_value
    // stays raw, and deltas keep their digits because the ▲ / ▼ mark already carries the direction.
    if figure.measure == Measure::Percent && magnitude > 0.0 && magnitude < 0.01 {
        return format!("{sign}<0.01%");
    }
    format!(
        "{sign}{}",
        format_magnitude(figure.measure, magnitude, locale)
    )
}

/// `value` rounded to exactly `places` decimals and grouped, trailing zeros kept: a `−` before a negative value
/// that survives rounding, and a `+` before a positive one when `signed`.
fn fixed(value: f64, places: usize, signed: bool, locale: Locale) -> String {
    let rounded = to_fixed_number(value.abs(), places);
    let sign = if value < 0.0 && rounded > 0.0 {
        "−"
    } else if signed && rounded > 0.0 {
        "+"
    } else {
        ""
    };
    let mut digits = format_number(rounded, locale);
    let shown = digits.split_once('.').map(|(_, fraction)| fraction.len());
    if shown.is_none() && places > 0 {
        digits.push('.');
    }
    digits.extend(std::iter::repeat_n('0', places - shown.unwrap_or(0)));
    format!("{sign}{digits}")
}

/// Formats a sum of money in ones of its currency, as a statement shows it: never shortened, grouped, always two
/// decimals (`8,412.60`). `signed` writes a `+` before a gain, as a gain or loss column does; a loss always has its
/// `−`. Missing is [`NO_VALUE`].
#[must_use]
pub fn format_money(value: Option<f64>, signed: bool, locale: Locale) -> String {
    value.map_or_else(
        || NO_VALUE.to_owned(),
        |value| fixed(value, 2, signed, locale),
    )
}

/// Formats a figure with exactly `places` decimals, grouped, trailing zeros kept, as a quote board shows an option's
/// Delta (`0.38`, `−0.62`) or Greeks (`0.035`). `signed` writes a `+` before a positive value. Missing is
/// [`NO_VALUE`].
#[must_use]
pub fn format_fixed(value: Option<f64>, places: u8, signed: bool, locale: Locale) -> String {
    value.map_or_else(
        || NO_VALUE.to_owned(),
        |value| fixed(value, usize::from(places), signed, locale),
    )
}

/// Formats a rate already in percent as a [`Measure::Rate`] at `places`: a funding rate of `0.01` at 4 places is
/// `+0.0100%`, `-0.005` is `−0.0050%`, and zero is `0.0000%`. It is a level, not a change, so it carries no ▲ / ▼
/// mark.
#[must_use]
pub fn format_signed_percent(value: Option<f64>, places: u8, locale: Locale) -> String {
    format_figure(Figure::new(Measure::Rate { places }, value), locale)
}

/// Formats a plain number with exactly `places` decimals and its sign always written, as a z-score reads: `1.84` at
/// 1 place is `+1.8`, `-1.84` is `−1.8`, and a value that rounds to zero is `0.0`. Missing is [`NO_VALUE`].
#[must_use]
pub fn format_signed_number(value: Option<f64>, places: u8, locale: Locale) -> String {
    value.map_or_else(
        || NO_VALUE.to_owned(),
        |value| fixed(value, usize::from(places), true, locale),
    )
}

/// Formats a signed basis-point value at `places` decimal places (`0..=100`) with its semantic
/// [`Direction`] and no directional triangle mark: `12.5` at 1 place is `+12.5 bp`
/// ([`Direction::Up`]), `-4.0` is `−4.0 bp` ([`Direction::Down`]), and a value that rounds to zero
/// is `0.0 bp` ([`Direction::Flat`]). Missing or non-finite values return `direction: None` and
/// [`NO_VALUE`].
#[must_use]
pub fn format_signed_bps(value: Option<f64>, places: u8, locale: Locale) -> Delta {
    assert!(places <= 100, "Bps places must be in 0..=100, got {places}");
    let Some(v) = value.filter(|v| v.is_finite()) else {
        return Delta {
            direction: None,
            text: NO_VALUE.to_owned(),
        };
    };
    let places = usize::from(places);
    let rounded = to_fixed_number(v.abs(), places);
    let direction = if rounded == 0.0 {
        Direction::Flat
    } else if v > 0.0 {
        Direction::Up
    } else {
        Direction::Down
    };
    let text = format!("{}{}", fixed(v, places, true, locale), labels(locale).bps);
    Delta {
        direction: Some(direction),
        text,
    }
}

/// Formats a [`Figure`] as [`format_figure`] does, with a `+` before a positive value, as a net flow reads: `12.3`
/// hundred million in zh-Hans is `+12.3亿`, `-0.4` is `−4,000万`, and zero has no sign. Missing is [`NO_VALUE`].
#[must_use]
pub fn format_signed_figure(figure: Figure, locale: Locale) -> String {
    let text = format_figure(figure, locale);
    match figure.value {
        Some(value) if value > 0.0 => format!("+{text}"),
        _ => text,
    }
}

/// Formats the difference `current - previous` of two figures of the same [`Measure`]
/// (`formatDifference` in `byok-sdk`).
///
/// Preserves the inputs' decimal precision without binary subtraction noise (up to 100 decimal
/// places), written in the measure's [`Measure::difference`]: two [`Measure::Percent`] figures differ in percentage
/// points (`pp` / `个百分点` / `個百分點`).
#[must_use]
pub fn format_difference(comparison: Comparison, locale: Locale) -> Delta {
    let diff = match (comparison.current, comparison.previous) {
        (Some(current), Some(previous)) => Some(subtract(current, previous)),
        _ => None,
    };
    let measure = comparison.measure.difference();
    format_delta(diff, |mag| format_magnitude(measure, mag, locale))
}

/// Formats a relative change already expressed as a percentage (`formatPercentChange` in `byok-sdk`,
/// ADR-053 Q11): `1.23` formats as `▲ +1.23%`.
#[must_use]
pub fn format_percent_change(value: Option<f64>) -> Delta {
    format_percent_change_in(value, Locale::En)
}

/// Locale-aware variant of [`format_percent_change`]. Output is identical across all locales for
/// every finite value and infinity; differs only for `NaN` (`"非數值"` in `zh-Hant`).
#[must_use]
pub fn format_percent_change_in(value: Option<f64>, locale: Locale) -> Delta {
    format_delta(value, |mag| format!("{}%", format_number(mag, locale)))
}

/// Formats a precomputed change value according to `unit` (`formatChange` in `byok-sdk`).
#[must_use]
pub fn format_change(
    measure: Measure,
    value: Option<f64>,
    unit: ChangeUnit,
    locale: Locale,
) -> Delta {
    match unit {
        ChangeUnit::Percent => format_percent_change_in(value, locale),
        ChangeUnit::Pp => format_delta(value, |mag| format_magnitude(Measure::Points, mag, locale)),
        ChangeUnit::Abs => format_delta(value, |mag| format_magnitude(measure, mag, locale)),
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_signed_figure_marks_a_positive_value() {
        let amount = |v| {
            let figure = Figure::new(Measure::Amount(AmountUnit::HundredMillion), v);
            super::format_signed_figure(figure, Locale::ZhHans)
        };
        assert_eq!(amount(Some(12.3)), "+12.3亿");
        assert_eq!(amount(Some(-0.4)), "−4,000万");
        assert_eq!(amount(Some(0.0)), "0");
        assert_eq!(amount(None), "");
    }

    #[test]
    fn money_keeps_two_decimals_and_is_never_shortened() {
        let m = |v, signed| super::format_money(v, signed, Locale::ZhHans);
        assert_eq!(m(Some(1_286_420.35), false), "1,286,420.35");
        assert_eq!(m(Some(8412.6), true), "+8,412.60");
        assert_eq!(m(Some(-11284.664), true), "−11,284.66");
        assert_eq!(m(Some(90_049.0), false), "90,049.00");
        assert_eq!(m(Some(-0.001), true), "0.00");
        assert_eq!(m(None, true), "");
    }
    use super::*;

    #[test]
    fn locale_tags_round_trip() {
        for (tag, loc) in [
            ("en", Locale::En),
            ("zh-Hans", Locale::ZhHans),
            ("zh-Hant", Locale::ZhHant),
        ] {
            assert_eq!(Locale::from_tag(tag), Some(loc));
            assert_eq!(loc.as_tag(), tag);
        }
        assert_eq!(Locale::from_tag("fr"), None);
    }

    #[test]
    fn exact_half_away_from_zero_rounding() {
        assert_eq!(to_fixed_number(0.125, 2), 0.13);
        assert_eq!(to_fixed_number(1.125, 2), 1.13);
        assert_eq!(to_fixed_number(1.625, 2), 1.63);
        assert_eq!(to_fixed_number(1.005, 2), 1.0);
        assert_eq!(to_fixed_number(2.5, 0), 3.0);
        assert_eq!(to_fixed_number(-2.5, 0), -3.0);
        assert!(!to_fixed_number(-0.0, 2).is_sign_negative());
        assert!(to_fixed_number(-0.001, 2).is_sign_negative());
        assert_eq!(to_precision_number(999_999_999_999_999.5, 15), 1e15);
        assert_eq!(
            to_precision_number(999_999_999_999_998.5, 15),
            999_999_999_999_999.0
        );
        assert_eq!(to_precision_number(f64::MAX, 15), f64::INFINITY);
        assert_eq!(
            to_precision_number(f64::from_bits(1), 15),
            f64::from_bits(1)
        );
    }

    #[test]
    fn format_number_handles_extremes_and_non_finite() {
        assert_eq!(format_number(0.0, Locale::En), "0");
        assert_eq!(format_number(-0.0, Locale::En), "-0");
        assert_eq!(format_number(f64::INFINITY, Locale::En), "∞");
        assert_eq!(format_number(f64::NEG_INFINITY, Locale::En), "-∞");
        assert_eq!(format_number(f64::NAN, Locale::En), "NaN");
        assert_eq!(format_number(f64::NAN, Locale::ZhHans), "NaN");
        assert_eq!(format_number(f64::NAN, Locale::ZhHant), "非數值");
        assert_eq!(
            format_number(1e-21, Locale::En),
            format!("0.{}1", "0".repeat(20))
        );
    }
}
