//! `<BondCalculator>`: pure client-side interactive Price ↔ YTM bond calculator backed by
//! [`crate::core::bonds`].

use nsh_core::prelude::*;

use super::labels::{BondLabels, bond_labels};
use super::spec::{BondCalculatorSnapshot, BondCompounding, BondDayCount};
use super::{bond_chip, bond_fixed_text, bond_price_text, bond_yield_text, bps_delta};
use crate::base::{Locale, PriceConvention, Tone, direction_class, segmented};
use crate::cards::common::{classes, cls, delta_text, value_text};
use crate::core::bonds::{
    BondDate, BondError, BondTerms, BondValuation, valuate_from_price, valuate_from_yield,
};
use crate::core::format::{self, Direction, NO_VALUE, format_fixed, format_money, format_number};

const MODE_BY_PRICE: usize = 0;
const MODE_BY_YIELD: usize = 1;
const DEFAULT_PRICE: f64 = 100.0;
const DEFAULT_FACE_FALLBACK: f64 = 100_000.0;

const PRICE_STEPS: [(f64, &str); 4] =
    [(-1.0, "−1"), (-0.25, "−0.25"), (0.25, "+0.25"), (1.0, "+1")];
const YIELD_STEPS: [(f64, &str); 4] = [
    (-0.25, "−25bp"),
    (-0.05, "−5bp"),
    (0.05, "+5bp"),
    (0.25, "+25bp"),
];
const FACE_SCALES: [(f64, &str); 4] = [(0.5, "0.5×"), (1.0, "1×"), (2.0, "2×"), (5.0, "5×")];

const DAY_COUNTS: [BondDayCount; 4] = [
    BondDayCount::Act365,
    BondDayCount::Act360,
    BondDayCount::ActAct,
    BondDayCount::Thirty360,
];
const COMPOUNDINGS: [BondCompounding; 3] = [
    BondCompounding::SemiAnnual,
    BondCompounding::Annual,
    BondCompounding::Quarterly,
];

/// The props of [`BondCalculator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BondCalculatorProps {
    /// The bond terms and initial calculator defaults, as the data tool returned them.
    pub snapshot: Prop<BondCalculatorSnapshot>,
    /// The language the figures and words are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// Solving direction of [`BondCalculator`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalculatorMode {
    /// Solve yield to maturity (and risk analytics) from clean price.
    ByPrice,
    /// Solve clean price (and risk analytics) from yield to maturity.
    ByYield,
}

/// User-adjustable calculator parameters evaluated against a [`BondCalculatorSnapshot`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalculatorInputs {
    /// Solving direction (`ByPrice` or `ByYield`).
    pub mode: CalculatorMode,
    /// Clean price per 100 par (used in [`CalculatorMode::ByPrice`]).
    pub price: f64,
    /// Yield to maturity in percent (used in [`CalculatorMode::ByYield`]).
    pub yield_percent: f64,
    /// Notional face value held.
    pub face_value: f64,
    /// Calendar-day offset added to `snapshot.settlement_date`.
    pub day_offset: i32,
    /// Day-count convention for year-fraction calculation.
    pub day_count: BondDayCount,
    /// Coupon compounding frequency.
    pub compounding: BondCompounding,
}

/// Output of evaluating [`compute_calculator`] for a single snapshot and input state.
#[derive(Debug, Clone, PartialEq)]
pub struct CalculatorResult {
    /// Shifted settlement date, or `None` when `snapshot.settlement_date` could not be parsed.
    pub settlement: Option<BondDate>,
    /// Parsed maturity date, or `None` when `snapshot.maturity_date` could not be parsed.
    pub maturity: Option<BondDate>,
    /// Remaining years to maturity under `day_count` when terms are valid.
    pub remaining_years: Option<f64>,
    /// Computed fixed-income valuation or domain error.
    pub valuation: Result<BondValuation, BondError>,
}

