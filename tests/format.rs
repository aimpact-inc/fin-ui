//! Golden outputs of `fin_ui::core::format` in `tests/fixtures/format.json` (see `golden` for `FIN_UI_BLESS`).

mod golden;

use std::cell::RefCell;
use std::collections::BTreeMap;

use fin_ui::core::format::{
    AmountUnit, ChangeUnit, Comparison, Delta, Direction, Figure, Locale, Measure, NO_VALUE,
    figure_value, format_change, format_difference, format_figure, format_percent_change,
    format_signed_percent, spoken_digits,
};
use serde_json::{Map, Value as Json, json};

trait Expect {
    fn object(&self) -> &Map<String, Json>;
    fn string(&self) -> &str;
}

impl Expect for Json {
    fn object(&self) -> &Map<String, Json> {
        self.as_object()
            .unwrap_or_else(|| panic!("expected JSON object, got {self:?}"))
    }

    fn string(&self) -> &str {
        self.as_str()
            .unwrap_or_else(|| panic!("expected JSON string, got {self:?}"))
    }
}

fn decode_number(value: &Json) -> Option<f64> {
    match value {
        Json::Null => None,
        Json::Number(n) => Some(n.as_f64().expect("finite JSON number")),
        Json::String(s) => match s.as_str() {
            "-0" => Some(-0.0),
            "NaN" => Some(f64::NAN),
            "Infinity" => Some(f64::INFINITY),
            "-Infinity" => Some(f64::NEG_INFINITY),
            other => panic!("unexpected numeric sentinel {other:?}"),
        },
        other => panic!("expected number/sentinel/null, got {other:?}"),
    }
}

fn decode_unit(unit: &str) -> AmountUnit {
    match unit {
        "one" => AmountUnit::One,
        "thousand" => AmountUnit::Thousand,
        "ten_thousand" => AmountUnit::TenThousand,
        "million" => AmountUnit::Million,
        "hundred_million" => AmountUnit::HundredMillion,
        "trillion" => AmountUnit::Trillion,
        other => panic!("unknown unit {other:?}"),
    }
}

fn decode_measure(input: &Map<String, Json>) -> Measure {
    let kind = input["kind"].string();
    match kind {
        "amount" => Measure::Amount(decode_unit(input["unit"].string())),
        "per_share" => {
            assert!(!input.contains_key("unit"));
            Measure::PerShare
        }
        "percent" => {
            assert!(!input.contains_key("unit"));
            Measure::Percent
        }
        "ratio" => {
            assert!(!input.contains_key("unit"));
            Measure::Ratio
        }
        "count" => {
            assert!(!input.contains_key("unit"));
            Measure::Count
        }
        "days" => {
            assert!(!input.contains_key("unit"));
            Measure::Days
        }
        "price" => Measure::Price {
            sig_digits: digits(&input["sigDigits"]),
        },
        "quantity" => Measure::Quantity {
            decimals: digits(&input["decimals"]),
        },
        other => panic!("unknown measure kind {other:?}"),
    }
}

fn digits(value: &Json) -> u8 {
    let digits = value
        .as_u64()
        .unwrap_or_else(|| panic!("expected digit count, got {value:?}"));
    u8::try_from(digits).expect("digit count fits u8")
}

fn decode_locale(input: &Map<String, Json>) -> Locale {
    let tag = input["locale"].string();
    Locale::from_tag(tag).unwrap_or_else(|| panic!("unknown locale {tag:?}"))
}

fn decode_change_unit(value: &str) -> ChangeUnit {
    match value {
        "percent" => ChangeUnit::Percent,
        "pp" => ChangeUnit::Pp,
        "abs" => ChangeUnit::Abs,
        other => panic!("unknown changeUnit {other:?}"),
    }
}

fn encode_number(value: Option<f64>) -> Json {
    match value {
        None => Json::Null,
        Some(v) if v == 0.0 && v.is_sign_negative() => json!("-0"),
        Some(v) if v.is_nan() => json!("NaN"),
        Some(f64::INFINITY) => json!("Infinity"),
        Some(f64::NEG_INFINITY) => json!("-Infinity"),
        Some(v) => json!(v),
    }
}

