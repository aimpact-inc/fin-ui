//! Byte-for-byte golden verification of `fin_ui::core::format` against
//! `tests/fixtures/format.json` dumped from `byok-sdk`'s TypeScript formatter.

use std::collections::BTreeMap;

use fin_ui::core::format::{
    AmountUnit, ChangeUnit, Comparison, Delta, Direction, Figure, Locale, Measure, NO_VALUE,
    figure_value, format_change, format_difference, format_figure, format_percent_change,
};

const FIXTURE_JSON: &str = include_str!("fixtures/format.json");

#[derive(Debug, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    fn as_object(&self) -> &BTreeMap<String, Json> {
        match self {
            Self::Object(map) => map,
            other => panic!("expected JSON object, got {other:?}"),
        }
    }

    fn as_array(&self) -> &[Json] {
        match self {
            Self::Array(items) => items,
            other => panic!("expected JSON array, got {other:?}"),
        }
    }

    fn as_str(&self) -> &str {
        match self {
            Self::String(s) => s,
            other => panic!("expected JSON string, got {other:?}"),
        }
    }
}

struct Parser<'a> {
    src: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            src: input.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while let Some(&b) = self.src.get(self.pos) {
            if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn expect_byte(&mut self, expected: u8) {
        let actual = self.src.get(self.pos).copied();
        assert_eq!(
            actual,
            Some(expected),
            "expected {:?} at byte {}, got {:?}",
            expected as char,
            self.pos,
            actual.map(|b| b as char)
        );
        self.pos += 1;
    }

    fn parse_value(&mut self) -> Json {
        self.skip_ws();
        match self.peek() {
            Some(b'n') => {
                self.expect_literal(b"null");
                Json::Null
            }
            Some(b't') => {
                self.expect_literal(b"true");
                Json::Bool(true)
            }
            Some(b'f') => {
                self.expect_literal(b"false");
                Json::Bool(false)
            }
            Some(b'"') => Json::String(self.parse_string()),
            Some(b'[') => self.parse_array(),
            Some(b'{') => self.parse_object(),
            Some(b'-' | b'0'..=b'9') => Json::Number(self.parse_number()),
            other => panic!("unexpected byte {other:?} at offset {}", self.pos),
        }
    }

    fn expect_literal(&mut self, lit: &[u8]) {
        assert!(
            self.src[self.pos..].starts_with(lit),
            "expected literal {:?} at offset {}",
            std::str::from_utf8(lit),
            self.pos
        );
        self.pos += lit.len();
    }

    fn parse_hex4(&mut self) -> u16 {
        let slice = &self.src[self.pos..self.pos + 4];
        let s = std::str::from_utf8(slice).expect("valid ASCII hex escape");
        self.pos += 4;
        u16::from_str_radix(s, 16).expect("valid hex digits in \\uXXXX escape")
    }

    fn parse_string(&mut self) -> String {
        self.expect_byte(b'"');
        let mut out = String::new();
        while self.pos < self.src.len() {
            let b = self.src[self.pos];
            if b == b'"' {
                self.pos += 1;
                return out;
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = self.src[self.pos];
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let code = self.parse_hex4();
                        if (0xD800..=0xDBFF).contains(&code) {
                            self.expect_literal(b"\\u");
                            let low = self.parse_hex4();
                            assert!((0xDC00..=0xDFFF).contains(&low), "invalid surrogate pair");
                            let cp = 0x10000
                                + (((u32::from(code) - 0xD800) << 10) | (u32::from(low) - 0xDC00));
                            out.push(char::from_u32(cp).expect("valid unicode scalar"));
                        } else {
                            out.push(
                                char::from_u32(u32::from(code)).expect("valid unicode scalar"),
                            );
                        }
                    }
                    other => panic!(
                        "unsupported escape \\{} at offset {}",
                        other as char, self.pos
                    ),
                }
            } else {
                let start = self.pos;
                while self.pos < self.src.len()
                    && self.src[self.pos] != b'"'
                    && self.src[self.pos] != b'\\'
                {
                    self.pos += 1;
                }
                let chunk = std::str::from_utf8(&self.src[start..self.pos]).expect("valid UTF-8");
                out.push_str(chunk);
            }
        }
        panic!("unterminated JSON string");
    }

    fn parse_number(&mut self) -> f64 {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let s = std::str::from_utf8(&self.src[start..self.pos]).expect("ASCII number");
        s.parse::<f64>().expect("valid JSON f64")
    }

    fn parse_array(&mut self) -> Json {
        self.expect_byte(b'[');
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Json::Array(items);
        }
        loop {
            items.push(self.parse_value());
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Json::Array(items);
                }
                other => panic!("expected ',' or ']' at offset {}, got {other:?}", self.pos),
            }
        }
    }

    fn parse_object(&mut self) -> Json {
        self.expect_byte(b'{');
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Json::Object(map);
        }
        loop {
            self.skip_ws();
            let key = self.parse_string();
            self.skip_ws();
            self.expect_byte(b':');
            let value = self.parse_value();
            map.insert(key, value);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Json::Object(map);
                }
                other => panic!("expected ',' or '}}' at offset {}, got {other:?}", self.pos),
            }
        }
    }
}

fn parse_json(input: &str) -> Json {
    let mut parser = Parser::new(input);
    let value = parser.parse_value();
    parser.skip_ws();
    assert_eq!(parser.pos, parser.src.len(), "trailing bytes in JSON");
    value
}

fn decode_number(value: &Json) -> Option<f64> {
    match value {
        Json::Null => None,
        Json::Number(n) => Some(*n),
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
        other => panic!("unknown unit {other:?}"),
    }
}

fn decode_measure(input: &BTreeMap<String, Json>) -> Measure {
    let kind = input["kind"].as_str();
    match kind {
        "amount" => Measure::Amount(decode_unit(input["unit"].as_str())),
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

fn decode_locale(input: &BTreeMap<String, Json>) -> Locale {
    let tag = input["locale"].as_str();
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
    let obj = output.as_object();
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
    let text = obj["text"].as_str().to_owned();
    Delta { direction, text }
}

fn assert_delta_bytes(
    actual: &Delta,
    expected: &Delta,
    idx: usize,
    input: &BTreeMap<String, Json>,
) {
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
    input: &BTreeMap<String, Json>,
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
    let cases = root.as_array();
    assert!(
        cases.len() >= 1000,
        "expected comprehensive golden suite, got only {} cases",
        cases.len()
    );

    let mut counts = BTreeMap::<&str, usize>::new();

    for (idx, case) in cases.iter().enumerate() {
        let obj = case.as_object();
        let input = obj["input"].as_object();
        let output = &obj["output"];
        let fn_name = input["fn"].as_str();
        *counts.entry(fn_name).or_insert(0) += 1;

        match fn_name {
            "formatFigure" => {
                let figure = Figure::new(decode_measure(input), decode_number(&input["value"]));
                let locale = decode_locale(input);
                let actual = format_figure(figure, locale);
                let expected = output.as_str();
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
                let change_unit = decode_change_unit(input["changeUnit"].as_str());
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