/// Evaluates [`BondValuation`] for `snapshot` and interactive `inputs` by parsing and shifting
/// dates with [`BondDate`], building [`BondTerms::from_dates`], and dispatching to
/// [`valuate_from_price`] or [`valuate_from_yield`].
#[must_use]
pub fn compute_calculator(
    snapshot: &BondCalculatorSnapshot,
    inputs: CalculatorInputs,
) -> CalculatorResult {
    let settlement =
        BondDate::parse(&snapshot.settlement_date).map(|d| d.add_days(inputs.day_offset));
    let maturity = BondDate::parse(&snapshot.maturity_date);
    let (Some(settle), Some(mat)) = (settlement, maturity) else {
        return CalculatorResult {
            settlement,
            maturity,
            remaining_years: None,
            valuation: Err(BondError::InvalidTerms),
        };
    };

    let terms = match BondTerms::from_dates(
        inputs.face_value,
        snapshot.coupon_percent,
        settle,
        mat,
        inputs.compounding.core(),
        inputs.day_count.core(),
        snapshot.end_of_month.unwrap_or(false),
    ) {
        Ok(terms) => terms,
        Err(err) => {
            return CalculatorResult {
                settlement: Some(settle),
                maturity: Some(mat),
                remaining_years: None,
                valuation: Err(err),
            };
        }
    };

    let valuation = match inputs.mode {
        CalculatorMode::ByPrice => valuate_from_price(&terms, inputs.price),
        CalculatorMode::ByYield => valuate_from_yield(&terms, inputs.yield_percent),
    };

    CalculatorResult {
        settlement: Some(settle),
        maturity: Some(mat),
        remaining_years: Some(BondDate::year_fraction(
            settle,
            mat,
            inputs.day_count.core(),
        )),
        valuation,
    }
}

fn initial_price(s: &BondCalculatorSnapshot) -> f64 {
    s.default_price
        .filter(|p| p.is_finite() && *p > 0.0)
        .unwrap_or(DEFAULT_PRICE)
}

fn initial_yield(s: &BondCalculatorSnapshot) -> f64 {
    s.default_yield_percent
        .filter(|y| y.is_finite())
        .unwrap_or_else(|| {
            if s.coupon_percent.is_finite() {
                s.coupon_percent
            } else {
                0.0
            }
        })
}

fn step_price(current: f64, delta: f64) -> f64 {
    (((current + delta).max(0.01)) * 1000.0).round() / 1000.0
}

fn step_yield(current: f64, delta: f64) -> f64 {
    (((current + delta).clamp(-50.0, 200.0)) * 10_000.0).round() / 10_000.0
}

const fn mode_from_index(idx: usize) -> CalculatorMode {
    if idx == MODE_BY_YIELD {
        CalculatorMode::ByYield
    } else {
        CalculatorMode::ByPrice
    }
}

const fn day_count_index(dc: BondDayCount) -> usize {
    match dc {
        BondDayCount::Act365 => 0,
        BondDayCount::Act360 => 1,
        BondDayCount::ActAct => 2,
        BondDayCount::Thirty360 => 3,
    }
}

const fn day_count_from_index(idx: usize) -> BondDayCount {
    if idx < DAY_COUNTS.len() {
        DAY_COUNTS[idx]
    } else {
        DAY_COUNTS[0]
    }
}

const fn compounding_index(c: BondCompounding) -> usize {
    match c {
        BondCompounding::SemiAnnual => 0,
        BondCompounding::Annual => 1,
        BondCompounding::Quarterly => 2,
    }
}

const fn compounding_from_index(idx: usize) -> BondCompounding {
    if idx < COMPOUNDINGS.len() {
        COMPOUNDINGS[idx]
    } else {
        COMPOUNDINGS[0]
    }
}

const fn reset_label(locale: Locale) -> &'static str {
    match locale {
        Locale::En => "Reset",
        Locale::ZhHans => "重置",
        Locale::ZhHant | Locale::ZhHk => "重設",
    }
}

