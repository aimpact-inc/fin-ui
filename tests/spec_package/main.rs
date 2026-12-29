//! `packages/fin-ui-spec` is a projection of the Rust snapshot contract: these tests regenerate it in memory and
//! check that it is committed as generated, that its schema says what NSH's decoder does, and that fin-ui's limits
//! are only finance bounds.

mod generate;

use std::collections::BTreeMap;
use std::path::Path;

use fin_ui::base::Locale;
use fin_ui::cards::spec::*;
use fin_ui::charts::sankey::FlowTone;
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
    files.push(("catalog.js", catalog_module("catalog", "FINANCE_CATALOG")));
    files.push((
        "web-catalog.js",
        catalog_module("web-catalog", "WEB_SOURCED_CATALOG"),
    ));
    files.push(("kline-command.schema.json", command_schema()));
    files.push((
        "kline-drawing-command.schema.json",
        fin_ui::core::kline::drawing::command_schema(),
    ));
    files.push((
        "kline-view-command.schema.json",
        fin_ui::core::kline::view::command_schema(),
    ));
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

#[test]
fn kline_command_schema_parses_and_names_every_indicator() {
    let schema: Value = serde_json::from_str(&command_schema()).expect("the schema is JSON");
    let names: Vec<&str> = schema["properties"]["name"]["enum"]
        .as_array()
        .expect("a name enum")
        .iter()
        .map(|v| v.as_str().expect("a string"))
        .collect();
    assert_eq!(
        names,
        [
            "ma", "ema", "sma", "boll", "bbi", "sar", "avp", "macd", "rsi", "kdj", "bias", "brar",
            "cci", "dmi", "cr", "psy", "dma", "trix", "obv", "vr", "wr", "mtm", "emv", "ao", "roc",
            "pvt", "vol"
        ]
    );
    // Every operation the schema lists, with every name it lists, decodes as `applyKLineCommand`'s command.
    for op in schema["properties"]["op"]["enum"]
        .as_array()
        .expect("an op enum")
    {
        for name in &names {
            let mut command = json!({ "op": op });
            if !matches!(op.as_str(), Some("list" | "clear")) {
                command["name"] = json!(name);
            }
            from_json::<fin_ui::exports::KLineCommand>(&command)
                .unwrap_or_else(|e| panic!("{command} does not decode: {}", e.0));
        }
    }
    assert!(
        from_json::<fin_ui::exports::KLineCommand>(&json!({ "op": "add", "name": "zigzag" }))
            .is_err()
    );
    assert_eq!(schema["required"], json!(["op"]));
    assert_eq!(
        schema["properties"]["op"]["enum"],
        json!(["list", "add", "update", "remove", "clear", "compute"])
    );
}

#[test]
fn kline_drawing_command_schema_parses_and_names_every_kind() {
    let schema: Value = serde_json::from_str(&fin_ui::core::kline::drawing::command_schema())
        .expect("the schema is JSON");
    let kinds: Vec<&str> = schema["properties"]["kind"]["enum"]
        .as_array()
        .expect("a kind enum")
        .iter()
        .map(|v| v.as_str().expect("a string"))
        .collect();
    assert_eq!(
        kinds,
        [
            "trendLine",
            "ray",
            "extendedLine",
            "horizontalLine",
            "horizontalRay",
            "verticalLine",
            "parallelChannel",
            "rectangle",
            "fibRetracement",
            "priceRange",
            "riskReward",
            "text"
        ]
    );
    assert_eq!(
        schema["properties"]["op"]["enum"],
        json!(["list", "add", "update", "remove", "clear"])
    );
    // Every kind the schema lists decodes as `applyKLineDrawingCommand`'s `add`, and the other operations decode too.
    for kind in &kinds {
        let command = json!({ "op": "add", "kind": kind, "points": [{ "date": "2026-12-01", "price": 1.0 }] });
        from_json::<fin_ui::exports::KLineDrawingCommand>(&command)
            .unwrap_or_else(|e| panic!("{command} does not decode: {}", e.0));
    }
    for command in [
        json!({ "op": "list" }),
        json!({ "op": "update", "id": "d1", "text": "", "color": 2, "locked": true }),
        json!({ "op": "remove", "id": "d1" }),
        json!({ "op": "clear", "source": "agent" }),
    ] {
        from_json::<fin_ui::exports::KLineDrawingCommand>(&command)
            .unwrap_or_else(|e| panic!("{command} does not decode: {}", e.0));
    }
    assert!(
        from_json::<fin_ui::exports::KLineDrawingCommand>(
            &json!({ "op": "add", "kind": "pitchfork", "points": [] })
        )
        .is_err()
    );
}

