//! Byte-for-byte golden verification of `fin_ui::core::format` against
//! `tests/fixtures/format.json` dumped from `byok-sdk`'s TypeScript formatter.

use std::collections::BTreeMap;

use fin_ui::core::format::{
    AmountUnit, ChangeUnit, Comparison, Delta, Direction, Figure, Locale, Measure, NO_VALUE,
    figure_value, format_change, format_difference, format_figure, format_percent_change,
};
use serde_json::{Map, Value as Json};

const FIXTURE_JSON: &str = include_str!("fixtures/format.json");

trait Expect {
    fn object(&self) -> &Map<String, Json>;
    fn array(&self) -> &[Json];
    fn string(&self) -> &str;
}

impl Expect for Json {
    fn object(&self) -> &Map<String, Json> {
        self.as_object()
            .unwrap_or_else(|| panic!("expected JSON object, got {self:?}"))
    }

    fn array(&self) -> &[Json] {
        self.as_array()
            .unwrap_or_else(|| panic!("expected JSON array, got {self:?}"))
    }

    fn string(&self) -> &str {
        self.as_str()
            .unwrap_or_else(|| panic!("expected JSON string, got {self:?}"))
    }
}

fn parse_json(input: &str) -> Json {
    serde_json::from_str(input).expect("fixture is valid JSON")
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
        other => panic!("unknown measure kind {other:?}"),
    }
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

fn decode_delta(output: &Json) -> Delta {
    let obj = output.object();
    let direction = match &obj["direction"] {
        Json::Null => None,
        Json::String(s) => Some(match s.as_str() {
            "up" => Direction::Up,
            "down" => Direction::Down,
            "flat" => Direction::Flat,
            other => panic!("unknown direction {other:?}"),
        }),
        other => panic!("expected direction string or null, got {other:?}"),
    };
    let text = obj["text"].string().to_owned();
    Delta { direction, text }
}

fn assert_delta_bytes(actual: &Delta, expected: &Delta, idx: usize, input: &Map<String, Json>) {
    assert_eq!(
        actual.direction, expected.direction,
        "case #{idx} direction mismatch for input {input:?}"
    );
    assert_eq!(
        actual.text.as_bytes(),
        expected.text.as_bytes(),
        "case #{idx} text byte mismatch for input {input:?}: actual={:?} expected={:?}",
        actual.text,
        expected.text
    );
}

fn assert_opt_f64_bits(
    actual: Option<f64>,
    expected: Option<f64>,
    idx: usize,
    input: &Map<String, Json>,
) {
    match (actual, expected) {
        (None, None) => {}
        (Some(a), Some(e)) if a.is_nan() && e.is_nan() => {}
        (Some(a), Some(e)) => assert_eq!(
            a.to_bits(),
            e.to_bits(),
            "case #{idx} float bit mismatch for input {input:?}: actual={a:?} ({:#x}) expected={e:?} ({:#x})",
            a.to_bits(),
            e.to_bits()
        ),
        (a, e) => {
            panic!("case #{idx} option mismatch for input {input:?}: actual={a:?} expected={e:?}")
        }
    }
}

#[test]
fn golden_matches_byok_sdk_byte_for_byte() {
    let root = parse_json(FIXTURE_JSON);
    let cases = root.array();
    assert!(
        cases.len() >= 1000,
        "expected comprehensive golden suite, got only {} cases",
        cases.len()
    );

    let mut counts = BTreeMap::<&str, usize>::new();

    for (idx, case) in cases.iter().enumerate() {
        let obj = case.object();
        let input = obj["input"].object();
        let output = &obj["output"];
        let fn_name = input["fn"].string();
        *counts.entry(fn_name).or_insert(0) += 1;

        match fn_name {
            "formatFigure" => {
                let figure = Figure::new(decode_measure(input), decode_number(&input["value"]));
                let locale = decode_locale(input);
                let actual = format_figure(figure, locale);
                let expected = output.string();
                assert_eq!(
                    actual.as_bytes(),
                    expected.as_bytes(),
                    "case #{idx} formatFigure mismatch for input {input:?}: actual={actual:?} expected={expected:?}"
                );
            }
            "formatDifference" => {
                let comparison = Comparison::new(
                    decode_measure(input),
                    decode_number(&input["current"]),
                    decode_number(&input["previous"]),
                );
                let locale = decode_locale(input);
                let actual = format_difference(comparison, locale);
                let expected = decode_delta(output);
                assert_delta_bytes(&actual, &expected, idx, input);
            }
            "formatPercentChange" => {
                let value = decode_number(&input["value"]);
                let actual = format_percent_change(value);
                let expected = decode_delta(output);
                assert_delta_bytes(&actual, &expected, idx, input);
            }
            "formatChange" => {
                let measure = decode_measure(input);
                let value = decode_number(&input["value"]);
                let change_unit = decode_change_unit(input["changeUnit"].string());
                let locale = decode_locale(input);
                let actual = format_change(measure, value, change_unit, locale);
                let expected = decode_delta(output);
                assert_delta_bytes(&actual, &expected, idx, input);
            }
            "figureValue" => {
                let figure = Figure::new(decode_measure(input), decode_number(&input["value"]));
                let actual = figure_value(figure);
                let expected = decode_number(output);
                assert_opt_f64_bits(actual, expected, idx, input);
            }
            other => panic!("unknown fn {other:?} in case #{idx}"),
        }
    }

    assert!(counts["formatFigure"] > 0);
    assert!(counts["formatDifference"] > 0);
    assert!(counts["formatPercentChange"] > 0);
    assert!(counts["formatChange"] > 0);
    assert!(counts["figureValue"] > 0);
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