fn encode_delta(delta: Delta) -> Json {
    let direction = delta.direction.map(|direction| match direction {
        Direction::Up => "up",
        Direction::Down => "down",
        Direction::Flat => "flat",
    });
    json!({ "direction": direction, "text": delta.text })
}

#[test]
fn format_matches_golden_fixture() {
    let counts = RefCell::new(BTreeMap::<String, usize>::new());
    golden::check("format", "format.json", |input| {
        let input = input.object();
        let fn_name = input["fn"].string();
        *counts.borrow_mut().entry(fn_name.to_owned()).or_insert(0) += 1;
        match fn_name {
            "formatFigure" => {
                let figure = Figure::new(decode_measure(input), decode_number(&input["value"]));
                json!(format_figure(figure, decode_locale(input)))
            }
            "formatDifference" => {
                let comparison = Comparison::new(
                    decode_measure(input),
                    decode_number(&input["current"]),
                    decode_number(&input["previous"]),
                );
                encode_delta(format_difference(comparison, decode_locale(input)))
            }
            "formatPercentChange" => {
                encode_delta(format_percent_change(decode_number(&input["value"])))
            }
            "formatChange" => encode_delta(format_change(
                decode_measure(input),
                decode_number(&input["value"]),
                decode_change_unit(input["changeUnit"].string()),
                decode_locale(input),
            )),
            "figureValue" => {
                let figure = Figure::new(decode_measure(input), decode_number(&input["value"]));
                encode_number(figure_value(figure))
            }
            other => panic!("unknown fn {other:?}"),
        }
    });

    let counts = counts.into_inner();
    assert!(
        counts.values().sum::<usize>() >= 1000,
        "expected comprehensive golden suite, got {counts:?}"
    );
    for name in [
        "formatFigure",
        "formatDifference",
        "formatPercentChange",
        "formatChange",
        "figureValue",
    ] {
        assert!(counts[name] > 0, "no {name} cases");
    }
}

#[test]
fn missing_values_use_no_value_constant() {
    assert_eq!(NO_VALUE, "");
    for locale in [Locale::En, Locale::ZhHans, Locale::ZhHant] {
        assert_eq!(
            format_figure(
                Figure::new(Measure::Amount(AmountUnit::Million), None),
                locale
            ),
            NO_VALUE
        );
        let diff = format_difference(Comparison::new(Measure::Percent, None, Some(1.0)), locale);
        assert_eq!(diff.direction, None);
        assert_eq!(diff.text, NO_VALUE);
    }
    let pct = format_percent_change(None);
    assert_eq!(pct.direction, None);
    assert_eq!(pct.text, NO_VALUE);
    assert_eq!(
        figure_value(Figure::new(
            Measure::Amount(AmountUnit::HundredMillion),
            None
        )),
        None
    );
}

#[test]
fn trillion_amount_unit_scales_by_1e12() {
    let figure = Figure::new(Measure::Amount(AmountUnit::Trillion), Some(1.5));
    assert_eq!(format_figure(figure, Locale::En), "1.5T");
    assert_eq!(figure_value(figure), Some(1.5e12));
}

#[test]
fn spoken_digits_write_out_subscript_zero_counts() {
    let price = Measure::Price { sig_digits: 4 };
    let tiny = format_figure(Figure::new(price, Some(-0.000_000_000_001_83)), Locale::En);
    assert_eq!(tiny, "−0.0₁₁183");
    assert_eq!(spoken_digits(&tiny).as_deref(), Some("−0.00000000000183"));
    let delta = format_difference(
        Comparison::new(price, Some(0.000_001_95), Some(0.000_001_83)),
        Locale::En,
    );
    assert_eq!(spoken_digits(&delta.text).as_deref(), Some("▲ +0.00000012"));
    let plain = format_figure(Figure::new(price, Some(0.000_183)), Locale::En);
    assert_eq!(spoken_digits(&plain), None);
}

