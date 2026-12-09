//! Golden outputs of the finance data helpers and label catalog (see `golden` for `FIN_UI_BLESS`).

mod golden;

use fin_ui::base::Locale;
use fin_ui::cards::{data::*, labels::labels, spec::*};
use fin_ui::core::format::{AmountUnit, Delta, Direction, Figure, Measure};
use nsh_core::element::{JsValue, from_json};
use serde_json::{Value, json};

fn decode<T: JsValue>(value: &Value) -> T {
    from_json(value).unwrap_or_else(|error| panic!("cannot decode {value}: {error}"))
}

fn optional<T: JsValue>(value: &Value) -> Option<T> {
    (!value.is_null()).then(|| decode(value))
}

fn locale(input: &Value) -> Locale {
    decode(&input["locale"])
}

fn figure_value(value: &Value) -> Option<f64> {
    match value.as_str() {
        Some("-0") => Some(-0.0),
        Some("NaN") => Some(f64::NAN),
        Some("Infinity") => Some(f64::INFINITY),
        Some("-Infinity") => Some(f64::NEG_INFINITY),
        _ => optional(value),
    }
}

fn number(value: f64) -> Value {
    if value == 0.0 && value.is_sign_negative() {
        json!("-0")
    } else if value.is_nan() {
        json!("NaN")
    } else if value == f64::INFINITY {
        json!("Infinity")
    } else if value == f64::NEG_INFINITY {
        json!("-Infinity")
    } else {
        json!(value)
    }
}

fn figure(figure: Figure, had_value: bool) -> Value {
    let mut output = match figure.measure {
        Measure::Amount(unit) => {
            let unit = match unit {
                AmountUnit::One => "one",
                AmountUnit::Thousand => "thousand",
                AmountUnit::TenThousand => "ten_thousand",
                AmountUnit::Million => "million",
                AmountUnit::HundredMillion => "hundred_million",
                AmountUnit::Trillion => "trillion",
            };
            json!({ "kind": "amount", "unit": unit })
        }
        Measure::PerShare => json!({ "kind": "per_share" }),
        Measure::Percent => json!({ "kind": "percent" }),
        Measure::Ratio => json!({ "kind": "ratio" }),
        Measure::Count => json!({ "kind": "count" }),
        Measure::Days => json!({ "kind": "days" }),
    };
    // JSON drops an undefined property. Rust intentionally uses None for both.
    if figure.value.is_some() || had_value {
        output["value"] = figure.value.map_or(Value::Null, number);
    }
    output
}

fn delta(output: Option<Delta>) -> Value {
    output.map_or(Value::Null, |delta| {
        let direction = delta.direction.map(|direction| match direction {
            Direction::Up => "up",
            Direction::Down => "down",
            Direction::Flat => "flat",
        });
        json!({ "direction": direction, "text": delta.text })
    })
}

fn table(model: DataTableModel) -> Value {
    let cell = |cell: DataCell| {
        let mut output = json!({ "text": cell.text });
        if cell.numeric {
            output["numeric"] = json!(true);
        }
        if cell.wide {
            output["wide"] = json!(true);
        }
        if let Some(value) = cell.value {
            output["value"] = number(value);
        }
        if let Some(note) = cell.note {
            output["note"] = json!(note);
        }
        output
    };
    json!({
        "title": model.title,
        "header": model.header.into_iter().map(cell).collect::<Vec<_>>(),
        "rows": model.rows.into_iter().map(|row| row.into_iter().map(cell).collect::<Vec<_>>()).collect::<Vec<_>>(),
    })
}