const fn error_detail(err: BondError, locale: Locale) -> &'static str {
    match (err, locale) {
        (BondError::NonPositiveTime, Locale::En) => "Settlement date must be before maturity date",
        (BondError::NonPositiveTime, Locale::ZhHans) => "交割日必须早于到期日",
        (BondError::NonPositiveTime, Locale::ZhHant) => "交割日必須早於到期日",
        (BondError::NonPositiveTime, Locale::ZhHk) => "交收日必須早於到期日",

        (BondError::InvalidPrice, Locale::En) => "Clean price must be greater than zero",
        (BondError::InvalidPrice, Locale::ZhHans) => "净价必须大于 0",
        (BondError::InvalidPrice, Locale::ZhHant | Locale::ZhHk) => "淨價必須大於 0",

        (BondError::InvalidYield, Locale::En) => "Yield is outside the valid discounting domain",
        (BondError::InvalidYield, Locale::ZhHans) => "收益率超出有效折现范围",
        (BondError::InvalidYield, Locale::ZhHant) => "殖利率超出有效折現範圍",
        (BondError::InvalidYield, Locale::ZhHk) => "孳息率超出有效折現範圍",

        (BondError::ConvergenceFailed, Locale::En) => "Could not solve yield for this clean price",
        (BondError::ConvergenceFailed, Locale::ZhHans) => "当前净价无法求解收益率",
        (BondError::ConvergenceFailed, Locale::ZhHant) => "目前淨價無法求解殖利率",
        (BondError::ConvergenceFailed, Locale::ZhHk) => "當前淨價無法求解孳息率",

        (BondError::InvalidTerms, Locale::En) => {
            "Check date format (YYYY-MM-DD), coupon, or face value; an end-of-month bond must mature on a month's last day"
        }
        (BondError::InvalidTerms, Locale::ZhHans) => {
            "请检查日期格式（YYYY-MM-DD）、息票率或面值；月末付息债券的到期日须为月末"
        }
        (BondError::InvalidTerms, Locale::ZhHant) => {
            "請檢查日期格式（YYYY-MM-DD）、票面利率或面額；月底付息債券的到期日須為月底"
        }
        (BondError::InvalidTerms, Locale::ZhHk) => {
            "請檢查日期格式（YYYY-MM-DD）、票息率或面值；月底付息債券的到期日須為月底"
        }
    }
}

fn optional_text(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or(NO_VALUE)
        .to_owned()
}

fn format_duration_years(value: f64, w: &BondLabels, locale: Locale) -> String {
    if value.is_finite() {
        (w.years)(&bond_fixed_text(Some(value), 2, locale))
    } else {
        NO_VALUE.to_owned()
    }
}

fn format_principal(value: f64, locale: Locale) -> String {
    if value.is_finite() {
        format_money(Some(value), false, locale.format())
    } else {
        NO_VALUE.to_owned()
    }
}

fn format_face_value(value: f64, locale: Locale) -> String {
    if value.is_finite() {
        format_number(value, locale.format())
    } else {
        NO_VALUE.to_owned()
    }
}

fn format_day_offset(offset: i32, locale: Locale) -> String {
    let unit = format::labels(locale.format()).days.trim();
    if offset > 0 {
        format!("+{offset}{unit}")
    } else if offset < 0 {
        format!("−{}{unit}", offset.unsigned_abs())
    } else {
        format!("0{unit}")
    }
}

/// Interactive pill button for steppers, preset scale chips, and resets.
fn step_button(label: impl Into<SharedString>, active: bool) -> View {
    let label = label.into();
    let (frame, ink) = if active {
        (
            "rounded-md border border-primary bg-primary/10 px-2.5 py-1",
            "text-xs font-semibold tabular-nums text-primary",
        )
    } else {
        (
            "rounded-md border border-border bg-muted px-2.5 py-1 hover:bg-accent",
            "text-xs font-medium tabular-nums text-foreground",
        )
    };
    view()
        .role(AccessibilityRole::Button)
        .accessible(true)
        .label(label.clone())
        .app_class(cls(frame))
        .child(text(label).number_of_lines(1).app_class(cls(ink)))
}

/// A subtle muted tile displaying one computed valuation or risk metric.
fn result_tile(label: impl Into<SharedString>, value: String, locale: Locale) -> View {
    view()
        .app_class(cls(
            "min-w-28 flex-1 basis-0 gap-0.5 rounded-lg bg-muted px-2.5 py-2",
        ))
        .child(
            text(label.into())
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground")),
        )
        .child(
            value_text(
                value,
                "text-sm font-semibold tabular-nums text-foreground",
                locale,
            )
            .number_of_lines(1),
        )
}

/// One cell of the bond summary metadata strip.
fn summary_cell(label: &'static str, value: String, locale: Locale) -> View {
    view()
        .app_class(cls("min-w-24 flex-1 basis-0 gap-0.5"))
        .child(
            text(label)
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground")),
        )
        .child(
            value_text(
                value,
                "text-xs font-medium tabular-nums text-foreground",
                locale,
            )
            .number_of_lines(1),
        )
}