#[test]
fn signed_percent_keeps_its_places_and_sign() {
    let rate = |value| format_signed_percent(value, 4, Locale::En);
    assert_eq!(rate(Some(0.01)), "+0.0100%");
    assert_eq!(rate(Some(-0.005)), "−0.0050%");
    // No <0.01% floor, and a level that rounds to nothing has no sign.
    assert_eq!(rate(Some(0.0003)), "+0.0003%");
    assert_eq!(rate(Some(-0.00001)), "0.0000%");
    assert_eq!(rate(Some(0.0)), "0.0000%");
    // An exact binary tie rounds away from zero, as toFixed does.
    assert_eq!(rate(Some(0.03125)), "+0.0313%");
    assert_eq!(rate(Some(1.5)), "+1.5000%");
    assert_eq!(rate(None), NO_VALUE);
}

#[test]
fn a_spread_of_percentages_reads_in_percentage_points() {
    assert_eq!(Measure::Percent.difference(), Measure::Points);
    assert_eq!(Measure::Rate { places: 2 }.difference(), Measure::Points);
    assert_eq!(Measure::Ratio.difference(), Measure::Ratio);
    let spread = |locale| format_figure(Figure::new(Measure::Points, Some(19.17)), locale);
    assert_eq!(spread(Locale::En), "19.17 pp");
    assert_eq!(spread(Locale::ZhHans), "19.17 个百分点");
    assert_eq!(spread(Locale::ZhHant), "19.17 個百分點");
}

#[test]
fn format_module_exports_match_core_functions() {
    use fin_ui::base::Locale as DisplayLocale;
    use fin_ui::cards::spec::ChangeKind;
    use fin_ui::exports::{FigureValue, FinanceExports};
    use nsh_core::element::from_json;

    let amount = Figure::new(Measure::Amount(AmountUnit::Trillion), Some(1.5));
    let tiny = Figure::new(Measure::Percent, Some(0.004));
    let comparison = Comparison::new(Measure::Percent, Some(1.2), Some(1.1));

    for locale in [
        DisplayLocale::En,
        DisplayLocale::ZhHans,
        DisplayLocale::ZhHant,
        DisplayLocale::ZhHk,
    ] {
        assert_eq!(
            FinanceExports::format_figure(amount, locale),
            format_figure(amount, locale.format())
        );
        assert_eq!(
            FinanceExports::format_figure(tiny, locale),
            format_figure(tiny, locale.format())
        );
        assert_eq!(
            FinanceExports::format_difference(comparison, locale),
            format_difference(comparison, locale.format())
        );
        assert_eq!(
            FinanceExports::format_change(
                Measure::Percent,
                FigureValue(Some(-2.0)),
                ChangeKind::Pp,
                locale
            ),
            format_change(
                Measure::Percent,
                Some(-2.0),
                ChangeUnit::Pp,
                locale.format()
            )
        );
    }

    assert_eq!(
        FinanceExports::format_percent_change(Some(1.23)),
        format_percent_change(Some(1.23))
    );
    assert_eq!(
        FinanceExports::format_percent_change(None),
        format_percent_change(None)
    );
    assert_eq!(FinanceExports::figure_value(amount), figure_value(amount));
    assert_eq!(
        FinanceExports::figure_value(Figure::new(Measure::Percent, None)),
        None
    );

    // Unknown kind is rejected even when value is missing.
    assert!(from_json::<Figure>(&json!({ "kind": "constructor", "value": null })).is_err());
    assert!(from_json::<Figure>(&json!({ "kind": "amount", "value": 1.0 })).is_err());
    assert_eq!(
        from_json::<Figure>(&json!({ "kind": "amount", "unit": "trillion", "value": 1.5 }))
            .unwrap(),
        amount
    );

    assert_eq!(
        from_json::<Measure>(&json!({ "kind": "price", "sigDigits": 4 })).unwrap(),
        Measure::Price { sig_digits: 4 }
    );
    assert_eq!(
        from_json::<Measure>(&json!({ "kind": "quantity", "decimals": 8 })).unwrap(),
        Measure::Quantity { decimals: 8 }
    );
    assert!(from_json::<Measure>(&json!({ "kind": "quantity", "decimals": 101 })).is_err());
    assert_eq!(
        from_json::<Measure>(&json!({ "kind": "rate", "places": 4 })).unwrap(),
        Measure::Rate { places: 4 }
    );
    assert_eq!(
        from_json::<Measure>(&json!({ "kind": "points" })).unwrap(),
        Measure::Points
    );
}
