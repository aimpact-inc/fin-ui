//! `packages/fin-ui-spec` is a projection of the Rust snapshot contract: these tests regenerate it in memory and
//! check that it is committed as generated, that its schema says what NSH's decoder does, and that fin-ui's limits
//! are only finance bounds.

mod generate;

use std::collections::BTreeMap;
use std::path::Path;

use fin_ui::base::Locale;
use fin_ui::cards::spec::*;
use fin_ui::exports::FinanceComponent;
use nsh_core::element::{JsValue, from_json};
use serde_json::{Map, Value, json};

use generate::{REGEN, Spec};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn package_matches_the_rust_spec() {
    let mut files = Spec::read(root()).files();
    assert_eq!(
        files,
        Spec::read(root()).files(),
        "generation is deterministic"
    );
    // Apache-2.0 section 4 requires the published tarball to carry the license and NOTICE.
    for name in ["LICENSE", "NOTICE"] {
        let text = std::fs::read_to_string(root().join(name))
            .unwrap_or_else(|e| panic!("cannot read {name}: {e}"));
        files.push((name, text));
    }
    let bless = std::env::var_os("FIN_UI_BLESS").is_some();
    let mut stale = Vec::new();
    for (name, text) in files {
        let path = root().join("packages/fin-ui-spec").join(name);
        if std::fs::read_to_string(&path).ok().as_deref() == Some(text.as_str()) {
            continue;
        }
        if bless {
            std::fs::write(&path, text)
                .unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
        } else {
            stale.push(name);
        }
    }
    assert!(
        stale.is_empty(),
        "packages/fin-ui-spec/{{{}}} differ from src/cards/spec: run `{REGEN}`",
        stale.join(",")
    );
}

type Decode = fn(&Value) -> Result<(), String>;

fn decode<T: JsValue>(value: &Value) -> Result<(), String> {
    from_json::<T>(value).map(|_| ()).map_err(|error| error.0)
}

/// NSH's decoder for every contract type. A new spec type adds its name here.
macro_rules! decoders {
    ($($name:ident),+ $(,)?) => {
        BTreeMap::from([$((stringify!($name), decode::<$name> as Decode)),+])
    };
}

fn decoders() -> BTreeMap<&'static str, Decode> {
    decoders![
        AdjustmentBasis,
        AmountMetric,
        AmountMetricKind,
        BookLevel,
        ChangeKind,
        ChangeListEntry,
        ChangeListProps,
        ChangeListSnapshot,
        ChipDistributionSnapshot,
        ChipLevel,
        Company,
        ContractKind,
        CryptoQuoteSnapshot,
        EventLink,
        EventTimelineProps,
        EventTimelineSnapshot,
        EventType,
        FinanceComponent,
        FinanceEvent,
        FinanceProps,
        FinancialPeriod,
        FinancialTrendProps,
        FinancialTrendSnapshot,
        FundingMatrixRow,
        FundingMatrixSnapshot,
        FundingPoint,
        FundingSnapshot,
        Kpi,
        KpiChange,
        KpiSnapshot,
        KpiStripProps,
        KLineMarker,
        LiquidationLevel,
        LiquidationLevels,
        Locale,
        MarginSummarySnapshot,
        Metric,
        MetricCompareProps,
        MetricCompareSnapshot,
        MetricCompareValues,
        MetricKind,
        MetricTableCell,
        MetricTableProps,
        MetricTableSnapshot,
        MissingReason,
        MissingReasons,
        OpenPosition,
        OrderBookSnapshot,
        Pair,
        PeerComparisonProps,
        PeerComparisonSnapshot,
        PerformanceMetric,
        PerformancePeriod,
        PerformancePoint,
        PerformanceSnapshot,
        Period,
        PeriodType,
        PositionSide,
        PositionSnapshot,
        PriceBar,
        PriceChartProps,
        PriceChartSnapshot,
        PriceIndicator,
        PriceOverlay,
        PricePoint,
        PriceTrendProps,
        PriceTrendSnapshot,
        RegimeAsset,
        RegimeSnapshot,
        RelativeSeries,
        RelativeSeriesRole,
        RelativeTrendProps,
        RelativeTrendSnapshot,
        ReportKind,
        SensitivityAxis,
        SensitivityAxisKind,
        SensitivityBase,
        SensitivityMetric,
        SensitivityReference,
        Shareholder,
        ShareholdingProps,
        ShareholdingSnapshot,
        SignalCategory,
        SignalEntry,
        SignalSide,
        SignalSnapshot,
        StatementChartProps,
        StatementChartSnapshot,
        StatementPeriod,
        StatementReportKind,
        TokenSupplySnapshot,
        TokenUnlockEntry,
        Unit,
        ValuationSensitivityProps,
        ValuationSensitivitySnapshot,
        VenueRate,
        WidgetLayout,
        WidgetSize,
    ]
}

