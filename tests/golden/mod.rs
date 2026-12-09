//! fin-ui's expected outputs under `tests/fixtures/`, one `{"input":…,"output":…}` case per line.
//!
//! Run the golden tests with `FIN_UI_BLESS=1` to rewrite each case whose output changed from the current
//! code. Inputs and unchanged cases keep their bytes, so the fixture diff shows only behavior changes.

use std::path::Path;

use serde::de::IgnoredAny;
use serde_json::{Deserializer, Value};

const INPUT: &str = r#"  {"input":"#;
const OUTPUT: &str = r#","output":"#;

/// Checks every case of `tests/fixtures/{fixture}` against `run(input)`, or rewrites it under `FIN_UI_BLESS`.
pub fn check(name: &str, fixture: &str, run: impl Fn(&Value) -> Value) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    let bless = std::env::var_os("FIN_UI_BLESS").is_some();
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let cases = lines.len() - 1;
    assert!(
        cases > 1 && lines[0] == "[" && lines[cases] == "]",
        "{fixture}: expected one case per line inside [ ]"
    );
    let mut changed = false;
    for (index, line) in lines[1..cases].iter_mut().enumerate() {
        let (body, comma) = line
            .strip_suffix(',')
            .map_or((line.as_str(), ""), |body| (body, ","));
        let case: Value = serde_json::from_str(body)
            .unwrap_or_else(|error| panic!("{fixture}[{index}]: {error}"));
        let input = &case["input"];
        let label = input["name"]
            .as_str()
            .or_else(|| input["item"]["name"].as_str())
            .unwrap_or("");
        let actual = run(input);
        let Some(mismatch) = mismatch(
            &actual,
            &case["output"],
            &format!("{name}[{index}] {label}"),
        ) else {
            continue;
        };
        assert!(bless, "{mismatch}");
        let rest = body
            .strip_prefix(INPUT)
            .unwrap_or_else(|| panic!("{fixture}[{index}]: input must come first"));
        let mut values = Deserializer::from_str(rest).into_iter::<IgnoredAny>();
        values.next();
        let raw_input = &rest[..values.byte_offset()];
        assert!(rest[raw_input.len()..].starts_with(OUTPUT));
        let output = integral(actual);
        *line = format!("{INPUT}{raw_input}{OUTPUT}{output}}}{comma}");
        changed = true;
    }
    if changed {
        std::fs::write(&path, lines.join("\n") + "\n")
            .unwrap_or_else(|error| panic!("cannot write {}: {error}", path.display()));
    }
}

// Writes a whole f64 as an integer (`10000`, not `10000.0`), as the existing fixtures spell numbers.
fn integral(value: Value) -> Value {
    match value {
        Value::Number(number) => match number.as_f64() {
            Some(f)
                if !number.is_i64()
                    && !number.is_u64()
                    && f.fract() == 0.0
                    && f.abs() <= 2f64.powi(53) =>
            {
                Value::from(f as i64)
            }
            _ => Value::Number(number),
        },
        Value::Array(items) => Value::Array(items.into_iter().map(integral).collect()),
        Value::Object(map) => {
            Value::Object(map.into_iter().map(|(k, v)| (k, integral(v))).collect())
        }
        other => other,
    }
}

// JSON serialization may spell the same binary64 number differently. Compare numeric bits and string bytes,
// then check array order and object membership.
fn mismatch(actual: &Value, expected: &Value, path: &str) -> Option<String> {
    match (actual, expected) {
        (Value::String(a), Value::String(e)) => {
            (a.as_bytes() != e.as_bytes()).then(|| format!("{path}: {a:?} != {e:?}"))
        }
        (Value::Number(a), Value::Number(e)) => (a.as_f64().unwrap().to_bits()
            != e.as_f64().unwrap().to_bits())
        .then(|| format!("{path}: {a} != {e}")),
        (Value::Array(a), Value::Array(e)) => {
            if a.len() != e.len() {
                return Some(format!("{path}: array length {} != {}", a.len(), e.len()));
            }
            a.iter()
                .zip(e)
                .enumerate()
                .find_map(|(index, (a, e))| mismatch(a, e, &format!("{path}[{index}]")))
        }
        (Value::Object(a), Value::Object(e)) => {
            if !a.keys().eq(e.keys()) {
                return Some(format!("{path}: object keys differ"));
            }
            e.iter()
                .find_map(|(key, e)| mismatch(&a[key], e, &format!("{path}.{key}")))
        }
        _ => (actual != expected).then(|| format!("{path}: {actual} != {expected}")),
    }
}