#[test]
fn kline_view_command_schema_parses_and_decodes_every_op() {
    let schema: Value = serde_json::from_str(&fin_ui::core::kline::view::command_schema())
        .expect("the schema is JSON");
    assert_eq!(
        schema["properties"]["op"]["enum"],
        json!([
            "get",
            "setChartType",
            "setPriceScale",
            "setPeriod",
            "setVolume",
            "setExtremes",
            "reset"
        ])
    );
    for t in schema["properties"]["chartType"]["enum"]
        .as_array()
        .expect("a chart type enum")
    {
        let command = json!({ "op": "setChartType", "chartType": t });
        from_json::<fin_ui::KLineViewCommand>(&command)
            .unwrap_or_else(|e| panic!("{command} does not decode: {}", e.0));
    }
    for s in schema["properties"]["priceScale"]["enum"]
        .as_array()
        .expect("a price scale enum")
    {
        let command = json!({ "op": "setPriceScale", "priceScale": s });
        from_json::<fin_ui::KLineViewCommand>(&command)
            .unwrap_or_else(|e| panic!("{command} does not decode: {}", e.0));
    }
    for command in [
        json!({ "op": "get" }),
        json!({ "op": "setPeriod", "period": "1D" }),
        json!({ "op": "setVolume", "volume": false }),
        json!({ "op": "setExtremes", "extremes": false }),
        json!({ "op": "reset" }),
    ] {
        from_json::<fin_ui::KLineViewCommand>(&command)
            .unwrap_or_else(|e| panic!("{command} does not decode: {}", e.0));
    }
    assert!(
        from_json::<fin_ui::KLineViewCommand>(
            &json!({ "op": "setChartType", "chartType": "renko" })
        )
        .is_err()
    );
}

fn command_schema() -> String {
    fin_ui::core::kline::command::command_schema()
}

/// `catalog/{name}.json` as the package's ES module, for Host code that cannot import JSON.
fn catalog_module(name: &str, export: &str) -> String {
    format!(
        "/* @ts-self-types=\"./{name}.d.ts\" */\n// Generated from catalog/{name}.json: run `{REGEN}`.\nexport const {export} = {};\n",
        catalog_text(name).trim_end()
    )
}

fn catalog_text(name: &str) -> String {
    let path = root().join(format!("catalog/{name}.json"));
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read catalog/{name}.json: {e}"))
}

fn catalog(name: &str) -> Value {
    serde_json::from_str(&catalog_text(name)).unwrap_or_else(|e| panic!("{name}.json: {e}"))
}

/// `metric_compare` is `MetricCompare`.
fn pascal(wire: &str) -> String {
    wire.split('_')
        .map(|word| word[..1].to_uppercase() + &word[1..])
        .collect()
}

/// A schema with its `$ref`s to `defs` inlined and its descriptions dropped.
fn plain(schema: &Value, defs: &Map<String, Value>) -> Value {
    match schema {
        Value::Object(object) => {
            if let Some(name) = object.get("$ref").and_then(Value::as_str) {
                return plain(&defs[name.trim_start_matches("#/$defs/")], defs);
            }
            object
                .iter()
                .filter(|(key, _)| key.as_str() != "description")
                .map(|(key, value)| (key.clone(), plain(value, defs)))
                .collect::<Map<_, _>>()
                .into()
        }
        other => other.clone(),
    }
}