/// Interactive fixed-income bond calculator: switches between solving YTM from Clean Price and
/// Clean Price from YTM, with live steppers for price/yield, notional scale presets, settlement
/// date shifting, day-count and compounding toggles, and full duration/convexity/DV01 output.
#[component]
pub fn BondCalculator(props: BondCalculatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let mode = signal(MODE_BY_PRICE);
    let input_price = signal(props.snapshot.with(initial_price));
    let input_yield = signal(props.snapshot.with(initial_yield));
    let face_value = signal(props.snapshot.with(|s| s.default_face_value));
    let day_offset = signal(0_i32);
    let day_count_idx = signal(
        props
            .snapshot
            .with(|s| day_count_index(s.day_count.unwrap_or_default())),
    );
    let compounding_idx = signal(
        props
            .snapshot
            .with(|s| compounding_index(s.compounding.unwrap_or_default())),
    );

    let summary = dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);
        props.snapshot.with(|s| {
            let currency_badge = (!s.currency.trim().is_empty())
                .then(|| bond_chip(s.currency.trim().to_owned(), Tone::Outline));
            let isin_cell = s
                .isin
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(|isin| summary_cell(w.isin, isin.to_owned(), locale));

            let header = view()
                .app_class(cls("flex-row items-center justify-between gap-2"))
                .child(
                    value_text(
                        optional_text(Some(s.bond_name.as_str())),
                        "flex-1 text-base font-semibold text-foreground",
                        locale,
                    )
                    .number_of_lines(1),
                )
                .children(currency_badge);

            let meta = view()
                .app_class(cls(
                    "flex-row flex-wrap gap-2 rounded-lg bg-muted px-3 py-2",
                ))
                .children(isin_cell)
                .child(summary_cell(
                    w.coupon,
                    bond_yield_text(Some(s.coupon_percent), locale),
                    locale,
                ))
                .child(summary_cell(
                    w.maturity,
                    optional_text(Some(s.maturity_date.as_str())),
                    locale,
                ));

            view().app_class(cls("gap-2")).child(header).child(meta)
        })
    });

    let mode_switch = dynamic(move || {
        let w = bond_labels(props.locale.get());
        segmented(
            [
                (MODE_BY_PRICE, SharedString::from(w.by_price)),
                (MODE_BY_YIELD, SharedString::from(w.by_yield)),
            ],
            mode,
        )
    });

    let inputs_panel = dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);
        let cur_mode = mode_from_index(mode.get());
        let cur_price = input_price.get();
        let cur_yield = input_yield.get();
        let cur_face = face_value.get();
        let cur_offset = day_offset.get();
        let cur_dc = day_count_from_index(day_count_idx.get());

        props.snapshot.with(|s| {
            let base_price = initial_price(s);
            let base_yield = initial_yield(s);
            let base_face = if s.default_face_value.is_finite() && s.default_face_value > 0.0 {
                s.default_face_value
            } else {
                DEFAULT_FACE_FALLBACK
            };
            let reset_text = reset_label(locale);

            let primary_control = match cur_mode {
                CalculatorMode::ByPrice => {
                    let dirty = (cur_price - base_price).abs() > 1e-6;
                    view()
                        .app_class(cls("gap-1.5"))
                        .child(
                            view()
                                .app_class(cls("flex-row items-baseline justify-between gap-2"))
                                .child(
                                    text(w.clean_price).app_class(cls(
                                        "text-xs font-medium text-muted-foreground",
                                    )),
                                )
                                .child(
                                    value_text(
                                        bond_price_text(Some(cur_price), locale),
                                        "text-base font-semibold tabular-nums text-foreground",
                                        locale,
                                    )
                                    .number_of_lines(1),
                                ),
                        )
                        .child(
                            view()
                                .app_class(cls("flex-row flex-wrap items-center gap-1.5"))
                                .children(
                                    PRICE_STEPS
                                        .into_iter()
                                        .map(|(delta, label)| {
                                            step_button(label, false).on_press(
                                                move |_: &PressEvent| {
                                                    input_price
                                                        .set(step_price(input_price.get(), delta));
                                                },
                                            )
                                        })
                                        .collect::<Vec<_>>(),
                                )
                                .children(dirty.then(|| {
                                    step_button(reset_text, false).on_press(
                                        move |_: &PressEvent| {
                                            input_price.set(base_price);
                                        },
                                    )
                                })),
                        )
                }
                CalculatorMode::ByYield => {
                    let dirty = (cur_yield - base_yield).abs() > 1e-6;
                    view()
                        .app_class(cls("gap-1.5"))
                        .child(
                            view()
                                .app_class(cls("flex-row items-baseline justify-between gap-2"))
                                .child(
                                    text(w.ytm).app_class(cls(
                                        "text-xs font-medium text-muted-foreground",
                                    )),
                                )
                                .child(
                                    value_text(
                                        bond_yield_text(Some(cur_yield), locale),
                                        "text-base font-semibold tabular-nums text-foreground",
                                        locale,
                                    )
                                    .number_of_lines(1),
                                ),
                        )
                        .child(
                            view()
                                .app_class(cls("flex-row flex-wrap items-center gap-1.5"))
                                .children(
                                    YIELD_STEPS
                                        .into_iter()
                                        .map(|(delta, label)| {
                                            step_button(label, false).on_press(
                                                move |_: &PressEvent| {
                                                    input_yield
                                                        .set(step_yield(input_yield.get(), delta));
                                                },
                                            )
                                        })
                                        .collect::<Vec<_>>(),
                                )
                                .children(dirty.then(|| {
                                    step_button(reset_text, false).on_press(
                                        move |_: &PressEvent| {
                                            input_yield.set(base_yield);
                                        },
                                    )
                                })),
                        )
                }
            };

            let face_label = if s.currency.trim().is_empty() {
                w.face_value.to_owned()
            } else {
                format!("{} ({})", w.face_value, s.currency.trim())
            };
            let face_control = view()
                .app_class(cls("gap-1.5"))
                .child(
                    view()
                        .app_class(cls("flex-row items-baseline justify-between gap-2"))
                        .child(
                            text(face_label)
                                .app_class(cls("text-xs font-medium text-muted-foreground")),
                        )
                        .child(
                            value_text(
                                format_face_value(cur_face, locale),
                                "text-sm font-semibold tabular-nums text-foreground",
                                locale,
                            )
                            .number_of_lines(1),
                        ),
                )
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap items-center gap-1.5"))
                        .children(
                            FACE_SCALES
                                .into_iter()
                                .map(|(scale, label)| {
                                    let target = (base_face * scale * 100.0).round() / 100.0;
                                    let active = (cur_face - target).abs()
                                        <= (target.abs() * 1e-6).max(1e-6);
                                    step_button(label, active).on_press(move |_: &PressEvent| {
                                        face_value.set(target);
                                    })
                                })
                                .collect::<Vec<_>>(),
                        ),
                );

            let parsed_settle = BondDate::parse(&s.settlement_date).map(|d| d.add_days(cur_offset));
            let parsed_mat = BondDate::parse(&s.maturity_date);
            let settle_text = parsed_settle.map_or_else(
                || optional_text(Some(s.settlement_date.as_str())),
                BondDate::format,
            );
            let term_hint = parsed_settle.zip(parsed_mat).and_then(|(settle, mat)| {
                let years = BondDate::year_fraction(settle, mat, cur_dc.core());
                (years.is_finite() && years > 0.0).then(|| format_duration_years(years, w, locale))
            });
            let day_unit = format::labels(locale.format()).days.trim();
            let minus_day = format!("−1{day_unit}");
            let plus_day = format!("+1{day_unit}");

            let settlement_control = view()
                .app_class(cls("gap-1.5"))
                .child(
                    view()
                        .app_class(cls("flex-row items-baseline justify-between gap-2"))
                        .child(
                            text(w.settlement_date)
                                .app_class(cls("text-xs font-medium text-muted-foreground")),
                        )
                        .child(
                            view()
                                .app_class(cls("flex-row items-baseline gap-1.5"))
                                .child(
                                    value_text(
                                        settle_text,
                                        "text-sm font-semibold tabular-nums text-foreground",
                                        locale,
                                    )
                                    .number_of_lines(1),
                                )
                                .children((cur_offset != 0).then(|| {
                                    text(format_day_offset(cur_offset, locale)).app_class(cls(
                                        "text-xs font-medium tabular-nums text-primary",
                                    ))
                                }))
                                .children(term_hint.map(|term| {
                                    text(term).app_class(cls(
                                        "text-xs tabular-nums text-muted-foreground",
                                    ))
                                })),
                        ),
                )
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap items-center gap-1.5"))
                        .child(
                            step_button(minus_day, false).on_press(move |_: &PressEvent| {
                                day_offset.set(day_offset.get().saturating_sub(1));
                            }),
                        )
                        .child(
                            step_button(plus_day, false).on_press(move |_: &PressEvent| {
                                day_offset.set(day_offset.get().saturating_add(1));
                            }),
                        )
                        .children((cur_offset != 0).then(|| {
                            step_button(reset_text, false).on_press(move |_: &PressEvent| {
                                day_offset.set(0);
                            })
                        })),
                );

            view()
                .app_class(cls("gap-3"))
                .child(primary_control)
                .child(face_control)
                .child(settlement_control)
        })
    });

    let conventions_panel = dynamic(move || {
        let w = bond_labels(props.locale.get());
        view()
            .app_class(cls("flex-row flex-wrap gap-3"))
            .child(
                view()
                    .app_class(cls("gap-1"))
                    .child(
                        text(w.day_count)
                            .app_class(cls("text-xs font-medium text-muted-foreground")),
                    )
                    .child(segmented(
                        [
                            (0, SharedString::from(w.act_365)),
                            (1, SharedString::from(w.act_360)),
                            (2, SharedString::from(w.act_act)),
                            (3, SharedString::from(w.thirty_360)),
                        ],
                        day_count_idx,
                    )),
            )
            .child(
                view()
                    .app_class(cls("gap-1"))
                    .child(
                        text(w.compounding)
                            .app_class(cls("text-xs font-medium text-muted-foreground")),
                    )
                    .child(segmented(
                        [
                            (0, SharedString::from(w.semi_annual)),
                            (1, SharedString::from(w.annual)),
                            (2, SharedString::from(w.quarterly)),
                        ],
                        compounding_idx,
                    )),
            )
    });

    let results_panel = dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = bond_labels(locale);
        let inputs = CalculatorInputs {
            mode: mode_from_index(mode.get()),
            price: input_price.get(),
            yield_percent: input_yield.get(),
            face_value: face_value.get(),
            day_offset: day_offset.get(),
            day_count: day_count_from_index(day_count_idx.get()),
            compounding: compounding_from_index(compounding_idx.get()),
        };

        props.snapshot.with(|s| {
            let computed = compute_calculator(s, inputs);
            match computed.valuation {
                Err(err) => view()
                    .app_class(cls("gap-1 rounded-lg bg-warning/10 px-3 py-2.5"))
                    .child(
                        text(w.invalid_input)
                            .app_class(cls("text-xs font-semibold text-warning")),
                    )
                    .child(
                        text(error_detail(err, locale))
                            .app_class(cls("text-xs text-warning")),
                    ),
                Ok(val) => {
                    let (primary_label, primary_value, primary_delta, counterpart_label, counterpart_value) =
                        match inputs.mode {
                            CalculatorMode::ByPrice => {
                                let delta_view = s
                                    .default_yield_percent
                                    .filter(|base| base.is_finite())
                                    .and_then(|base| {
                                        let diff_bps = (val.ytm_percent - base) * 100.0;
                                        (diff_bps.abs() >= 0.05).then(|| {
                                            let d = bps_delta(Some(diff_bps), locale);
                                            delta_text(&d, locale, convention, "text-xs font-medium")
                                                .number_of_lines(1)
                                        })
                                    });
                                (
                                    w.ytm,
                                    bond_yield_text(Some(val.ytm_percent), locale),
                                    delta_view,
                                    w.clean_price,
                                    bond_price_text(Some(val.clean_price), locale),
                                )
                            }
                            CalculatorMode::ByYield => {
                                let delta_view = s
                                    .default_price
                                    .filter(|base| base.is_finite())
                                    .and_then(|base| {
                                        let diff = val.clean_price - base;
                                        (diff.is_finite() && diff.abs() >= 0.0005).then(|| {
                                            let dir = if diff > 0.0 {
                                                Direction::Up
                                            } else {
                                                Direction::Down
                                            };
                                            text(format_fixed(
                                                Some(diff),
                                                3,
                                                true,
                                                locale.format(),
                                            ))
                                            .number_of_lines(1)
                                            .app_class(classes(format!(
                                                "text-xs font-medium tabular-nums {}",
                                                direction_class(Some(dir), convention)
                                            )))
                                        })
                                    });
                                (
                                    w.clean_price,
                                    bond_price_text(Some(val.clean_price), locale),
                                    delta_view,
                                    w.ytm,
                                    bond_yield_text(Some(val.ytm_percent), locale),
                                )
                            }
                        };

                    let principal_label = if s.currency.trim().is_empty() {
                        w.estimated_principal.to_owned()
                    } else {
                        format!("{} ({})", w.estimated_principal, s.currency.trim())
                    };

                    let hero = view()
                        .app_class(cls(
                            "flex-row flex-wrap items-end justify-between gap-3 rounded-lg bg-primary/10 px-3 py-2.5",
                        ))
                        .child(
                            view()
                                .app_class(cls("gap-0.5"))
                                .child(
                                    text(primary_label)
                                        .number_of_lines(1)
                                        .app_class(cls("text-xs font-medium text-primary")),
                                )
                                .child(
                                    view()
                                        .app_class(cls("flex-row items-baseline gap-2"))
                                        .child(
                                            value_text(
                                                primary_value,
                                                "text-2xl font-semibold tabular-nums text-primary",
                                                locale,
                                            )
                                            .number_of_lines(1),
                                        )
                                        .children(primary_delta),
                                ),
                        )
                        .child(
                            view()
                                .app_class(cls("items-end gap-0.5"))
                                .child(
                                    text(principal_label)
                                        .number_of_lines(1)
                                        .app_class(cls("text-xs text-muted-foreground")),
                                )
                                .child(
                                    value_text(
                                        format_principal(val.estimated_principal, locale),
                                        "text-base font-semibold tabular-nums text-foreground",
                                        locale,
                                    )
                                    .number_of_lines(1),
                                ),
                        );

                    let pricing_grid = view()
                        .app_class(cls("flex-row flex-wrap gap-2"))
                        .child(result_tile(counterpart_label, counterpart_value, locale))
                        .child(result_tile(
                            w.dirty_price,
                            bond_price_text(Some(val.dirty_price), locale),
                            locale,
                        ))
                        .child(result_tile(
                            w.accrued_interest,
                            bond_price_text(Some(val.accrued_interest), locale),
                            locale,
                        ))
                        .child(result_tile(
                            w.current_yield,
                            bond_yield_text(val.current_yield_percent, locale),
                            locale,
                        ));

                    let risk_grid = view()
                        .app_class(cls("flex-row flex-wrap gap-2"))
                        .child(result_tile(
                            w.modified_duration,
                            format_duration_years(val.modified_duration, w, locale),
                            locale,
                        ))
                        .child(result_tile(
                            w.macaulay_duration,
                            format_duration_years(val.macaulay_duration, w, locale),
                            locale,
                        ))
                        .child(result_tile(
                            w.convexity,
                            bond_fixed_text(Some(val.convexity), 2, locale),
                            locale,
                        ))
                        .child(result_tile(
                            w.dv01,
                            bond_fixed_text(Some(val.dv01), 4, locale),
                            locale,
                        ));

                    view()
                        .app_class(cls("gap-2"))
                        .child(hero)
                        .child(pricing_grid)
                        .child(risk_grid)
                }
            }
        })
    });

    view()
        .app_class(cls("gap-3"))
        .child(summary)
        .child(mode_switch)
        .child(inputs_panel)
        .child(conventions_panel)
        .child(results_panel)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_snapshot() -> BondCalculatorSnapshot {
        BondCalculatorSnapshot {
            bond_name: "US Treasury 4.5% 2031".into(),
            isin: Some("US912828XY12".into()),
            currency: "USD".into(),
            coupon_percent: 4.5,
            maturity_date: "2031-06-15".into(),
            settlement_date: "2026-06-15".into(),
            default_face_value: 200_000.0,
            default_price: Some(98.5),
            default_yield_percent: Some(4.85),
            day_count: Some(BondDayCount::Act365),
            compounding: Some(BondCompounding::SemiAnnual),
            end_of_month: None,
        }
    }

    #[test]
    fn computes_by_price_and_by_yield_roundtrip() {
        let s = sample_snapshot();
        let by_price = compute_calculator(
            &s,
            CalculatorInputs {
                mode: CalculatorMode::ByPrice,
                price: 98.5,
                yield_percent: 4.85,
                face_value: 200_000.0,
                day_offset: 0,
                day_count: BondDayCount::Act365,
                compounding: BondCompounding::SemiAnnual,
            },
        );
        let val_p = by_price.valuation.expect("valid valuation from price");
        assert!((val_p.clean_price - 98.5).abs() < 1e-9);
        assert!(val_p.ytm_percent > s.coupon_percent);
        assert!((val_p.estimated_principal - 197_000.0).abs() < 1e-6);
        assert!(val_p.modified_duration > 0.0);
        assert!(val_p.macaulay_duration > val_p.modified_duration);
        assert!(val_p.convexity > 0.0);
        assert!(val_p.dv01 > 0.0);

        let by_yield = compute_calculator(
            &s,
            CalculatorInputs {
                mode: CalculatorMode::ByYield,
                price: 100.0,
                yield_percent: val_p.ytm_percent,
                face_value: 200_000.0,
                day_offset: 0,
                day_count: BondDayCount::Act365,
                compounding: BondCompounding::SemiAnnual,
            },
        );
        let val_y = by_yield.valuation.expect("valid valuation from yield");
        assert!((val_y.clean_price - 98.5).abs() < 1e-9);
        assert!((val_y.dirty_price - val_p.dirty_price).abs() < 1e-9);
    }

    #[test]
    fn settlement_at_or_after_maturity_and_invalid_dates_error() {
        let s = sample_snapshot();

        let past_maturity = compute_calculator(
            &s,
            CalculatorInputs {
                mode: CalculatorMode::ByPrice,
                price: 100.0,
                yield_percent: 4.5,
                face_value: 200_000.0,
                day_offset: 2000,
                day_count: BondDayCount::Act365,
                compounding: BondCompounding::SemiAnnual,
            },
        );
        assert_eq!(past_maturity.valuation, Err(BondError::NonPositiveTime));
        assert!(past_maturity.settlement.is_some());
        assert!(past_maturity.remaining_years.is_none());

        let mut same_day = sample_snapshot();
        same_day.settlement_date = same_day.maturity_date.clone();
        let at_maturity = compute_calculator(
            &same_day,
            CalculatorInputs {
                mode: CalculatorMode::ByYield,
                price: 100.0,
                yield_percent: 4.5,
                face_value: 200_000.0,
                day_offset: 0,
                day_count: BondDayCount::Act365,
                compounding: BondCompounding::SemiAnnual,
            },
        );
        assert_eq!(at_maturity.valuation, Err(BondError::NonPositiveTime));

        // An end-of-month bond cannot mature mid-month (2031-06-15).
        let mut mid_month = sample_snapshot();
        mid_month.end_of_month = Some(true);
        let mid_month = compute_calculator(
            &mid_month,
            CalculatorInputs {
                mode: CalculatorMode::ByYield,
                price: 100.0,
                yield_percent: 4.5,
                face_value: 200_000.0,
                day_offset: 0,
                day_count: BondDayCount::Act365,
                compounding: BondCompounding::SemiAnnual,
            },
        );
        assert_eq!(mid_month.valuation, Err(BondError::InvalidTerms));

        let mut bad_date = sample_snapshot();
        bad_date.settlement_date = "not-a-date".into();
        let invalid = compute_calculator(
            &bad_date,
            CalculatorInputs {
                mode: CalculatorMode::ByYield,
                price: 100.0,
                yield_percent: 4.5,
                face_value: 200_000.0,
                day_offset: 0,
                day_count: BondDayCount::ActAct,
                compounding: BondCompounding::Annual,
            },
        );
        assert_eq!(invalid.valuation, Err(BondError::InvalidTerms));
        assert!(invalid.settlement.is_none());

        let mut bad_mat = sample_snapshot();
        bad_mat.maturity_date = "2031-02-30".into();
        let invalid_mat = compute_calculator(
            &bad_mat,
            CalculatorInputs {
                mode: CalculatorMode::ByPrice,
                price: 100.0,
                yield_percent: 4.5,
                face_value: 200_000.0,
                day_offset: 0,
                day_count: BondDayCount::Thirty360,
                compounding: BondCompounding::Quarterly,
            },
        );
        assert_eq!(invalid_mat.valuation, Err(BondError::InvalidTerms));
        assert!(invalid_mat.maturity.is_none());
    }

    #[test]
    fn step_helpers_keep_bounds_and_clean_decimals() {
        assert!((step_price(100.0, -0.25) - 99.75).abs() < 1e-12);
        assert!((step_price(0.5, -1.0) - 0.01).abs() < 1e-12);
        assert!((step_yield(4.5, 0.05) - 4.55).abs() < 1e-12);
        assert!((step_yield(4.5, -0.25) - 4.25).abs() < 1e-12);
    }
}