/// A value of `schema`: with every optional member and one item per array and record when `full`, else the least.
fn sample(schema: &Value, defs: &Map<String, Value>, full: bool) -> Value {
    if let Some(name) = schema["$ref"].as_str() {
        return sample(&defs[name.trim_start_matches("#/$defs/")], defs, full);
    }
    if let Some(branches) = schema["anyOf"].as_array() {
        return if full {
            sample(&branches[0], defs, full)
        } else {
            Value::Null
        };
    }
    if let Some(values) = schema["enum"].as_array() {
        return values[0].clone();
    }
    match schema["type"].as_str().expect("a typed schema") {
        "string" => json!("2026-01-02"),
        "number" | "integer" => json!(1),
        "boolean" => json!(true),
        "array" => match schema["prefixItems"].as_array() {
            Some(items) => items.iter().map(|item| sample(item, defs, full)).collect(),
            None if full => json!([sample(&schema["items"], defs, full)]),
            None => json!([]),
        },
        "object" => match schema["properties"].as_object() {
            Some(properties) => {
                let required: Vec<&str> = schema["required"]
                    .as_array()
                    .expect("required")
                    .iter()
                    .filter_map(Value::as_str)
                    .collect();
                properties
                    .iter()
                    .filter(|(name, _)| full || required.contains(&name.as_str()))
                    .map(|(name, property)| (name.clone(), sample(property, defs, full)))
                    .collect::<Map<_, _>>()
                    .into()
            }
            None if full => json!({ "key": sample(&schema["additionalProperties"], defs, full) }),
            None => json!({}),
        },
        other => panic!("unexpected schema type {other}"),
    }
}

/// Wire names, required members, closed objects and enum spellings in the schema are what NSH decodes.
#[test]
fn schema_says_what_nsh_decodes() {
    let files = Spec::read(root()).files();
    let schema: Value = serde_json::from_str(&files[0].1).expect("schema.json parses");
    let defs = schema["$defs"].as_object().expect("$defs");
    let decoders = decoders();
    assert_eq!(
        defs.keys().map(String::as_str).collect::<Vec<_>>(),
        decoders.keys().copied().collect::<Vec<_>>(),
        "every contract type has a decoder above"
    );
    for (name, def) in defs {
        let decode = decoders[name.as_str()];
        if let Some(values) = def["enum"].as_array() {
            for value in values {
                decode(value).unwrap_or_else(|e| panic!("{name} {value}: {e}"));
            }
            assert!(
                decode(&json!("not a variant")).is_err(),
                "{name} takes only its variants"
            );
            continue;
        }
        let least = sample(def, defs, false);
        decode(&least).unwrap_or_else(|e| panic!("{name} {least}: {e}"));
        let full = sample(def, defs, true);
        decode(&full).unwrap_or_else(|e| panic!("{name} {full}: {e}"));
        let Some(object) = least.as_object() else {
            continue;
        };
        if def["additionalProperties"] == json!(false) {
            let mut extra = object.clone();
            extra.insert("notAMember".into(), json!(1));
            assert!(decode(&Value::Object(extra)).is_err(), "{name} is closed");
        }
        for (member, property) in object {
            if property.is_null() {
                continue;
            }
            let mut without = object.clone();
            without.remove(member);
            assert!(
                decode(&Value::Object(without)).is_err(),
                "{name}.{member} is required"
            );
        }
    }
}

#[test]
fn limits_are_only_finance_bounds() {
    let names: Vec<&str> = LIMITS.iter().map(|(name, ..)| *name).collect();
    assert_eq!(
        names,
        [
            "SERIES_POINTS",
            "SERIES_PER_CHART",
            "RELATIVE_TREND_SERIES",
            "COMPARE_METRICS_MIN",
            "COMPARE_METRICS_MAX",
            "STATEMENT_METRICS",
            "STATEMENT_PERIODS",
            "PEER_METRICS",
            "TABLE_ROWS",
            "TABLE_COLUMNS",
            "SNAPSHOT_ROWS",
            "KPIS_MIN",
            "KPIS_MAX",
            "SENSITIVITY_AXIS_MIN",
            "SENSITIVITY_AXIS_MAX",
            "LABEL_CHARS",
            "FINANCE_DETAIL_CHARS",
            "IDENTIFIER_CHARS",
            "URL_CHARS",
            "PRICE_DIGITS_MIN",
            "PRICE_DIGITS_MAX",
            "DECIMALS_MAX",
            "FUNDING_INTERVAL_HOURS_MIN",
            "FUNDING_INTERVAL_HOURS_MAX",
            "SIGNAL_STRENGTH_MIN",
            "SIGNAL_STRENGTH_MAX",
        ]
    );
    assert_eq!(
        (
            SERIES_POINTS,
            LABEL_CHARS,
            PRICE_DIGITS_MAX,
            SIGNAL_STRENGTH_MAX
        ),
        (250, 120, 17, 5)
    );
}