/// The catalog's components are the finance widget components, and each one's model-written props are its props type:
/// the same names, schemas and required members. `component`, `snapshot` and `visibleWhen` are the catalog's own.
/// A props type's rule that the item itself is unique is `uniqueItems` in the catalog, which the Host admits by.
#[test]
fn catalog_props_match_the_props_types() {
    let schema: Value =
        serde_json::from_str(&Spec::read(root()).files()[0].1).expect("schema.json parses");
    let defs = schema["$defs"].as_object().expect("$defs");
    let catalog = catalog("catalog");
    let components = catalog["components"].as_object().expect("components");
    let wires = schema["x-fin-ui-components"]
        .as_object()
        .expect("components map");
    let mut names: Vec<String> = wires.keys().map(|wire| pascal(wire)).collect();
    names.sort();
    let mut declared: Vec<String> = components.keys().cloned().collect();
    declared.sort();
    assert_eq!(
        declared, names,
        "one catalog component per finance widget component"
    );
    let own = ["component", "snapshot", "visibleWhen"];
    for (wire, types) in wires {
        let name = pascal(wire);
        let definition = &components[&name];
        let mut props = plain(&defs[types["props"].as_str().expect("props type")], defs);
        for rule in props["x-fin-ui-rules"]
            .as_array()
            .cloned()
            .unwrap_or_default()
        {
            let items = rule["items"].as_str().unwrap_or_default();
            assert!(
                rule["rule"] == "unique"
                    && rule["key"] == json!([])
                    && props["properties"].get(items).is_some(),
                "{name}: the catalog has no form of the props rule {rule}"
            );
            props["properties"][items]["uniqueItems"] = json!(true);
        }
        let catalog_props: Map<String, Value> = definition["properties"]
            .as_object()
            .expect("properties")
            .iter()
            .filter(|(prop, _)| !own.contains(&prop.as_str()))
            .map(|(prop, value)| (prop.clone(), plain(value, defs)))
            .collect();
        assert_eq!(
            Value::Object(catalog_props),
            props["properties"],
            "{name} props"
        );
        let mut required: Vec<&Value> = definition["required"]
            .as_array()
            .expect("required")
            .iter()
            .filter(|prop| !own.contains(&prop.as_str().unwrap_or_default()))
            .collect();
        required.sort_by_key(|prop| prop.as_str());
        let mut expected: Vec<&Value> = props["required"]
            .as_array()
            .expect("required")
            .iter()
            .collect();
        expected.sort_by_key(|prop| prop.as_str());
        assert_eq!(required, expected, "{name} required props");
        assert_eq!(
            definition["properties"]["component"],
            json!({ "const": name })
        );
    }
}

/// The web-sourced catalog takes the display props of the finance components it wraps, counts every figure the
/// contract asks page wording for as evidence, and declares no `asOf`: a report's "Data as of" is of verified data.
#[test]
fn web_catalog_matches_the_contract() {
    let web = catalog("web-catalog");
    let definition = &web["components"]["WebSourced"];
    let mut props = definition["properties"].clone();
    props["component"] = json!({ "const": "KpiStrip" });
    assert_eq!(
        props,
        catalog("catalog")["components"]["KpiStrip"]["properties"]
    );
    let host = &definition["metadata"]["extensions"]["com_aimpact_genui"];
    let figures: Vec<String> = contract::WEB_FIGURES
        .iter()
        .map(|path| format!("/{path}"))
        .collect();
    assert_eq!(host["evidence"], json!(figures));
    assert!(host.get("asOf").is_none());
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
        FigureChange,
        FigureChipProps,
        FigureChipSnapshot,
        FinanceComponent,
        FinanceEvent,
        FinanceProps,
        FinancialPeriod,
        FinancialTrendProps,
        FinancialTrendSnapshot,
        FlowTone,
        FramelessProps,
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
        Sector,
        SectorMapProps,
        SectorMapSnapshot,
        SecurityNames,
        SecuritySummaryProps,
        SecuritySummarySnapshot,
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
        StatementFlowLink,
        StatementFlowNode,
        StatementPeriod,
        StatementReportKind,
        StatementSankeyProps,
        StatementSankeySnapshot,
        StatementTemplate,
        Subject,
        TokenSupplySnapshot,
        TokenUnlockEntry,
        Unit,
        ValuationSensitivityProps,
        ValuationSensitivitySnapshot,
        VenueRate,
        WebFigure,
        WebFigureScale,
        WebQuote,
        WebScale,
        WebSign,
        WebSource,
        WebSourcedSnapshot,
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
            "WEB_SOURCES",
            "WEB_QUOTES",
            "WEB_QUOTE_CHARS",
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