fn finance_item(input: &Value, run: impl FnOnce(FinanceItem<'_>) -> Value) -> Value {
    let props = &input["props"];
    let snapshot = &input["snapshot"];
    match input["component"].as_str().unwrap() {
        "metric_compare" => run(FinanceItem::MetricCompare(
            &decode(props),
            &decode(snapshot),
        )),
        "statement_chart" => run(FinanceItem::StatementChart(
            &decode(props),
            &decode(snapshot),
        )),
        "price_chart" => run(FinanceItem::PriceChart(&decode(props), &decode(snapshot))),
        "price_trend" => run(FinanceItem::PriceTrend(&decode(props), &decode(snapshot))),
        "relative_trend" => run(FinanceItem::RelativeTrend(
            &decode(props),
            &decode(snapshot),
        )),
        "financial_trend" => run(FinanceItem::FinancialTrend(
            &decode(props),
            &decode(snapshot),
        )),
        "shareholding" => run(FinanceItem::Shareholding(&decode(props), &decode(snapshot))),
        "peer_comparison" => run(FinanceItem::PeerComparison(
            &decode(props),
            &decode(snapshot),
        )),
        "metric_table" => run(FinanceItem::MetricTable(&decode(props), &decode(snapshot))),
        "event_timeline" => run(FinanceItem::EventTimeline(
            &decode(props),
            &decode(snapshot),
        )),
        "change_list" => run(FinanceItem::ChangeList(&decode(props), &decode(snapshot))),
        "kpi_strip" => run(FinanceItem::KpiStrip(&decode(props), &decode(snapshot))),
        "valuation_sensitivity" => run(FinanceItem::ValuationSensitivity(
            &decode(props),
            &decode(snapshot),
        )),
        component => panic!("unknown fixture component {component}"),
    }
}

macro_rules! golden {
    ($helper:ident, |$input:ident| $body:expr) => {
        #[test]
        fn $helper() {
            golden::check(
                stringify!($helper),
                concat!("data/", stringify!($helper), ".json"),
                |$input| $body,
            );
        }
    };
}

mod goldens {
    use super::*;

    golden!(metric_figure, |input| figure(
        super::metric_figure(
            decode(&input["metric"]["kind"]),
            optional(&input["unit"]),
            figure_value(&input["value"]),
        ),
        input.get("value").is_some()
    ));

    golden!(kpi_figure, |input| figure(
        super::kpi_figure(&decode(&input["kpi"]), optional(&input["unit"])),
        true
    ));

    golden!(price_text, |input| json!(super::price_text(
        figure_value(&input["value"]),
        locale(input)
    )));
    golden!(currency_text, |input| json!(super::currency_text(
        figure_value(&input["value"]),
        locale(input)
    )));
    golden!(count_text, |input| json!(super::count_text(
        figure_value(&input["value"]),
        locale(input)
    )));
    golden!(percent_text, |input| json!(super::percent_text(
        figure_value(&input["value"]),
        locale(input)
    )));

    golden!(period_text, |input| json!(super::period_text(
        &decode(&input["period"]),
        locale(input)
    )));

    golden!(rebased, |input| match super::rebased(
        &decode::<Vec<Option<f64>>>(&input["values"]),
        decode(&input["index"]),
    ) {
        RebasedChange::Value(value) => json!({ "value": value.map_or(Value::Null, number) }),
        RebasedChange::AboveRange => json!({ "value": null, "outOfRange": "up" }),
        RebasedChange::BelowRange => json!({ "value": null, "outOfRange": "down" }),
    });

    golden!(relative_change, |input| delta(Some(
        super::relative_change(
            &decode::<Vec<Option<f64>>>(&input["values"]),
            decode(&input["index"]),
            locale(input),
        )
    )));

    golden!(kpi_change, |input| delta(super::kpi_change(
        &decode(&input["kpi"]),
        optional(&input["unit"]),
        locale(input),
    )));

    golden!(axis_text, |input| json!(super::axis_text(
        &decode(&input["axis"]),
        decode(&input["value"]),
        locale(input),
    )));

    golden!(cell_text, |input| json!(super::cell_text(
        &decode(&input["snapshot"]),
        figure_value(&input["value"]),
        locale(input),
    )));

    golden!(reference_change, |input| delta(super::reference_change(
        figure_value(&input["value"]),
        optional(&input["reference"]).as_ref(),
    )));

    golden!(is_base_cell, |input| json!(super::is_base_cell(
        &decode(&input["snapshot"]),
        decode(&input["row"]),
        decode(&input["column"]),
    )));

    golden!(finance_tables, |input| finance_item(
        &input["item"],
        |item| {
            json!(
                super::finance_tables(item, locale(input))
                    .into_iter()
                    .map(table)
                    .collect::<Vec<_>>()
            )
        }
    ));

    golden!(finance_missing_values, |input| finance_item(
        input,
        |item| json!(super::finance_missing_values(item))
    ));

    golden!(metric_table_model, |input| finance_item(
        &input["item"],
        |item| {
            let FinanceItem::MetricTable(props, snapshot) = item else {
                panic!("expected a metric table");
            };
            table(super::metric_table_model(props, snapshot, locale(input)))
        }
    ));

    golden!(labels, |input| {
        let labels = super::labels(locale(input));
        let c = &labels.components;
        let r = &labels.reports;
        let p = &labels.periods;
        let e = &labels.events;
        let col = &labels.columns;
        let i = &labels.indicators;
        let labelled =
            ["", "42 ", "42\u{FEFF}", "42\u{0085}"].map(|value| (labels.labelled)("Value", value));
        json!({
            "scales": labels.format.scales, "days": labels.format.days, "points": labels.format.points,
            "components": {
                "metric_compare": c.metric_compare, "statement_chart": c.statement_chart, "price_chart": c.price_chart,
                "price_trend": c.price_trend, "relative_trend": c.relative_trend, "financial_trend": c.financial_trend,
                "shareholding": c.shareholding, "peer_comparison": c.peer_comparison, "metric_table": c.metric_table,
                "event_timeline": c.event_timeline, "change_list": c.change_list, "kpi_strip": c.kpi_strip,
                "valuation_sensitivity": c.valuation_sensitivity,
            },
            "reports": {
                "income_statement": r.income_statement, "balance_sheet": r.balance_sheet, "cash_flow": r.cash_flow,
                "ratios": r.ratios,
            },
            "periods": { "FY": p.fy, "H1": p.h1 },
            "events": {
                "dividend": e.dividend, "buyback": e.buyback, "split": e.split, "consolidation": e.consolidation,
                "bonus": e.bonus, "rights": e.rights, "placing": e.placing, "announcement": e.announcement, "other": e.other,
            },
            "columns": {
                "date": col.date, "open": col.open, "high": col.high, "low": col.low, "close": col.close,
                "volume": col.volume, "metric": col.metric, "previous": col.previous, "change": col.change,
                "periodEnd": col.period_end, "revenue": col.revenue, "parentNetIncome": col.parent_net_income,
                "holder": col.holder, "heldPercent": col.held_percent, "heldShares": col.held_shares,
                "company": col.company, "type": col.r#type, "event": col.event, "terms": col.terms,
                "code": col.code, "name": col.name, "note": col.note, "item": col.item, "value": col.value, "versus": col.versus,
            },
            "benchmark": labels.benchmark, "subject": labels.subject, "totalHolders": labels.total_holders,
            "freeFloat": labels.free_float, "summary": labels.summary, "outOfRange": labels.out_of_range,
            "baseCase": labels.base_case,
            "indicators": {
                "menu": i.menu, "main": i.main, "pane": i.pane, "none": i.none, "ma": i.ma,
                "ema": i.ema, "boll": i.boll, "macd": i.macd, "rsi": i.rsi, "kdj": i.kdj,
            },
            "qualified": (labels.qualified)("Revenue", "HKD"),
            "labelled": labelled,
            "comparedWith": (labels.compared_with)("FY2025"),
            "cellAsOf": (labels.cell_as_of)("2025-12-31"),
            "changeSince": (labels.change_since)("2025-12-31"),
            "more": (labels.more)("3"),
            "at": (labels.at)("WACC 8%", "Growth 2%"),
            "against": (labels.against)("+12.3%", "Last close"),
        })
    });
}

#[test]
fn snapshot_records_keep_data_defined_keys_and_nulls() {
    let snapshot: MetricTableSnapshot = decode(&json!({
        "asOf": "2025-12-31",
        "metrics": [{ "id": "__proto__", "label": "Gross margin", "kind": "percent" }],
        "companies": [{ "code": "constructor", "name": "Issuer" }],
        "cells": { "__proto__": { "constructor": null } }
    }));
    assert_eq!(snapshot.cells.0["__proto__"].0["constructor"], None);
}

#[test]
fn quarterly_and_trailing_periods_decode_with_localized_labels() {
    for (wire, kind, en, zh_hans, zh_hant) in [
        ("Q1", PeriodType::Q1, "Q1", "第一季度", "第一季"),
        ("Q2", PeriodType::Q2, "Q2", "第二季度", "第二季"),
        ("Q3", PeriodType::Q3, "Q3", "第三季度", "第三季"),
        ("Q4", PeriodType::Q4, "Q4", "第四季度", "第四季"),
        ("9M", PeriodType::NineMonths, "9M", "前三季度", "首九個月"),
        ("TTM", PeriodType::Ttm, "TTM", "近十二个月", "過去十二個月"),
    ] {
        assert_eq!(decode::<PeriodType>(&json!(wire)), kind);
        assert_eq!(labels(Locale::En).periods.get(kind), en);
        assert_eq!(labels(Locale::ZhHans).periods.get(kind), zh_hans);
        assert_eq!(labels(Locale::ZhHant).periods.get(kind), zh_hant);
    }
    assert_eq!(decode::<Unit>(&json!("trillion")), Unit::Trillion);
}

#[test]
fn zh_hk_uses_hong_kong_terms_over_zh_hant() {
    let locale: Locale = decode(&json!("zh-HK"));
    assert_eq!(locale, Locale::ZhHk);
    assert_eq!(locale.format(), fin_ui::core::format::Locale::ZhHant);
    assert_eq!(locale.no_value(), "無數據");
    assert_eq!(locale.as_of("2025-12-31"), "數據截至 2025-12-31");
    assert_eq!(
        fin_ui::base::PriceConvention::resolve(None, locale),
        fin_ui::base::PriceConvention::GreenUp
    );

    let (hk, hant) = (labels(Locale::ZhHk), labels(Locale::ZhHant));
    let col = &hk.columns;
    assert_eq!(
        [
            col.open,
            col.close,
            col.revenue,
            col.parent_net_income,
            col.code
        ],
        ["開市", "收市", "收益", "股東應佔溢利", "代號"]
    );
    assert_eq!(hk.indicators.boll, "BOLL 保力加通道");
    assert_eq!(hk.base_case, "基準情形");
    // Everything else is zh-Hant.
    assert_eq!(hk.format, hant.format);
    assert_eq!(hk.columns.volume, hant.columns.volume);
    assert_eq!(
        hk.periods.get(PeriodType::Ttm),
        hant.periods.get(PeriodType::Ttm)
    );
}
