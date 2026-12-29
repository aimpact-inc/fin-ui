//! Golden outputs of the finance data helpers and label catalog (see `golden` for `FIN_UI_BLESS`).

mod golden;

use fin_ui::base::Locale;
use fin_ui::cards::{
    backtest::{model::*, spec::BacktestSnapshot},
    data::*,
    labels::{disclosures, labels, quote_labels},
    spec::*,
};
use fin_ui::core::format::{AmountUnit, Delta, Direction, Figure, Measure, NO_VALUE};
use fin_ui::core::layout::{MarginLevel, MarginThresholds};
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
        Measure::Price { sig_digits } => json!({ "kind": "price", "sigDigits": sig_digits }),
        Measure::Quantity { decimals } => json!({ "kind": "quantity", "decimals": decimals }),
        Measure::Rate { places } => json!({ "kind": "rate", "places": places }),
        Measure::Points => json!({ "kind": "points" }),
        Measure::Bps => json!({ "kind": "bps" }),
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
    let mut output = json!({
        "title": model.title,
        "header": model.header.into_iter().map(cell).collect::<Vec<_>>(),
        "rows": model.rows.into_iter().map(|row| row.into_iter().map(cell).collect::<Vec<_>>()).collect::<Vec<_>>(),
    });
    if let Some(source) = model.source {
        output["source"] = json!(source);
    }
    output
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
        "figure_chip" => run(FinanceItem::FigureChip(&decode(props), &decode(snapshot))),
        "security_summary" => run(FinanceItem::SecuritySummary(
            &decode(props),
            &decode(snapshot),
        )),
        "statement_sankey" => run(FinanceItem::StatementSankey(
            &decode(props),
            &decode(snapshot),
        )),
        "sector_map" => run(FinanceItem::SectorMap(&decode(props), &decode(snapshot))),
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
        locale.as_of("2026-12-04T08:00:00Z"),
        "數據截至 2026-12-04 08:00 UTC"
    );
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
    let events = &hk.events;
    assert_eq!(
        [events.insider, events.ipo, events.lockup, hk.issued_shares],
        ["權益披露", "首次公開招股", "禁售期屆滿", "已發行股份"]
    );
    assert_eq!(locale.staleness(true, None).as_deref(), Some("數據已過時"));
    // Everything else is zh-Hant.
    assert_eq!(hk.format, hant.format);
    assert_eq!(hk.columns.volume, hant.columns.volume);
    assert_eq!(hk.events.earnings, hant.events.earnings);
    assert_eq!(hk.other_holders, hant.other_holders);
    assert!(std::ptr::eq(
        disclosures(locale),
        disclosures(Locale::ZhHant)
    ));
    assert_eq!(
        hk.periods.get(PeriodType::Ttm),
        hant.periods.get(PeriodType::Ttm)
    );
}

#[test]
fn as_of_discloses_only_stale_data() {
    assert_eq!(Locale::En.staleness(false, Some(12)), None);
    assert_eq!(
        Locale::En.staleness(true, None).as_deref(),
        Some("Out of date")
    );
    assert_eq!(
        Locale::En.staleness(true, Some(1)).as_deref(),
        Some("1 day old")
    );
    assert_eq!(
        Locale::ZhHans.staleness(true, Some(12)).as_deref(),
        Some("已 12 天未更新")
    );
}

#[test]
fn price_caption_names_the_adjustment_basis_when_given() {
    use fin_ui::charts::finance::price_caption;
    assert_eq!(price_caption("HKD", None, Locale::ZhHant), "HKD");
    assert_eq!(
        price_caption("HKD", Some(AdjustmentBasis::Unadjusted), Locale::En),
        "HKD · Unadjusted"
    );
}

#[test]
fn snapshots_decode_adjustment_basis_and_missing_reasons() {
    let chart: PriceChartSnapshot = decode(&json!({
        "asOf": "2025-12-31", "subject": { "code": "HBLH", "name": "Harbour Lighthouse Holdings" }, "currency": "HKD", "adjustmentBasis": "forward",
        "points": [["2025-12-30", 1.0], ["2025-12-31", 2.0]]
    }));
    assert_eq!(chart.adjustment_basis, Some(AdjustmentBasis::Forward));
    let trend: PriceTrendSnapshot = decode(&json!({
        "asOf": "2025-12-31", "subject": { "code": "HBLH", "name": "Harbour Lighthouse Holdings" }, "currency": "HKD", "adjustmentBasis": "backward",
        "bars": [{ "date": "2025-12-31", "open": null, "high": null, "low": null, "close": 1.0, "volume": null }]
    }));
    assert_eq!(trend.adjustment_basis, Some(AdjustmentBasis::Backward));
    let table: MetricTableSnapshot = decode(&json!({
        "asOf": "2025-12-31",
        "metrics": [{ "id": "revenue", "label": "Revenue", "kind": "percent" }],
        "companies": [{ "code": "BRK/A", "name": "Issuer" }, { "code": "0700.HK", "name": "Peer" }],
        "cells": { "revenue": { "BRK/A": null, "0700.HK": null } },
        "missingReasons": { "/cells/revenue/BRK~1A": "not_disclosed", "/cells/revenue/0700.HK": "under_review" }
    }));
    let reasons = table.missing_reasons.as_ref();
    assert_eq!(
        missing_reason(reasons, &["cells", "revenue", "BRK/A"]),
        Some(MissingReason::NotDisclosed)
    );
    assert_eq!(
        missing_reason(reasons, &["cells", "revenue", "0700.HK"]),
        Some(MissingReason::UnderReview)
    );
    let kpis: KpiSnapshot = decode(&json!({
        "asOf": "2025-12-31", "subject": { "code": "HBLH", "name": "Harbour Lighthouse Holdings" },
        "items": [{ "id": "eps", "label": "EPS", "kind": "ratio", "value": null }],
        "missingReasons": { "/items/0/value": "pending" }
    }));
    assert_eq!(
        missing_reason(kpis.missing_reasons.as_ref(), &["items", "0", "value"]),
        Some(MissingReason::Pending)
    );
}

#[test]
fn shareholding_reads_issued_shares_filing_dates_and_the_remainder() {
    let snapshot: ShareholdingSnapshot = decode(&json!({
        "asOf": "2026-09-30", "subject": { "code": "HBLH", "name": "Harbour Lighthouse Holdings" },
        "holders": [{ "name": "Harbour Family Trust", "heldPercent": 32.15, "heldShares": 1286000000u64, "asOf": "2026-07-02" }],
        "totalHolders": 18642,
        "issuedShares": 4000000000u64,
        "otherPercent": 67.85
    }));
    assert_eq!(snapshot.issued_shares, Some(4_000_000_000));
    assert_eq!(snapshot.holders[0].as_of.as_deref(), Some("2026-07-02"));
    assert_eq!(snapshot.other_percent, Some(67.85));
}

#[test]
fn disclosure_events_read_and_label_in_every_locale() {
    let types: Vec<EventType> = ["earnings", "insider", "ipo", "lockup"]
        .iter()
        .map(|t| decode(&json!(t)))
        .collect();
    assert_eq!(
        types,
        [
            EventType::Earnings,
            EventType::Insider,
            EventType::Ipo,
            EventType::Lockup
        ]
    );
    let words = |locale| {
        let labels = labels(locale);
        let mut words: Vec<_> = types.iter().map(|&t| labels.events.get(t)).collect();
        words.extend([labels.issued_shares, labels.other_holders]);
        words
    };
    assert_eq!(
        words(Locale::En),
        [
            "Earnings",
            "Disclosure of interests",
            "IPO",
            "Lock-up expiry",
            "Issued shares",
            "Other / Public"
        ]
    );
    assert_eq!(
        words(Locale::ZhHans),
        [
            "业绩",
            "权益披露",
            "首发上市",
            "限售解禁",
            "已发行股份",
            "其他股东 / 公众"
        ]
    );
    assert_eq!(
        words(Locale::ZhHant),
        [
            "業績",
            "持股申報",
            "首次公開發行",
            "閉鎖期屆滿",
            "已發行股數",
            "其他股東 / 公眾"
        ]
    );
}

fn perpetual_quote() -> Value {
    json!({
        "asOf": "2026-12-04T00:00:48Z",
        "pair": { "base": "BTC", "quote": "USDT", "venue": "Binance", "contract": "perpetual" },
        "priceDigits": 6, "baseDecimals": 2,
        "last": 97_412.3, "open24h": 96_180.1, "high24h": 98_020.0, "low24h": 95_744.5,
        "baseVolume24h": 182_345.678, "quoteVolume24h": 17_612_000_000.0,
        "mark": 97_410.87, "index": 97_405.12, "fundingRatePercent": 0.01,
        "nextFundingTime": "2026-12-04T08:00:00Z", "openInterest": 8_420_000_000.0
    })
}

#[test]
fn pairs_decode_every_contract_kind_with_localized_labels() {
    let pair: Pair = decode(&json!({
        "base": "ETH", "quote": "BTC", "venue": "Deribit", "contract": "future", "expiry": "2026-12-25"
    }));
    assert_eq!(
        (pair.quote.as_str(), pair.contract, pair.expiry.as_deref()),
        ("BTC", ContractKind::Future, Some("2026-12-25"))
    );
    let kinds: Vec<ContractKind> = ["spot", "perpetual", "future"]
        .iter()
        .map(|kind| decode(&json!(kind)))
        .collect();
    assert_eq!(
        kinds,
        [
            ContractKind::Spot,
            ContractKind::Perpetual,
            ContractKind::Future
        ]
    );
    let words = |locale: Locale| {
        kinds
            .iter()
            .map(|&kind| quote_labels(locale).contract(kind))
            .collect::<Vec<_>>()
    };
    assert_eq!(words(Locale::En), ["Spot", "Perpetual", "Future"]);
    assert_eq!(words(Locale::ZhHans), ["现货", "永续", "交割"]);
    assert_eq!(words(Locale::ZhHant), ["現貨", "永續", "交割"]);
    assert_eq!(words(Locale::ZhHk), ["現貨", "永續", "期貨"]);
}

#[test]
fn pairs_reject_unknown_contracts_and_members() {
    let pair = |value: Value| from_json::<Pair>(&value).is_err();
    assert!(pair(
        json!({ "base": "BTC", "quote": "USDT", "venue": "OKX", "contract": "option" })
    ));
    assert!(pair(
        json!({ "base": "BTC", "quote": "USDT", "venue": "OKX", "contract": "spot", "currency": "USD" })
    ));
    assert!(pair(
        json!({ "base": "BTC", "quote": "USDT", "contract": "spot" })
    ));
}

#[test]
fn perpetual_quote_writes_every_field() {
    let model = quote_model(&decode(&perpetual_quote()), None, Locale::En);
    assert_eq!(
        model,
        QuoteModel {
            pair: "BTC/USDT".into(),
            venue: "Binance".into(),
            contract: "Perpetual".into(),
            last: "97,412.3".into(),
            change: Delta {
                direction: Some(Direction::Up),
                text: "▲ +1,232.2".into()
            },
            change_percent: Delta {
                direction: Some(Direction::Up),
                text: "▲ +1.281%".into()
            },
            high: "98,020".into(),
            low: "95,744.5".into(),
            base_volume: "182,345.67 BTC".into(),
            quote_volume: "17.61B USDT".into(),
            mark: Some("97,410.9".into()),
            index: Some("97,405.1".into()),
            funding: Some("+0.0100%".into()),
            countdown: None,
            next_funding: Some("08:00 UTC".into()),
            open_interest: Some("8.42B USDT".into()),
        }
    );
}

#[test]
fn spot_quote_renders_no_perpetual_fields() {
    let mut snapshot = perpetual_quote();
    let object = snapshot.as_object_mut().unwrap();
    for field in [
        "mark",
        "index",
        "fundingRatePercent",
        "nextFundingTime",
        "openInterest",
    ] {
        object.remove(field);
    }
    object["pair"]["contract"] = json!("spot");
    let model = quote_model(
        &decode(&snapshot),
        Some("2026-12-04T00:00:48Z"),
        Locale::ZhHans,
    );
    assert_eq!(model.contract, "现货");
    assert_eq!(
        [
            model.mark,
            model.index,
            model.funding,
            model.countdown,
            model.next_funding,
            model.open_interest
        ],
        [None, None, None, None, None, None]
    );
}

#[test]
fn funding_countdown_counts_from_the_time_the_app_passes() {
    assert_eq!(
        countdown("2026-12-04T08:00:00Z", "2026-12-04T00:00:48Z").as_deref(),
        Some("07:59:12")
    );
    // Across midnight, and past a day.
    assert_eq!(
        countdown("2026-12-05T00:00:00Z", "2026-12-04T23:59:59Z").as_deref(),
        Some("00:00:01")
    );
    assert_eq!(
        countdown("2026-12-05T02:00:00Z", "2026-12-04T00:00:00Z").as_deref(),
        Some("26:00:00")
    );
    // A funding already passed does not count up.
    assert_eq!(
        countdown("2026-12-04T08:00:00Z", "2026-12-04T08:00:05Z").as_deref(),
        Some("00:00:00")
    );
    assert_eq!(
        countdown("2026-12-04T08:00:00+08:00", "2026-12-04T00:00:00Z"),
        None
    );
    let model = quote_model(
        &decode(&perpetual_quote()),
        Some("2026-12-04T00:00:48Z"),
        Locale::En,
    );
    assert_eq!(
        (model.countdown.as_deref(), model.next_funding),
        (Some("07:59:12"), None)
    );
    let labels = quote_labels(Locale::ZhHans);
    assert_eq!(
        (labels.countdown, labels.next_funding),
        ("倒计时", "下次结算")
    );
}

#[test]
fn tiny_prices_speak_their_zeros() {
    let mut snapshot = perpetual_quote();
    snapshot["last"] = json!(0.00000183);
    snapshot["open24h"] = json!(0.00000171);
    let model = quote_model(&decode(&snapshot), None, Locale::En);
    assert_eq!(model.last, "0.0₅183");
    assert_eq!(
        Locale::En.spoken(&model.last).as_deref(),
        Some("0.00000183")
    );
    assert_eq!(
        Locale::En.spoken(&model.change.text).as_deref(),
        Some("▲ +0.00000012")
    );
    assert_eq!(Locale::En.spoken("97,412.3"), None);
    assert_eq!(Locale::ZhHk.spoken("").as_deref(), Some("無數據"));
}

#[test]
fn signal_snapshots_decode_and_show_their_readings_ages_and_bias() {
    let snapshot: SignalSnapshot = decode(&json!({
        "asOf": "2026-12-09T12:00:00Z",
        "signals": [
            { "direction": "long", "category": "open_interest", "name": "OI surge", "timeframe": "4h",
              "value": 12.5, "kind": "percent", "unit": "one", "strength": 4, "weight": 2.0,
              "firedAt": "2026-12-09T09:15:00Z" },
            { "direction": "short", "category": "liquidation", "name": "Long liquidations", "timeframe": "1h",
              "value": 2.4, "kind": "amount", "unit": "million", "strength": 2, "weight": 1.0,
              "firedAt": "2026-12-09T13:00:00Z" }
        ]
    }));
    let [oi, liq] = [&snapshot.signals[0], &snapshot.signals[1]];
    assert_eq!(
        (oi.direction, oi.category, liq.direction, liq.category),
        (
            SignalSide::Long,
            SignalCategory::OpenInterest,
            SignalSide::Short,
            SignalCategory::Liquidation
        )
    );
    assert_eq!(
        decode::<SignalCategory>(&json!("funding")),
        SignalCategory::Funding
    );
    assert_eq!(
        decode::<SignalCategory>(&json!("technical")),
        SignalCategory::Technical
    );
    assert_eq!(signal_value_text(oi, Locale::En), "12.5%");
    assert_eq!(signal_value_text(liq, Locale::ZhHans), "240万");
    assert_eq!(signal_age_text(oi, &snapshot.as_of, Locale::En), "2h ago");
    assert_eq!(
        signal_age_text(oi, &snapshot.as_of, Locale::ZhHk),
        "2 小時前"
    );
    // Dated after the snapshot: blank.
    assert_eq!(signal_age_text(liq, &snapshot.as_of, Locale::En), "");
    // 100 × (2 × 4/5 − 1 × 2/5) / 3 = 40.
    let score = snapshot_bias(&snapshot);
    assert_eq!(bias_text(score, Locale::En), "+40");
    assert_eq!(bias_text(Some(-12.6), Locale::En), "−13");
    assert_eq!(bias_text(Some(-0.4), Locale::En), "0");
    assert_eq!(bias_text(None, Locale::En), "");
    // One signal out of range: no score rather than a partial one.
    let mut invalid = snapshot.clone();
    invalid.signals[1].strength = 6;
    assert_eq!(snapshot_bias(&invalid), None);
}

#[test]
fn regime_snapshots_decode_into_quadrant_inputs() {
    let snapshot: RegimeSnapshot = decode(&json!({
        "asOf": "2026-12-09",
        "assets": [{ "code": "BTC", "priceChangePercent": 2.1, "openInterestChangePercent": -3.5, "openInterest": 5.2e9 }]
    }));
    let inputs = regime_inputs(&snapshot);
    assert_eq!(
        (
            inputs[0].price_change,
            inputs[0].open_interest_change,
            inputs[0].open_interest
        ),
        (2.1, -3.5, 5.2e9)
    );
}

#[test]
fn signal_labels_use_position_terms_in_every_locale() {
    use fin_ui::cards::labels::signals;
    use fin_ui::core::signals::Regime;
    let words = |locale| {
        let s = signals(locale);
        [
            s.side(SignalSide::Long),
            s.side(SignalSide::Short),
            s.category(SignalCategory::Funding),
            s.category(SignalCategory::OpenInterest),
            s.category(SignalCategory::Liquidation),
            s.category(SignalCategory::Technical),
            s.regime(Regime::LongBuildUp),
            s.regime(Regime::ShortCovering),
            s.regime(Regime::ShortBuildUp),
            s.regime(Regime::LongLiquidation),
        ]
    };
    assert_eq!(
        words(Locale::En),
        [
            "Long",
            "Short",
            "Funding",
            "Open interest",
            "Liquidation",
            "Technical",
            "Long build-up",
            "Short covering",
            "Short build-up",
            "Long liquidation"
        ]
    );
    assert_eq!(
        words(Locale::ZhHans),
        [
            "多头",
            "空头",
            "资金费率",
            "持仓量",
            "强平",
            "技术指标",
            "多头增仓",
            "空头回补",
            "空头增仓",
            "多头平仓"
        ]
    );
    assert_eq!(
        words(Locale::ZhHant),
        [
            "多頭",
            "空頭",
            "資金費率",
            "持倉量",
            "強平",
            "技術指標",
            "多頭增倉",
            "空頭回補",
            "空頭增倉",
            "多頭平倉"
        ]
    );
    assert_eq!(
        words(Locale::ZhHk),
        [
            "好倉",
            "淡倉",
            "資金費率",
            "未平倉合約",
            "強制平倉",
            "技術指標",
            "好倉增加",
            "淡倉回補",
            "淡倉增加",
            "好倉平倉"
        ]
    );
}

#[test]
fn positions_decode_with_side_colors_signed_amounts_and_blank_optional_fields() {
    let snapshot: PositionSnapshot = decode(&json!({
        "asOf": "2026-12-08", "settleAsset": "USDC", "settleDecimals": 2,
        "positions": [
            {
                "market": "BTC-PERP", "side": "long", "baseAsset": "BTC", "size": 0.5,
                "sizeDecimals": 4, "priceSigDigits": 5, "positionValue": 48250.5,
                "entryPrice": 95000.0, "markPrice": 96501.0, "unrealizedPnl": 750.5,
                "roePercent": 15.55, "liquidationPrice": 61234.5, "margin": 4825.05, "funding": -12.34
            },
            {
                "market": "PEPE-PERP", "side": "short", "baseAsset": "PEPE", "size": 12000000.0,
                "sizeDecimals": 0, "priceSigDigits": 3, "positionValue": 21.96,
                "entryPrice": 0.00000175, "markPrice": 0.00000183, "unrealizedPnl": -0.96
            }
        ]
    }));
    let long = position_row(&snapshot.positions[0], snapshot.settle_decimals, Locale::En);
    assert_eq!((long.side, long.side_direction), ("Long", Direction::Up));
    assert_eq!(
        [
            long.size.as_str(),
            &long.position_value,
            &long.entry_price,
            &long.mark_price,
            &long.liquidation_price,
            &long.margin
        ],
        [
            "0.5 BTC", "48,250.5", "95,000", "96,501", "61,235", "4,825.05"
        ]
    );
    assert_eq!(
        [
            long.pnl.direction,
            long.roe.direction,
            long.funding.direction
        ],
        [
            Some(Direction::Up),
            Some(Direction::Up),
            Some(Direction::Down)
        ]
    );
    assert_eq!(
        [long.pnl.text, long.roe.text, long.funding.text],
        ["▲ +750.5", "▲ +15.55%", "▼ −12.34"]
    );

    let short = position_row(
        &snapshot.positions[1],
        snapshot.settle_decimals,
        Locale::ZhHk,
    );
    assert_eq!(
        (short.side, short.side_direction),
        ("淡倉", Direction::Down)
    );
    assert_eq!(short.mark_price, "0.0₅183");
    assert_eq!(short.pnl.direction, Some(Direction::Down));
    // What the venue did not report reads as nothing, not as zero.
    assert_eq!(
        [
            &short.liquidation_price,
            &short.margin,
            &short.roe.text,
            &short.funding.text
        ],
        [NO_VALUE; 4]
    );
    assert_eq!([short.roe.direction, short.funding.direction], [None, None]);
}

#[test]
fn margin_summary_levels_usage_against_the_caller_thresholds() {
    let snapshot: MarginSummarySnapshot = decode(&json!({
        "asOf": "2026-12-08", "settleAsset": "USDC", "settleDecimals": 2,
        "equity": 12500.25, "unrealizedPnl": -320.5, "maintenanceMargin": 6800.0,
        "availableBalance": 2100.0, "marginUsagePercent": 54.4
    }));
    let model = margin_summary_model(&snapshot, MarginThresholds::default(), Locale::En);
    assert_eq!(
        [
            model.equity.as_str(),
            &model.maintenance_margin,
            &model.available_balance,
            &model.margin_usage
        ],
        ["12,500.25", "6,800", "2,100", "54.4%"]
    );
    assert_eq!(model.unrealized_pnl.text, "▼ −320.5");
    assert_eq!(model.level, MarginLevel::Warning);
    let lenient = MarginThresholds {
        warning: 60.0,
        danger: 90.0,
    };
    assert_eq!(
        margin_summary_model(&snapshot, lenient, Locale::En).level,
        MarginLevel::Normal
    );
}

#[test]
fn data_and_label_module_exports_match_core_helpers() {
    use fin_ui::exports::{
        FigureValue, FinanceExports, MetricKindInput, OwnedFinanceItem, PeriodInput,
    };

    assert_eq!(
        FinanceExports::metric_figure(
            MetricKindInput {
                kind: MetricKind::Amount
            },
            Some(Unit::Trillion),
            Some(1.5),
        )
        .unwrap(),
        metric_figure(MetricKind::Amount, Some(Unit::Trillion), Some(1.5))
    );
    assert!(
        FinanceExports::metric_figure(
            MetricKindInput {
                kind: MetricKind::Amount
            },
            None,
            Some(1.0),
        )
        .is_err()
    );

    for locale in [Locale::En, Locale::ZhHans, Locale::ZhHant, Locale::ZhHk] {
        assert_eq!(
            FinanceExports::price_text(FigureValue(Some(12.345)), locale),
            price_text(Some(12.345), locale)
        );
        assert_eq!(
            FinanceExports::currency_text(FigureValue(Some(1.5e12)), locale),
            currency_text(Some(1.5e12), locale)
        );
        assert_eq!(
            FinanceExports::count_text(FigureValue(Some(999_999.0)), locale),
            count_text(Some(999_999.0), locale)
        );
        assert_eq!(
            FinanceExports::percent_text(FigureValue(Some(0.004)), locale),
            percent_text(Some(0.004), locale)
        );
        // PeriodInput accepts StatementPeriod (with extra `metrics` field).
        let period: PeriodInput = decode(&json!({
            "periodEnd": "2026-09-30",
            "periodType": "TTM",
            "metrics": { "revenue": 100.0 }
        }));
        assert_eq!(
            FinanceExports::period_text(period.clone(), locale),
            period_text(&period.0, locale)
        );
        let values = vec![Some(100.0), Some(112.5)];
        assert_eq!(
            FinanceExports::rebased(values.clone(), 1),
            rebased(&values, 1)
        );
        assert_eq!(
            FinanceExports::relative_change(values.clone(), 1, locale),
            relative_change(&values, 1, locale)
        );
        assert!(std::ptr::eq(
            FinanceExports::finance_labels(locale),
            labels(locale)
        ));
        assert_eq!(
            FinanceExports::qualified_label("Revenue".into(), "HKD".into(), locale),
            (labels(locale).qualified)("Revenue", "HKD")
        );
    }

    // OwnedFinanceItem ignores Host envelope fields while validating props/snapshot.
    let item: OwnedFinanceItem = decode(&json!({
        "kind": "widget",
        "specVersion": 1,
        "id": "w_trend",
        "rev": 1,
        "state": "degraded",
        "source": { "label": "Tool", "asOf": "2026-03-27" },
        "component": "financial_trend",
        "props": { "title": "Trend" },
        "snapshot": {
            "asOf": "2026-03-27", "subject": { "code": "HBLH", "name": "Harbour Lighthouse Holdings" },
            "currency": "HKD",
            "periods": [{ "periodEnd": "2025-12-31", "revenue": 1.5e12, "parentNetIncome": null }]
        }
    }));
    assert_eq!(
        FinanceExports::finance_tables(item.clone(), Locale::ZhHk),
        finance_tables(item.as_item(), Locale::ZhHk)
    );
    assert_eq!(
        FinanceExports::finance_missing_values(item.clone()),
        finance_missing_values(item.as_item())
    );
}

#[test]
fn performance_shades_the_account_value_drawdown_inside_the_period() {
    let point = |date: &str, value: f64| json!({ "date": date, "accountValue": value, "pnl": value - 1000.0 });
    let snapshot: PerformanceSnapshot = decode(&json!({
        "asOf": "2026-12-08", "settleAsset": "USDC", "settleDecimals": 2,
        "points": [
            point("2026-11-01", 1000.0),
            point("2026-11-02", 600.0),
            point("2026-11-03", 900.0),
            point("2026-12-01", 1200.0),
            point("2026-12-03", 900.0),
            point("2026-12-05", 1000.0),
            point("2026-12-08", 1100.0)
        ]
    }));
    // The whole series' worst fall is November's -40%.
    let all = performance_model(
        &snapshot,
        PerformanceMetric::AccountValue,
        PerformancePeriod::All,
    );
    let worst = all.drawdown.unwrap();
    assert_eq!((worst.peak, worst.trough), (0, 1));
    assert!((worst.value + 0.4).abs() < 1e-12);
    assert_eq!(drawdown_text(-0.164_216_9, Locale::En), "\u{2212}16.42%");
    assert_eq!(drawdown_text(-0.000_01, Locale::En), "\u{2212}<0.01%");

    // The last 7 days start on 2026-12-03; the PNL curve shades the account value's fall from 12-03 on.
    let week = performance_model(&snapshot, PerformanceMetric::Pnl, PerformancePeriod::Week);
    assert_eq!(week.dates, ["2026-12-03", "2026-12-05", "2026-12-08"]);
    assert_eq!(week.values, [-100.0, 0.0, 100.0]);
    assert_eq!(week.drawdown, None);
    let month = performance_model(&snapshot, PerformanceMetric::Pnl, PerformancePeriod::Month);
    assert_eq!(month.dates.len(), 4);
    let fall = month.drawdown.unwrap();
    assert_eq!((fall.peak, fall.trough), (0, 1));
    assert_eq!(month.values[fall.peak], 200.0);
    assert_eq!(
        decode::<PerformancePeriod>(&json!("90d")),
        PerformancePeriod::Quarter
    );

    // A date that cannot be placed leaves no curve rather than a window other than the one selected.
    let mut broken = snapshot.clone();
    broken.points[2].date = "2026-11-31".into();
    let none = performance_model(
        &broken,
        PerformanceMetric::AccountValue,
        PerformancePeriod::Week,
    );
    assert!(none.dates.is_empty() && none.values.is_empty() && none.drawdown.is_none());
}

#[test]
fn a_backtest_counts_from_its_starting_capital_and_pages_its_trades_newest_first() {
    let snapshot = |equity: &[f64], trades: usize| -> BacktestSnapshot {
        decode(&json!({
            "asOf": "2026-12-08", "currency": "USD", "decimals": 0,
            "initialCapital": 1000.0, "periodsPerYear": 2.0,
            "points": equity.iter().enumerate()
                .map(|(i, v)| json!({ "date": format!("2026-12-{:02}", i + 1), "equity": v }))
                .collect::<Vec<_>>(),
            "trades": (0..trades).map(|i| json!({
                "id": format!("t{i}"), "side": "long",
                "entryDate": "2026-12-02T09:30:00Z", "exitDate": "2026-12-03",
                "entryPrice": 10.0, "exitPrice": 11.0, "returnPercent": 10.0, "pnl": 5.0
            })).collect::<Vec<_>>(),
        }))
    };
    // 1000 → 800 → 1000 → 1100 → 990: a first-day loss is a fall from the starting capital.
    let curve = backtest_curve(&snapshot(&[800.0, 1000.0, 1100.0, 990.0], 0)).unwrap();
    assert!((curve.net_profit + 10.0).abs() < 1e-9 && (curve.return_percent + 1.0).abs() < 1e-9);
    for (got, want) in curve.underwater.iter().zip([-20.0, 0.0, 0.0, -10.0]) {
        assert!((got - want).abs() < 1e-9, "{:?}", curve.underwater);
    }
    assert!((curve.max_drawdown.value + 0.2).abs() < 1e-12);
    // Returns of 10% and 0% have a mean of 5% and a deviation of 5%·√2, so two periods a year make a ratio of 1.
    let short = backtest_curve(&snapshot(&[1100.0, 1100.0], 0)).unwrap();
    assert!((short.sharpe.unwrap() - 1.0).abs() < 1e-9);
    assert_eq!(
        backtest_curve(&snapshot(&[1100.0], 0)).unwrap().sharpe,
        None
    );
    // An account that lost everything has no curve to measure.
    assert!(backtest_curve(&snapshot(&[500.0, 0.0], 0)).is_err());

    let s = snapshot(&[1000.0, 1000.0, 1000.0], 11);
    let ids = |page| {
        page_trades(&s.trades, page)
            .map(|t| t.id.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(page_count(s.trades.len()), 2);
    assert_eq!((ids(0).len(), ids(0)[0].as_str()), (10, "t10"));
    assert_eq!(ids(1), ["t0"]);
    assert_eq!(
        (page_of(&s.trades, "t0"), page_of(&s.trades, "t10")),
        (Some(1), Some(0))
    );
    assert_eq!(page_of(&s.trades, "gone"), None);
    let dates = backtest_curve(&s).unwrap().dates;
    assert_eq!(trade_span(&dates, &s.trades[0]), Some((1, 2)));
}

#[test]
fn registry_exports_all_helper_functions_and_declarations() {
    let registry = fin_ui::registry();
    let specs = registry.module_specs();
    let names: Vec<_> = specs
        .iter()
        .flat_map(|spec| spec.functions.iter().map(|f| f.name))
        .collect();
    assert_eq!(
        names,
        [
            "formatFigure",
            "formatDifference",
            "formatPercentChange",
            "formatChange",
            "figureValue",
            "metricFigure",
            "priceText",
            "currencyText",
            "countText",
            "percentText",
            "periodText",
            "rebased",
            "relativeChange",
            "financeTables",
            "financeMissingValues",
            "securityName",
            "financeLabels",
            "qualifiedLabel",
            "chartPalette",
            "renderChartSvg",
            "renderWebSourcedSvg",
            "webSourcedTables",
            "renderKLineSvg",
            "applyKLineCommand",
            "kLineCommandSchema",
            "applyKLineDrawingCommand",
            "kLineDrawingCommandSchema",
            "applyKLineViewCommand",
            "kLineViewCommandSchema",
            "restoreKLineSettings",
        ]
    );
    let declarations = nsh_core::element::declarations(&registry, &[]);
    for name in names {
        assert!(
            declarations.contains(&format!("export declare function {name}(")),
            "missing declaration for {name}"
        );
    }
}

#[test]
fn order_books_decode_and_write_the_hovered_level_and_liquidation_sizes() {
    use fin_ui::cards::labels::depth;
    use fin_ui::core::book::Side;

    let snapshot: OrderBookSnapshot = decode(&json!({
        "asOf": "2026-12-04T08:00:00Z",
        "pair": { "base": "ETH", "quote": "USDT", "venue": "Binance", "contract": "perpetual" },
        "priceDigits": 6, "baseDecimals": 3, "quoteDecimals": 2,
        "bids": [{ "price": 100.5, "quantity": 2.0 }, { "price": 99.0, "quantity": 4.0 }],
        "asks": [{ "price": 101.5, "quantity": 1.25 }]
    }));
    let book = book_depth(&snapshot).unwrap();
    assert_eq!((book.mid(), book.spread()), (Some(101.0), Some(1.0)));
    let row = book_row_text(&snapshot, &book.summary(Side::Bid, 1).unwrap(), Locale::En);
    assert_eq!(
        row,
        BookRowText {
            side: "Bid",
            price: "99".into(),
            distance: "−1.98%".into(),
            average_price: "99.5".into(),
            base: "6 ETH".into(),
            quote: "597 USDT".into(),
        }
    );
    let ask = book_row_text(
        &snapshot,
        &book.summary(Side::Ask, 0).unwrap(),
        Locale::ZhHk,
    );
    assert_eq!((ask.side, ask.distance.as_str()), ("賣盤", "+0.50%"));
    assert_eq!(distance_text(None, Locale::En), NO_VALUE);

    let levels: LiquidationLevels = decode(&json!({
        "asOf": "2026-12-04T08:00:00Z", "sizeAsset": "USDT",
        "levels": [{ "low": 95.0, "high": 97.0, "size": 12500000.4 }]
    }));
    assert_eq!(liquidation_bands(&levels)[0].size, 12500000.4);
    assert_eq!(
        liquidation_size_text(&levels, 12500000.4, Locale::En),
        "12.5M USDT"
    );
    assert_eq!(
        liquidation_size_text(&levels, 12500000.4, Locale::ZhHans),
        "1,250万 USDT"
    );
    assert_eq!(
        [Locale::En, Locale::ZhHans, Locale::ZhHant, Locale::ZhHk].map(|l| depth(l).liquidation),
        ["Est. liquidations", "预估强平", "預估強平", "預估強制平倉"]
    );
}

#[test]
fn token_supply_decodes_optional_tiers_and_writes_its_figures() {
    let snapshot: TokenSupplySnapshot = decode(&json!({
        "asOf": "2026-12-08", "symbol": "ARB", "quote": "USD", "decimals": 0,
        "price": 0.2934, "circulating": 4_350_000_000.0, "total": 10_000_000_000.0, "max": 10_000_000_000.0,
        "unlocks": [
            { "date": "2026-12-16", "recipient": "Team", "amount": 56_130_000.0 },
            { "date": "2026-12-16", "recipient": "Investors", "amount": 36_520_000.0 },
            { "date": "2027-01-16", "recipient": "Team", "amount": 56_130_000.0 }
        ]
    }));
    // Only the two December unlocks fall in the 30 days after 2026-12-08.
    let model = supply_model(&snapshot, 30, Locale::En).unwrap();
    let tiers: Vec<_> = model
        .tiers
        .iter()
        .map(|t| {
            (
                t.kind,
                t.label.as_str(),
                t.amount.as_str(),
                t.percent.as_str(),
            )
        })
        .collect();
    assert_eq!(
        tiers,
        [
            (
                SupplyTierKind::Circulating,
                "Circulating",
                "4,350,000,000",
                "43.5%"
            ),
            (
                SupplyTierKind::Unlocking,
                "Unlocks in 30d",
                "92,650,000",
                "0.93%"
            ),
            (SupplyTierKind::Locked, "Locked", "5,557,350,000", "55.57%"),
        ]
    );
    assert_eq!(model.market_cap.as_deref(), Some("1.28B"));
    assert_eq!(model.fully_diluted_value.as_deref(), Some("2.93B"));
    assert_eq!(model.max.as_deref(), Some("10,000,000,000"));
    let rows = unlock_rows(&snapshot, Locale::En).unwrap();
    assert_eq!(
        (
            rows[0].recipient.as_str(),
            rows[0].amount.as_str(),
            rows[0].share.as_str()
        ),
        ("Team", "56,130,000", "1.29%")
    );

    // Every figure is optional: an empty snapshot draws no tier, no figure and no row.
    let bare: TokenSupplySnapshot = decode(&json!({
        "asOf": "2026-12-08", "symbol": "ARB", "quote": "USD", "decimals": 0
    }));
    let empty = supply_model(&bare, 30, Locale::En).unwrap();
    assert!(empty.tiers.is_empty() && empty.market_cap.is_none() && empty.max.is_none());
    assert!(unlock_rows(&bare, Locale::En).unwrap().is_empty());

    // Without circulating supply an unlock has no share to show.
    let mut uncirculated = snapshot.clone();
    uncirculated.circulating = None;
    assert_eq!(
        unlock_rows(&uncirculated, Locale::En).unwrap()[0].share,
        NO_VALUE
    );

    // A date that does not parse cannot be placed in the window: rejected, not skipped.
    let mut undated = snapshot.clone();
    undated.unlocks.as_mut().unwrap()[0].date = "2026-12-32".into();
    assert!(supply_model(&undated, 30, Locale::En).is_err());
}

fn btc_funding() -> Value {
    let point = |time: &str, rate: f64| json!({ "time": time, "ratePercent": rate });
    json!({
        "asOf": "2026-12-04T00:00:48Z", "intervalHours": 8,
        "currentRatePercent": 0.01, "predictedRatePercent": -0.0052,
        "nextFundingTime": "2026-12-04T08:00:00Z",
        "history": [
            point("2026-12-02T08:00:00Z", -0.01),
            point("2026-12-02T16:00:00Z", 0.0),
            point("2026-12-03T00:00:00Z", 0.005),
            point("2026-12-03T08:00:00Z", 0.01),
            point("2026-12-03T16:00:00Z", 0.03),
            point("2026-12-04T00:00:00Z", 0.015)
        ]
    })
}

#[test]
fn funding_snapshots_decode_and_write_the_rate_per_interval_or_annualized() {
    let snapshot: FundingSnapshot = decode(&btc_funding());
    assert_eq!((snapshot.interval_hours, snapshot.history.len()), (8, 6));
    let mut stray = btc_funding();
    stray["fundingRate"] = json!(0.01);
    assert!(from_json::<FundingSnapshot>(&stray).is_err());

    let interval = funding_rate_model(&snapshot, FundingBasis::Interval, Locale::En);
    assert_eq!(
        (interval.current.direction, interval.current.text.as_str()),
        (Some(Direction::Up), "+0.0100%")
    );
    let predicted = interval.predicted.unwrap();
    assert_eq!(
        (predicted.direction, predicted.text.as_str()),
        (Some(Direction::Down), "−0.0052%")
    );
    let clock = funding_clock_model(&snapshot, Some("2026-12-04T00:00:48Z"));
    assert_eq!(
        (clock.countdown.as_deref(), clock.next_funding),
        (Some("07:59:12"), None)
    );
    // 48 seconds of an 8-hour interval have passed.
    assert!((clock.elapsed.unwrap() - 48.0 / 28_800.0).abs() < 1e-6);
    // With no time now the settlement time shows, and no ring.
    assert_eq!(
        funding_clock_model(&snapshot, None),
        FundingClock {
            countdown: None,
            elapsed: None,
            next_funding: Some("08:00 UTC".into())
        }
    );
    assert_eq!(interval.values, [-0.01, 0.0, 0.005, 0.01, 0.03, 0.015]);
    assert_eq!(interval.span, ["2026-12-02", "2026-12-04"]);
    assert_eq!(interval.bases, ["8h", "Annualized"]);

    // Annualized: 1,095 settlements a year.
    let annual = funding_rate_model(&snapshot, FundingBasis::Annualized, Locale::ZhHans);
    assert_eq!(annual.current.text, "+10.95%");
    assert_eq!(annual.predicted.unwrap().text, "−5.69%");
    assert!((annual.values[4] - 32.85).abs() < 1e-9);
    assert_eq!(annual.bases, ["8小时", "年化"]);
    assert_eq!(
        basis_text(-43.8, FundingBasis::Annualized, Locale::En),
        "−43.80%"
    );
}

#[test]
fn funding_matrix_snapshots_decode_into_a_grid_on_one_basis() {
    use fin_ui::core::funding::RateBasis;

    let cell = |rate: f64, hours: u16| json!({ "ratePercent": rate, "intervalHours": hours });
    let input = json!({
        "asOf": "2026-12-04T00:00:48Z",
        "venues": ["Binance", "Hyperliquid"],
        "rows": [
            { "asset": "BTC", "rates": [cell(0.01, 8), cell(0.00125, 1)] },
            { "asset": "DOGE", "rates": [cell(-0.004, 8), null] }
        ]
    });
    let snapshot: FundingMatrixSnapshot = decode(&input);
    assert_eq!(snapshot.rows[1].rates[1], None);
    let mut stray = input.clone();
    stray["rows"][0]["rates"][0]["fundingRate"] = json!(0.01);
    assert!(from_json::<FundingMatrixSnapshot>(&stray).is_err());

    let grid = funding_matrix_grid(&snapshot, RateBasis::Per8h).unwrap();
    assert_eq!(grid.rows(), ["BTC", "DOGE"]);
    assert_eq!(grid.columns(), ["Binance", "Hyperliquid"]);
    assert_eq!(
        grid.values(),
        [vec![Some(0.01), Some(0.01)], vec![Some(-0.004), None]]
    );
}

#[test]
fn funding_distribution_places_the_current_rate_in_its_history() {
    let snapshot: FundingSnapshot = decode(&btc_funding());
    let model = funding_distribution_model(&snapshot, 4, Locale::En);
    // Four bins of 0.01 from −0.01 to 0.03: the current 0.01 opens the third.
    let counts: Vec<_> = model.bins.iter().map(|b| b.count).collect();
    assert_eq!(counts, [1, 2, 2, 1]);
    assert_eq!(model.current_bin, Some(2));
    assert_eq!(model.current.text, "+0.0100%");
    // Three below and one equal of six: 58.3, the 58th percentile.
    assert_eq!(model.percentile.as_deref(), Some("58th percentile"));
    // Mean 0.00833, sample standard deviation 0.01366: (0.01 − 0.00833) / 0.01366 = 0.12.
    assert_eq!(model.z_score.as_deref(), Some("+0.1σ"));
    assert_eq!(
        model.range,
        Some(["−0.0100%".to_owned(), "+0.0300%".to_owned()])
    );

    // A rate past the history's highest marks the last bin.
    let mut high = snapshot.clone();
    high.current_rate_percent = 0.08;
    assert_eq!(
        funding_distribution_model(&high, 4, Locale::En).current_bin,
        Some(3)
    );

    // A window of one rate has a rank but no bins and no z-score: nothing is drawn rather than an invented spread.
    let mut flat = snapshot.clone();
    for point in &mut flat.history {
        point.rate_percent = 0.01;
    }
    let flat = funding_distribution_model(&flat, 4, Locale::ZhHk);
    assert!(flat.bins.is_empty() && flat.range.is_none() && flat.current_bin.is_none());
    assert_eq!(
        (flat.percentile.as_deref(), flat.z_score),
        (Some("第 50 百分位"), None)
    );
}

#[test]
fn funding_labels_read_in_every_locale() {
    use fin_ui::cards::labels::funding;

    let en = funding(Locale::En);
    let ranks: Vec<_> = [1, 2, 3, 11, 12, 13, 21, 92, 100]
        .into_iter()
        .map(en.percentile)
        .collect();
    assert_eq!(
        ranks,
        [
            "1st percentile",
            "2nd percentile",
            "3rd percentile",
            "11th percentile",
            "12th percentile",
            "13th percentile",
            "21st percentile",
            "92nd percentile",
            "100th percentile"
        ]
    );
    let words = |locale: Locale| {
        let l = funding(locale);
        [
            l.current.to_owned(),
            l.predicted.to_owned(),
            l.annualized.to_owned(),
            (l.interval)(4),
            l.spread.to_owned(),
        ]
    };
    assert_eq!(
        words(Locale::En),
        ["Current", "Predicted", "Annualized", "4h", "Spread"]
    );
    assert_eq!(
        words(Locale::ZhHans),
        ["当期", "预测", "年化", "4小时", "费率差"]
    );
    assert_eq!(
        words(Locale::ZhHant),
        ["當期", "預測", "年化", "4小時", "費率差"]
    );
    assert_eq!(words(Locale::ZhHk), words(Locale::ZhHant));
}

/// Asserts `svg` is one well-formed `<svg>` element: every tag closed in order, no stray `<` or `&` in text.
fn assert_well_formed(svg: &str) {
    assert!(
        svg.starts_with(r#"<svg xmlns="http://www.w3.org/2000/svg""#),
        "{svg}"
    );
    let mut open: Vec<&str> = Vec::new();
    let mut rest = svg;
    while let Some(start) = rest.find('<') {
        let text = &rest[..start];
        for (i, _) in text.match_indices('&') {
            let entity = &text[i..text[i..].find(';').map_or(text.len(), |e| i + e + 1)];
            assert!(
                ["&amp;", "&lt;", "&gt;", "&quot;", "&#39;"].contains(&entity),
                "bare & in {text:?}"
            );
        }
        let end = rest[start..].find('>').expect("unclosed tag") + start;
        let tag = &rest[start + 1..end];
        assert!(!tag.contains('<'), "stray < in {tag:?}");
        if let Some(name) = tag.strip_prefix('/') {
            assert_eq!(open.pop(), Some(name), "mismatched </{name}>");
        } else if !tag.ends_with('/') {
            open.push(tag.split_whitespace().next().unwrap());
        }
        rest = &rest[end + 1..];
        if open.is_empty() {
            assert!(rest.is_empty(), "content after the root: {rest:?}");
        }
    }
    assert!(open.is_empty(), "unclosed {open:?}");
}

fn chart_svg(item: Value, locale: &str) -> Result<String, String> {
    chart_svg_at(item, json!({ "locale": locale }))
}

fn chart_svg_at(item: Value, options: Value) -> Result<String, String> {
    use fin_ui::exports::{ChartSvgOptionsInput, FinanceExports};
    let options: ChartSvgOptionsInput = decode(&options);
    FinanceExports::render_chart_svg(decode(&item), options).map_err(|e| format!("{e:?}"))
}

/// The width of the clip box a print text is cut at, or `None` when the text is not drawn.
fn clip_width(svg: &str, text: &str) -> Option<f64> {
    let at = svg.find(&format!(">{text}</text>"))?;
    let open = svg[..at].rfind("<svg x=")?;
    let width = svg[open..].split("width=\"").nth(1)?.split('"').next()?;
    Some(width.parse().unwrap())
}

/// Where the clip box a print text is cut at ends, or `None` when the text is not drawn.
fn clip_end(svg: &str, text: &str) -> Option<f64> {
    let at = svg.find(&format!(">{text}</text>"))?;
    let open = svg[..at].rfind("<svg x=")?;
    let attr = |name: &str| -> Option<f64> {
        svg[open..]
            .split(&format!("{name}=\""))
            .nth(1)?
            .split('"')
            .next()?
            .parse()
            .ok()
    };
    Some(attr("x")? + attr("width")?)
}

/// The labels of fin-ui's core nice ticks over `[lo, hi]`, as the print value axis writes them.
fn tick_labels(lo: f64, hi: f64, text: impl Fn(f64) -> String) -> Vec<String> {
    let ticks = fin_ui::core::layout::nice_linear_ticks(lo, hi, 4)
        .unwrap()
        .ticks;
    assert!(ticks.len() >= 3, "{ticks:?}");
    ticks
        .into_iter()
        .map(|t| format!(">{}</text>", text(t)))
        .collect()
}

#[test]
fn print_price_chart_writes_its_axis_with_the_price_formatter() {
    let svg = chart_svg(
        json!({ "component": "price_chart", "props": {}, "snapshot": {
            "asOf": "2026-01-06", "subject": { "code": "HBLH", "name": "Harbour Lighthouse Holdings" }, "currency": "HKD", "adjustmentBasis": "forward",
            "points": [["2026-01-02", 1234.5], ["2026-01-05", 1250.25], ["2026-01-06", 1241.0]]
        }}),
        "en",
    )
    .unwrap();
    assert_well_formed(&svg);
    for label in tick_labels(1234.5, 1250.25, |v| price_text(Some(v), Locale::En)) {
        assert!(svg.contains(&label), "{label} missing in {svg}");
    }
    let caption =
        fin_ui::charts::finance::price_caption("HKD", Some(AdjustmentBasis::Forward), Locale::En);
    assert!(svg.contains(&format!(">{caption}</text>")), "{svg}");
    assert!(svg.contains(">2026-01-02</text>") && svg.contains(">2026-01-06</text>"));
}

#[test]
fn print_price_chart_draws_closes_whose_span_overflows_f64() {
    use fin_ui::cards::print::{ChartSvgOptions, render_chart_svg};
    // The contract admits any finite close; these two are more than f64::MAX apart.
    let props: PriceChartProps = decode(&json!({}));
    let snapshot: PriceChartSnapshot = decode(&json!({
        "asOf": "2026-11-22", "subject": { "code": "HBLH", "name": "Harbour Lighthouse Holdings" }, "currency": "USD",
        "points": [["2026-11-21", -1.7e308], ["2026-11-22", 1.7e308]]
    }));
    let svg = render_chart_svg(
        FinanceItem::PriceChart(&props, &snapshot),
        &ChartSvgOptions::new(Locale::En),
    )
    .unwrap();
    assert_well_formed(&svg);
    assert!(!svg.contains("NaN") && !svg.contains("inf"), "{svg}");
    let line = svg
        .split(r#"<path d=""#)
        .nth(1)
        .and_then(|d| d.split('"').next());
    let points: Vec<f64> = line
        .unwrap_or_default()
        .split(['M', 'L', ' '])
        .filter_map(|t| t.parse().ok())
        .collect();
    assert_eq!(points.len(), 4, "{svg}");
    assert!(points.iter().all(|v| v.is_finite()), "{points:?}");
}

#[test]
fn print_price_trend_lays_out_candles_volume_and_the_props_overlay() {
    let bars: Vec<Value> = (0..30)
        .map(|i| {
            let c = 40.0 + f64::from(i) * 0.1;
            json!({ "date": format!("2026-{:02}-{:02}", 1 + i / 20, 1 + i % 20),
                    "open": c - 0.2, "high": c + 0.3, "low": c - 0.4, "close": c, "volume": 1_000_000 + i * 1000 })
        })
        .collect();
    let item = json!({ "component": "price_trend", "props": { "overlay": "ema", "indicator": "macd" },
        "snapshot": { "asOf": "2026-02-10", "subject": { "code": "HBLH", "name": "Harbour Lighthouse Holdings" }, "currency": "HKD", "bars": bars } });
    let svg = chart_svg(item, "zh-HK").unwrap();
    assert_well_formed(&svg);
    assert!(svg.contains(&format!(">{}</text>", labels(Locale::ZhHk).columns.volume)));
    assert!(
        svg.contains(">EMA6</text>") && svg.contains(">DIF DEA</text>"),
        "{svg}"
    );
    // A body and a volume bar per session.
    assert!(svg.matches("<rect").count() >= 60, "{svg}");
}

#[test]
fn print_relative_trend_escapes_series_names_and_writes_percent_ticks() {
    let item = json!({ "component": "relative_trend", "props": {}, "snapshot": {
        "asOf": "2026-01-06", "dates": ["2026-01-02", "2026-01-05", "2026-01-06"],
        "series": [
            { "name": "<b>&\"Co'", "role": "subject", "values": [100.0, null, 120.0] },
            { "name": "Index", "role": "benchmark", "values": [50.0, 45.0, 47.5] }
        ]
    }});
    let svg = chart_svg(item, "en").unwrap();
    assert_well_formed(&svg);
    assert!(
        svg.contains("&lt;b&gt;&amp;&quot;Co&#39;") && !svg.contains("<b>"),
        "{svg}"
    );
    for label in tick_labels(-10.0, 20.0, |v| percent_text(Some(v), Locale::En)) {
        assert!(svg.contains(&label), "{label} missing in {svg}");
    }
    let delta = relative_change(&[Some(100.0), None, Some(120.0)], 2, Locale::En);
    assert!(svg.contains(&format!(">{}</tspan>", delta.text)), "{svg}");
    assert!(svg.contains(r#"stroke-dasharray="4 3""#));
}

#[test]
fn print_financial_trend_writes_amounts_with_the_currency_formatter() {
    let item = json!({ "component": "financial_trend", "props": {}, "snapshot": {
        "asOf": "2026-03-27", "subject": { "code": "HBLH", "name": "Harbour Lighthouse Holdings" }, "currency": "HKD", "periods": [
            { "periodEnd": "2024-12-31", "revenue": 3.2e10, "parentNetIncome": -1.0e9 },
            { "periodEnd": "2025-12-31", "revenue": 4.8e10, "parentNetIncome": null }
        ]
    }});
    let svg = chart_svg(item, "zh-Hans").unwrap();
    assert_well_formed(&svg);
    for label in tick_labels(-1.0e9, 4.8e10, |v| currency_text(Some(v), Locale::ZhHans)) {
        assert!(svg.contains(&label), "{label} missing in {svg}");
    }
    assert!(svg.contains(&format!(
        ">{}</text>",
        labels(Locale::ZhHans).columns.revenue
    )));
    // Three present figures, three bars.
    assert_eq!(svg.matches("<rect").count(), 3);
}

#[test]
fn print_statement_chart_labels_each_bar_with_its_formatted_figure() {
    let item = json!({ "component": "statement_chart", "props": {}, "snapshot": {
        "asOf": "2026-03-27", "subject": { "code": "HBLH", "name": "Harbour Lighthouse Holdings" }, "currency": "HKD", "unit": "million", "reportKind": "income_statement",
        "metrics": [{ "id": "rev", "label": "Revenue & <other>", "kind": "amount" }],
        "periods": [
            { "periodEnd": "2025-12-31", "periodType": "FY", "metrics": { "rev": 48210.0 } },
            { "periodEnd": "2024-12-31", "periodType": "FY", "metrics": { "rev": null } }
        ]
    }});
    let svg = chart_svg(item, "en").unwrap();
    assert_well_formed(&svg);
    let shown = format_figure_text(metric_figure(
        MetricKind::Amount,
        Some(Unit::Million),
        Some(48210.0),
    ));
    assert!(
        svg.contains(&format!(">{shown}</text>")),
        "{shown} missing in {svg}"
    );
    assert!(svg.contains(">Revenue &amp; &lt;other&gt;</text>"));
    assert!(svg.contains(">Income statement · HKD</text>"));
}

fn format_figure_text(figure: Figure) -> String {
    fin_ui::core::format::format_figure(figure, Locale::En.format())
}

#[test]
fn print_peer_comparison_stars_the_subject_and_rejects_an_amount_without_unit() {
    let snapshot = |kind: &str| {
        json!({
            "asOf": "2026-03-27", "subject": "0700.HK",
            "metrics": [{ "id": "roe", "label": "ROE", "kind": kind }],
            "companies": [{ "code": "0700.HK", "name": "A" }, { "code": "9988.HK", "name": "B" }],
            "values": { "roe": { "0700.HK": 14.2, "9988.HK": -2.4 } }
        })
    };
    let svg = chart_svg(
        json!({ "component": "peer_comparison", "props": {}, "snapshot": snapshot("percent") }),
        "en",
    )
    .unwrap();
    assert_well_formed(&svg);
    assert!(svg.contains(">★ 0700.HK</text>") && svg.contains(">9988.HK</text>"));
    for v in [14.2, -2.4] {
        assert!(svg.contains(&format!(">{}</text>", percent_text(Some(v), Locale::En))));
    }

    // An amount metric needs a unit: an error, never a panic or a placeholder.
    let error = chart_svg(
        json!({ "component": "peer_comparison", "props": {}, "snapshot": snapshot("amount") }),
        "en",
    )
    .unwrap_err();
    assert!(error.contains("requires a unit"), "{error}");
    // An empty list, metric_table (its projection is its Data table) and a width out of range are errors too.
    let list = json!({ "component": "change_list", "props": {}, "snapshot": { "asOf": "2026-03-27", "items": [] } });
    assert!(
        chart_svg(list, "en")
            .unwrap_err()
            .contains("items must not be empty")
    );
    let narrow: fin_ui::exports::ChartSvgOptionsInput =
        decode(&json!({ "locale": "en", "width": 100 }));
    let item = decode(
        &json!({ "component": "peer_comparison", "props": {}, "snapshot": snapshot("percent") }),
    );
    assert!(fin_ui::exports::FinanceExports::render_chart_svg(item, narrow).is_err());
}

/// The fixture item of `component` in the Data table goldens, and its locale.
fn fixture_item(component: &str) -> Value {
    let cases: Vec<Value> = serde_json::from_str(
        &std::fs::read_to_string("tests/fixtures/data/finance_tables.json").unwrap(),
    )
    .unwrap();
    cases
        .into_iter()
        .map(|c| c["input"]["item"].clone())
        .find(|item| item["component"] == component)
        .unwrap_or_else(|| panic!("no {component} fixture"))
}

/// `text` as print writes it in chrome style with fill `fill`: the end of its `<text>` element.
fn written(text: &str, fill: &str) -> String {
    format!(
        r#"fill="{fill}">{}</text>"#,
        fin_ui::cards::print::escape(text)
    )
}

#[test]
fn every_catalog_component_but_metric_table_has_a_static_projection() {
    let cases: Vec<Value> = serde_json::from_str(
        &std::fs::read_to_string("tests/fixtures/data/finance_tables.json").unwrap(),
    )
    .unwrap();
    let mut drawn = std::collections::BTreeSet::new();
    for case in cases {
        let item = case["input"]["item"].clone();
        let component = item["component"].as_str().unwrap().to_owned();
        for locale in ["en", "zh-Hans", "zh-Hant"] {
            let result = chart_svg(item.clone(), locale);
            if component == "metric_table" {
                assert!(result.unwrap_err().contains("finance_tables"));
                continue;
            }
            // An empty list has nothing to draw: an error, so the app prints the Data table's empty message alone.
            let snapshot = &item["snapshot"];
            if ["events", "items"].iter().any(|k| snapshot[k] == json!([])) {
                assert!(result.unwrap_err().contains("must not be empty"));
                continue;
            }
            let svg = result.unwrap_or_else(|e| panic!("{component} in {locale}: {e}"));
            assert_well_formed(&svg);
        }
        drawn.insert(component);
    }
    assert_eq!(drawn.len(), 17, "{drawn:?}");
}

#[test]
fn figure_chip_writes_its_move_with_a_mark_and_speaks_it_in_words() {
    let rise: FigureChipSnapshot = decode(&fixture_item("figure_chip")["snapshot"]);
    let text = figure_text(&rise, Locale::En);
    assert_eq!(text.value, "41.85 HKD");
    assert_eq!(
        text.change.as_ref().map(|c| c.text.as_str()),
        Some("▲ +1.23%")
    );
    assert_eq!(
        text.spoken,
        "Last close 41.85 HKD, up 1.23%, as of 2026-11-27"
    );
    assert_eq!(
        figure_text(&rise, Locale::ZhHant).spoken,
        "Last close 41.85 HKD，上升 1.23%，截至 2026-11-27"
    );

    // A fall is spoken by its size; an instant reads to the minute; a ratio takes no currency.
    let mut fall = rise.clone();
    fall.as_of = "2026-12-04T08:00:00Z".into();
    fall.change = Some(FigureChange {
        value: -0.42,
        kind: ChangeKind::Abs,
    });
    assert_eq!(
        figure_text(&fall, Locale::ZhHans).spoken,
        "Last close 41.85 HKD，下跌 0.42，截至 2026-12-04 08:00 UTC"
    );
    let mut flat = rise.clone();
    flat.kind = MetricKind::Ratio;
    flat.change = Some(FigureChange {
        value: 0.0,
        kind: ChangeKind::Percent,
    });
    let text = figure_text(&flat, Locale::En);
    assert_eq!(
        text.spoken,
        "Last close 41.85×, unchanged, as of 2026-11-27"
    );
    let mut quiet = rise;
    quiet.change = None;
    assert_eq!(
        figure_text(&quiet, Locale::En).spoken,
        "Last close 41.85 HKD, as of 2026-11-27"
    );
}

#[test]
fn print_sector_map_signs_each_inflow_and_shades_each_change_around_zero() {
    let mut item = fixture_item("sector_map");
    let colors = fin_ui::base::ChartPaletteName::default().colors().light;
    let svg = chart_svg(item.clone(), "en").unwrap();
    assert_well_formed(&svg);
    for part in [
        "Net inflow · HKD",
        "Technology · +3.06B",
        "Insurance · −450M",
        "Utilities · +110M",
        "2.85%",
        "−1.96%",
        "No value: Pending announcement",
    ] {
        assert!(svg.contains(&format!(">{part}</text>")), "{part}: {svg}");
    }
    // The farthest change from zero takes its side's full shade; a fall of two thirds as much, three of four steps.
    let swatch = |color: &str, opacity: &str| {
        format!(r#"width="56" height="18" fill="{color}" fill-opacity="{opacity}""#)
    };
    assert!(svg.contains(&swatch(colors[6], "0.8")), "{svg}");
    assert!(svg.contains(&swatch(colors[5], "0.6")), "{svg}");
    // With no change to scale, no swatch or legend is drawn.
    for sector in item["snapshot"]["sectors"].as_array_mut().unwrap() {
        sector["changePercent"] = Value::Null;
    }
    item["snapshot"]["missingReasons"] = json!({});
    let blank = chart_svg(item, "en").unwrap();
    assert!(!blank.contains("fill-opacity"), "{blank}");
}

#[test]
fn print_statement_sankey_labels_each_line_beside_its_node_or_above_it_when_narrow() {
    let item = fixture_item("statement_sankey");
    let chart1 = fin_ui::base::ChartPaletteName::default().colors().light[0];
    for width in [712.0, 320.0] {
        let svg = chart_svg_at(item.clone(), json!({ "locale": "en", "width": width })).unwrap();
        assert_well_formed(&svg);
        assert!(svg.contains(">FY 2025-12-31 · HKD</text>"), "{svg}");
        for part in ["Revenue", "48.21B", "Gross profit", "Net profit", "9.63B"] {
            assert!(
                svg.contains(&format!(">{part}</text>")),
                "{part} at {width}: {svg}"
            );
        }
        // Six ribbons, those into an accent line in the first chart color.
        assert_eq!(svg.matches("<path d=\"M").count(), 6, "{svg}");
        assert!(
            svg.contains(&format!(r#"fill="{chart1}" fill-opacity="0.3""#)),
            "{svg}"
        );
        // Beside: a line's name and value start right of its node; above: the first column's start at its node.
        let anchored = svg.contains(r#"text-anchor="end""#);
        assert_eq!(anchored, width < 400.0, "{width}: {svg}");
    }

    // A last-column name too long for the room beside its node takes the line above it, so its value stays on paper.
    let mut long = item.clone();
    for node in long["snapshot"]["nodes"].as_array_mut().unwrap() {
        if node["label"] == "Net profit" {
            node["label"] = json!("归属于母公司股东的净利润");
        }
    }
    let svg = chart_svg_at(long, json!({ "locale": "zh-Hans", "width": 712 })).unwrap();
    assert!(svg.contains(">96.3亿</text>"), "{svg}");
    for start in svg.split("<text x=\"").skip(1) {
        let x: f64 = start.split('"').next().unwrap().parse().unwrap();
        assert!(x <= 712.0, "a text starts off the paper at {x}: {svg}");
    }
}

#[test]
fn print_security_summary_names_the_security_in_the_reader_language() {
    let item = fixture_item("security_summary");
    let svg = chart_svg(item.clone(), "en").unwrap();
    assert_well_formed(&svg);
    for part in [
        "Harbour Lighthouse Holdings",
        "Symbol",
        "HBLH",
        "Exchange",
        "HKEX",
        "Market",
        "Main Board",
        "Currency",
        "HKD",
        "Source: HKEX filings",
    ] {
        assert!(svg.contains(&format!(">{part}</text>")), "{part} in {svg}");
    }
    let zh = chart_svg(item, "zh-Hans").unwrap();
    assert!(zh.contains(">港湾灯塔控股</text>"), "{zh}");
    assert!(!zh.contains(">Harbour Lighthouse Holdings</text>"), "{zh}");
}

#[test]
fn print_figure_chip_writes_one_line_in_the_convention_and_its_source() {
    let item = fixture_item("figure_chip");
    let svg = chart_svg(item.clone(), "en").unwrap();
    assert_well_formed(&svg);
    for part in ["Last close", "41.85 HKD", "2026-11-27"] {
        assert!(svg.contains(&format!(">{part}</text>")), "{part} in {svg}");
    }
    // English is green-up, Chinese red-up: the rise takes `price-up`, then `price-down`.
    assert!(
        svg.contains(r##"fill="#008932" font-weight="500">▲ +1.23%</text>"##),
        "{svg}"
    );
    let zh = chart_svg(item.clone(), "zh-Hans").unwrap();
    assert!(
        zh.contains(r##"fill="#d70015" font-weight="500">▲ +1.23%</text>"##),
        "{zh}"
    );
    assert!(svg.contains(">Source: HKEX filings</text>"), "{svg}");

    // On the narrowest paper a long label gives way: a cut figure reads as another number, so the figure, its move
    // and its date are boxed to the row's inner edge (12 inside the paper), and only the label is cut.
    let label = "Closing price on the Main Board HK";
    let mut long = item.clone();
    long["snapshot"]["label"] = json!(label);
    let whole = chart_svg_at(long.clone(), json!({ "locale": "en", "width": 640 })).unwrap();
    let narrow = chart_svg_at(long, json!({ "locale": "en", "width": 240 })).unwrap();
    assert_well_formed(&narrow);
    for (svg, width) in [(&whole, 640.0), (&narrow, 240.0)] {
        for part in ["41.85 HKD", "▲ +1.23%", "2026-11-27"] {
            let end = clip_end(svg, part).unwrap_or_else(|| panic!("{part} drawn: {svg}"));
            assert!((end - (width - 12.0)).abs() < 0.01, "{part}: {svg}");
        }
    }
    let (narrow_label, whole_label) = (clip_width(&narrow, label), clip_width(&whole, label));
    assert!(narrow_label.unwrap() < whole_label.unwrap(), "{narrow}");

    // A figure too wide for one row with its move and date wraps them, whole, onto the next.
    let mut wide = item.clone();
    wide["snapshot"]["kind"] = json!("amount");
    wide["snapshot"]["unit"] = json!("hundred_million");
    wide["snapshot"]["value"] = json!(1245.6);
    wide["snapshot"]["asOf"] = json!("2026-12-04T08:00:00Z");
    let whole = chart_svg_at(wide.clone(), json!({ "locale": "zh-Hans", "width": 640 })).unwrap();
    let narrow = chart_svg_at(wide, json!({ "locale": "zh-Hans", "width": 240 })).unwrap();
    for (svg, width) in [(&whole, 640.0), (&narrow, 240.0)] {
        for part in ["1,245.6亿 HKD", "▲ +1.23%", "2026-12-04 08:00 UTC"] {
            let end = clip_end(svg, part).unwrap_or_else(|| panic!("{part} drawn: {svg}"));
            assert!((end - (width - 12.0)).abs() < 0.01, "{part}: {svg}");
        }
    }
}

#[test]
fn print_kpi_strip_colors_each_change_and_says_why_a_figure_is_blank() {
    let mut item = fixture_item("kpi_strip");
    item["snapshot"]["missingReasons"] = json!({ "/items/4/value": "not_disclosed" });
    let svg = chart_svg(item.clone(), "en").unwrap();
    assert_well_formed(&svg);
    let snapshot: KpiSnapshot = decode(&item["snapshot"]);
    let close = &snapshot.items[0];
    let rise = kpi_change(close, snapshot.unit, Locale::En).unwrap();
    assert_eq!(rise.direction, Some(Direction::Up));
    // English is green-up: a rise takes the `price-up` token.
    assert!(
        svg.contains(&format!(
            r##"fill="#008932" font-weight="500">{}</text>"##,
            rise.text
        )),
        "{svg}"
    );
    let vs = (labels(Locale::En).compared_with)("Previous close");
    assert!(svg.contains(&written(&vs, "#5f5d57")), "{svg}");
    // The blank ROE stays blank, as on screen, and since paper has no cue to press, its reason is written under it.
    assert_eq!(svg.matches(r#"font-size="20""#).count(), 4);
    let reason = disclosures(Locale::En).missing(MissingReason::NotDisclosed);
    assert!(svg.contains(&written(reason, "#5f5d57")), "{svg}");
    // Five tiles are a row of three over a row of two.
    assert_eq!(svg.matches(r#"rx="8""#).count(), 5);

    // Chinese is red-up: the same rise takes the `price-down` token.
    let zh = chart_svg(item, "zh-Hans").unwrap();
    let rise = kpi_change(close, snapshot.unit, Locale::ZhHans).unwrap();
    assert!(zh.contains(&format!(
        r##"fill="#d70015" font-weight="500">{}</text>"##,
        rise.text
    )));
    // The snapshot names its source: the view ends with the line the screen draws beside its as-of line.
    assert!(svg.contains(">Source: HKEX filings</text>"), "{svg}");
    assert!(zh.contains(">数据来源：HKEX filings</text>"), "{zh}");
}

#[test]
fn print_metric_compare_writes_the_picked_metrics_with_their_previous_figure() {
    let item = fixture_item("metric_compare");
    let svg = chart_svg(item.clone(), "en").unwrap();
    assert_well_formed(&svg);
    let words = labels(Locale::En);
    // Three metrics picked of four: operating cash flow stays out.
    assert!(svg.contains(">Revenue</text>") && svg.contains(">Gross margin</text>"));
    assert!(!svg.contains("Operating cash flow"));
    let previous = period_text(
        &decode(&json!({ "periodEnd": "2024-12-31", "periodType": "FY" })),
        Locale::En,
    );
    let earlier = format_figure_text(metric_figure(
        MetricKind::Percent,
        Some(Unit::Million),
        Some(37.93),
    ));
    assert!(
        svg.contains(&written(&(words.labelled)(&previous, &earlier), "#5f5d57")),
        "{svg}"
    );
    assert_eq!(svg.matches(r#"rx="8""#).count(), 3);
}

#[test]
fn print_shareholding_draws_a_bar_per_holder_and_the_others_last() {
    let mut item = fixture_item("shareholding");
    item["snapshot"]["otherPercent"] = json!(48.0);
    let svg = chart_svg(item, "en").unwrap();
    assert_well_formed(&svg);
    assert!(svg.contains(">Harbour Family Trust</text>"));
    assert!(svg.contains(&format!(
        r##"fill="#21201c" font-size="13">{}</text>"##,
        percent_text(Some(32.15), Locale::En)
    )));
    assert!(svg.contains(&written(
        &count_text(Some(1_286_000_000.0), Locale::En),
        "#5f5d57"
    )));
    // Five holders and the others: a track and a fill each, the holders in chart-3 and the others muted.
    assert_eq!(svg.matches(r##"fill="#efede6""##).count(), 6);
    assert_eq!(svg.matches(r##"rx="3" fill="#6d4fd1""##).count(), 5);
    let others = labels(Locale::En).other_holders;
    assert!(svg.contains(&format!(">{others}</text>")));
    assert!(svg.contains(r##"rx="3" fill="#5f5d57""##));
}

#[test]
fn print_change_list_draws_each_path_and_colors_each_change() {
    let item = fixture_item("change_list");
    let svg = chart_svg(item.clone(), "en").unwrap();
    assert_well_formed(&svg);
    let snapshot: ChangeListSnapshot = decode(&item["snapshot"]);
    assert_eq!(
        svg.matches(r##"stroke="#2257d6" stroke-width="1.5""##)
            .count(),
        snapshot.items.iter().filter(|e| e.series.len() > 1).count()
    );
    for entry in &snapshot.items {
        let change = fin_ui::core::format::format_percent_change_in(
            entry.change_percent,
            Locale::En.format(),
        );
        let fill = match change.direction {
            Some(Direction::Up) => "#008932",
            Some(Direction::Down) => "#d70015",
            _ => continue,
        };
        assert!(
            svg.contains(&format!(
                r#"fill="{fill}" font-size="13">{}</text>"#,
                change.text
            )),
            "{svg}"
        );
        assert!(svg.contains(&written(&entry.note, "#5f5d57")));
    }
}

#[test]
fn print_event_timeline_writes_every_event_and_its_link_address() {
    let item = fixture_item("event_timeline");
    let svg = chart_svg(item.clone(), "en").unwrap();
    assert_well_formed(&svg);
    let snapshot: EventTimelineSnapshot = decode(&item["snapshot"]);
    // The screen previews three behind "+N more"; paper writes all five.
    assert!(snapshot.events.len() > 3);
    for event in &snapshot.events {
        assert!(
            svg.contains(&format!(
                ">{}</text>",
                fin_ui::cards::print::escape(&event.title)
            )),
            "{}",
            event.title
        );
    }
    assert!(svg.contains(">https://www.hkexnews.hk/index.htm</text>"));
    assert!(svg.contains(&format!(
        ">{}</text>",
        labels(Locale::En).events.get(EventType::Buyback)
    )));

    // A long title wraps at the width instead of running off the page, in CJK too.
    let mut long = item;
    long["snapshot"]["events"][0]["title"] =
        json!("中期股息派發公告及暫停辦理股份過戶登記手續之安排與相關事項說明");
    let narrow: fin_ui::exports::ChartSvgOptionsInput =
        decode(&json!({ "locale": "zh-Hant", "width": 240 }));
    let svg = fin_ui::exports::FinanceExports::render_chart_svg(decode(&long), narrow).unwrap();
    assert_well_formed(&svg);
    // 18 full-width characters fit 240 points at 13 points each; the 19th starts the next line.
    assert!(
        svg.contains(">中期股息派發公告及暫停辦理股份過戶登</text>"),
        "{svg}"
    );
    assert!(svg.contains(">記手續之安排與相關事項說明</text>"), "{svg}");
}

#[test]
fn print_valuation_sensitivity_boxes_the_base_case_and_explains_a_blank_cell() {
    let mut item = fixture_item("valuation_sensitivity");
    item["snapshot"]["missingReasons"] = json!({ "/values/4/2": "under_review" });
    let svg = chart_svg(item, "en").unwrap();
    assert_well_formed(&svg);
    // The base case (8%, 2%) is boxed in the foreground and bold; 45.5 is above the 41.85 close, so green-up.
    assert!(
        svg.contains(r##"rx="2" fill="#efede6" stroke="#21201c""##),
        "{svg}"
    );
    assert!(
        svg.contains(r##"fill="#008932" font-weight="600">45.5</text>"##),
        "{svg}"
    );
    // 40 is below the close: the fall's color.
    assert!(svg.contains(r##"fill="#d70015">40</text>"##), "{svg}");
    let reason = disclosures(Locale::En).missing(MissingReason::UnderReview);
    let line = (labels(Locale::En).labelled)(Locale::En.no_value(), reason);
    assert!(svg.contains(&written(&line, "#5f5d57")), "{svg}");
}

#[test]
fn print_palette_takes_the_muted_token_from_the_app() {
    let options: fin_ui::exports::ChartSvgOptionsInput =
        decode(&json!({ "locale": "en", "palette": { "muted": "var(--muted)" } }));
    let svg = fin_ui::exports::FinanceExports::render_chart_svg(
        decode(&fixture_item("kpi_strip")),
        options,
    )
    .unwrap();
    assert!(svg.contains(r#"rx="8" fill="var(--muted)""#), "{svg}");
}

#[test]
fn the_next_token_unlock_is_a_lockup_marker_with_the_days_total() {
    let snapshot: TokenSupplySnapshot = decode(&json!({
        "asOf": "2026-12-08", "symbol": "ARB", "quote": "USD", "decimals": 0,
        "unlocks": [
            { "date": "2026-12-08", "recipient": "Team", "amount": 1.0 },
            { "date": "2026-12-16", "recipient": "Team", "amount": 56_130_000.0 },
            { "date": "2026-12-16", "recipient": "Investors", "amount": 36_520_000.0 },
            { "date": "2027-01-16", "recipient": "Team", "amount": 56_130_000.0 }
        ]
    }));
    // The unlock on the snapshot's own date is past; both 12-16 releases add up.
    let marker = unlock_marker(&snapshot, Locale::En).unwrap().unwrap();
    assert_eq!(
        marker,
        KLineMarker {
            date: "2026-12-16".into(),
            event: Some(EventType::Lockup),
            signal: None,
            risk: None,
            label: Some("Unlock 92.65M ARB".into()),
        }
    );
    assert_eq!(
        unlock_marker(&snapshot, Locale::ZhHans)
            .unwrap()
            .unwrap()
            .label
            .as_deref(),
        Some("解锁 9,265万 ARB")
    );

    let mut past = snapshot.clone();
    past.as_of = "2027-01-16".into();
    assert_eq!(unlock_marker(&past, Locale::En), Ok(None));
}

#[test]
fn a_chip_distribution_writes_its_profitable_share_and_average_cost() {
    use fin_ui::cards::labels::chips;
    use fin_ui::core::chips::ChipError;

    let snapshot: ChipDistributionSnapshot = decode(&json!({
        "asOf": "2026-12-08", "currency": "CNY", "priceDigits": 4, "price": 10.2,
        "levels": [
            { "price": 9.6, "percent": 30.0 },
            { "price": 10.0, "percent": 40.0 },
            { "price": 10.4, "percent": 30.0 }
        ]
    }));
    let model = chip_model(&snapshot, Locale::En).unwrap();
    assert_eq!(
        (
            model.profitable.as_str(),
            model.average_cost.as_str(),
            model.price.as_str()
        ),
        // 9.6 × 0.3 + 10 × 0.4 + 10.4 × 0.3 = 10, written to four significant digits with trailing zeros trimmed.
        ("70%", "10", "10.2")
    );

    let mut unsorted = snapshot.clone();
    unsorted.levels.reverse();
    assert_eq!(
        chip_model(&unsorted, Locale::En),
        Err(ChipError::Unsorted { index: 1 })
    );

    let words = |locale: Locale| {
        let l = chips(locale);
        [l.profitable, l.average_cost, l.price]
    };
    assert_eq!(words(Locale::En), ["In profit", "Avg. cost", "Price"]);
    assert_eq!(words(Locale::ZhHans), ["获利比例", "平均成本", "现价"]);
    assert_eq!(words(Locale::ZhHant), ["獲利比例", "平均成本", "現價"]);
    assert_eq!(words(Locale::ZhHk), words(Locale::ZhHant));
}

#[test]
fn render_k_line_svg_pictures_the_workbench_over_a_range() {
    use fin_ui::exports::{FinanceExports, KLineSvgView};
    let rows: Vec<Value> = (0..40)
        .map(|i| {
            let c = 100.0 + f64::from(i) * 0.5;
            let date = if i < 28 {
                format!("2026-11-{:02}", i + 1)
            } else {
                format!("2026-12-{:02}", i - 27)
            };
            json!({
                "date": date,
                "open": c - 0.4, "high": c + 1.0, "low": c - 1.0, "close": c, "volume": 1000 + i
            })
        })
        .collect();
    let data = decode(&json!(rows));
    let settings = decode(&json!({ "chartType": "ohlc", "indicators": [{ "name": "rsi" }] }));
    let drawings = decode(&json!([{
        "id": "d1", "kind": "horizontalLine", "points": [{ "date": "2026-11-10", "price": 104.0 }],
        "text": "agent level", "color": 1, "locked": false, "source": "agent"
    }]));
    let view: KLineSvgView =
        decode(&json!({ "from": "2026-11-05", "to": "2026-11-20", "height": 300 }));
    let options = decode(&json!({ "locale": "zh-Hans", "width": 600 }));
    let svg =
        FinanceExports::render_k_line_svg(data, settings, drawings, view.clone(), options).unwrap();
    assert!(svg.contains(r#"width="600""#));
    assert!(svg.contains("K 线 2026-11-05 – 2026-11-20"));
    assert!(svg.contains("agent level"));
    assert!(svg.contains("RSI"));
    let empty = KLineSvgView {
        from: Some("2027-01-01".into()),
        ..view
    };
    let error = FinanceExports::render_k_line_svg(
        decode(&json!(rows)),
        decode(&json!({})),
        Vec::new(),
        empty,
        decode(&json!({ "locale": "en" })),
    )
    .unwrap_err();
    assert!(format!("{error:?}").contains("no bar"));
}

/// The gallery's web-sourced sample `name`: `kpi`, `table`, `statement` or `peers`.
fn web_sample(name: &str) -> Value {
    let source = std::fs::read_to_string("examples/gallery/web-fixtures.ts").unwrap();
    let json = source.split_once("= ").expect("an assignment").1;
    let samples: Value = serde_json::from_str(json.trim().trim_end_matches(';')).unwrap();
    samples[name].clone()
}

fn web_svg(snapshot: &Value, options: Value) -> Result<String, String> {
    use fin_ui::exports::FinanceExports;
    FinanceExports::render_web_sourced_svg(decode(snapshot), decode(&options))
        .map_err(|e| format!("{e:?}"))
}

#[test]
fn every_web_sourced_drawing_carries_its_mark_dates_and_pages() {
    let marks = [
        ("en", "From the web · not verified"),
        ("zh-Hans", "网页来源 · 未核实"),
        ("zh-Hant", "網頁來源 · 未核實"),
        ("zh-HK", "網頁來源 · 未核實"),
    ];
    for name in ["kpi", "statement", "peers"] {
        let snapshot = web_sample(name);
        for (locale, mark) in marks {
            for width in [240, 712] {
                // The app's own label follows the mark and cannot replace it.
                let options = json!({ "locale": locale, "width": width, "label": "Mine" });
                let svg = web_svg(&snapshot, options).unwrap();
                assert_well_formed(&svg);
                assert!(svg.contains(&format!(">{mark}</text>")), "{name} {locale}");
                assert!(svg.contains(&format!("<title>{mark} · Mine</title>")));
                assert!(!svg.contains("<a "), "an address in print is plain text");
            }
        }
        let svg = web_svg(&snapshot, json!({ "locale": "en", "width": 1200 })).unwrap();
        for source in snapshot["sources"].as_array().unwrap() {
            let address = source["url"].as_str().unwrap();
            assert!(svg.contains(&format!(">{address}</text>")), "{address}");
        }
        assert!(svg.contains("As of 2025-12-31 · Captured 2026-12-27"));
    }
    // A page without a publish date says none; its capture time does not fill in.
    let svg = web_svg(&web_sample("kpi"), json!({ "locale": "en", "width": 1200 })).unwrap();
    let pages = [
        "[1] HKEXnews · Annual results for the year ended 31 December 2025 · Published 2026-03-18 · Captured 2026-12-27 08:15 UTC",
        "[2] Example Finance · Harbour Lighthouse lifts payout · Captured 2026-12-28 01:40 UTC",
    ];
    for page in pages {
        assert!(svg.contains(&format!(">{page}</text>")), "{page}");
    }
}

#[test]
fn a_web_sourced_view_shows_the_name_the_page_gives_a_row() {
    let svg = web_svg(&web_sample("peers"), json!({ "locale": "en" })).unwrap();
    assert!(svg.contains(">Return on equity (ROE)</text>"));
    // The converted figure stands beside the page's wording, with the number of its page.
    let kpi = web_svg(
        &web_sample("kpi"),
        json!({ "locale": "zh-HK", "width": 2000 }),
    )
    .unwrap();
    assert!(
        kpi.contains("Dividend per share 32.47分 → CNY 0.3247 [2]"),
        "{kpi}"
    );
    // The names a narrow column cuts are written out under the drawing.
    let svg = web_svg(
        &web_sample("statement"),
        json!({ "locale": "en", "width": 2000 }),
    )
    .unwrap();
    assert!(svg.contains(
        ">Row on page: Operating profit — Loss from operations after impairment; Operating profit — Profit from operations; Net income to parent — Profit attributable to equity holders of the Company</text>"
    ));
}

#[test]
fn a_web_sourced_figure_without_wording_or_quote_is_not_drawn() {
    let figure = "/kpiStrip/items/0/value";
    let refused = |name: &str, change: &dyn Fn(&mut Value)| {
        let mut snapshot = web_sample(name);
        change(&mut snapshot);
        let tables = web_sourced_tables(&decode(&snapshot), &FinanceProps::default(), Locale::En);
        assert!(tables.is_err());
        web_svg(&snapshot, json!({ "locale": "en" })).unwrap_err()
    };
    let error = refused("kpi", &|s| {
        s["figures"].as_object_mut().unwrap().remove(figure);
    });
    assert!(error.contains("no page wording for /kpiStrip/items/0/value"));
    let error = refused("kpi", &|s| s["figures"][figure]["cite"] = json!("q9"));
    assert!(error.contains("no quote"), "{error}");
    let error = refused("kpi", &|s| {
        s["citations"]
            .as_object_mut()
            .unwrap()
            .remove("/kpiStrip/currency");
    });
    assert!(error.contains("no quote for /kpiStrip/currency"), "{error}");
    let error = refused("kpi", &|s| {
        s["citations"]["/kpiStrip/asOf"] = json!([]);
    });
    assert!(error.contains("no quote for /kpiStrip/asOf"), "{error}");
    let error = refused("kpi", &|s| s["kpiStrip"]["currency"] = Value::Null);
    assert!(error.contains("no currency"), "{error}");
    let error = refused("kpi", &|s| s["kpiStrip"]["source"] = json!("HKEX filings"));
    assert!(error.contains("no data tool"), "{error}");
    let error = refused("kpi", &|s| {
        s["peerComparison"] = web_sample("peers")["peerComparison"].clone();
    });
    assert!(error.contains("exactly one view"), "{error}");
    // A table has no drawing of its own: its marked tables are its projection.
    let error = web_svg(&web_sample("table"), json!({ "locale": "en" })).unwrap_err();
    assert!(error.contains("web_sourced_tables"), "{error}");
}

#[test]
fn web_sourced_tables_give_each_figure_its_status_wording_quote_address_and_dates() {
    let tables = |name: &str, locale| {
        let snapshot = decode(&web_sample(name));
        web_sourced_tables(&snapshot, &FinanceProps::default(), locale).unwrap()
    };
    let row = |table: &DataTableModel, index: usize| -> Vec<String> {
        table.rows[index].iter().map(|c| c.text.clone()).collect()
    };
    let kpi = tables("kpi", Locale::ZhHk);
    assert_eq!(kpi.len(), 3);
    assert!(
        kpi.iter()
            .all(|t| t.title.starts_with("網頁來源 · 未核實 · "))
    );
    // The view's own rows carry the mark, not only their title.
    assert!(
        kpi[0]
            .rows
            .iter()
            .all(|r| r.last().unwrap().text == "網頁來源 · 未核實")
    );
    // Cents on the page, whole units in the view: both are written.
    assert_eq!(
        row(&kpi[1], 2),
        [
            "Dividend per share",
            "CNY 0.3247",
            "32.47分",
            "末期股息",
            "網頁來源 · 未核實",
            "2025-12-31",
            "2026-12-28 01:40 UTC",
            "末期股息每股人民幣32.47分 / Year ended 31 December 2025 / (Expressed in CNY millions)",
            "Example Finance",
            "https://news.example.com/markets/harbour-lighthouse-2025",
        ]
    );
    // A figure the pages do not give is blank in the view and has no evidence row.
    assert_eq!(kpi[1].rows.len(), 3);

    // Each figure keeps its own date, and a loss its sign.
    let table = tables("table", Locale::En);
    assert_eq!(
        row(&table[1], 1)[..6],
        [
            "Revenue · Kowloon Neon",
            "HKD 22.65B",
            "22.65 billion",
            "Turnover",
            "From the web · not verified",
            "2025-06-30",
        ]
    );
    let statement = tables("statement", Locale::En);
    let loss = &statement[1].rows[2];
    assert_eq!(
        [
            &*loss[0].text,
            &*loss[1].text,
            &*loss[2].text,
            &*loss[5].text
        ],
        [
            "Operating profit · FY 2025-12-31",
            "CNY −41.25B",
            "−41,250 million",
            "2025-12-31"
        ]
    );
    assert_eq!(loss[1].value, Some(-41_250_000_000.0));
}

#[test]
fn print_statement_chart_writes_a_loss_right_of_the_line_names() {
    let item = json!({ "component": "statement_chart", "props": {}, "snapshot": web_sample("statement")["statementChart"] });
    let svg = chart_svg(item, "en").unwrap();
    // The names' column is 160 pt at this width. The loss ends at `x`; its text is at most 0.7 em a character.
    let label = "−41.25B";
    let at = svg.find(&format!(">{label}</text>")).expect("the loss");
    let open = svg[..at].rfind("<text x=\"").expect("its text") + 9;
    let x: f64 = svg[open..].split('"').next().unwrap().parse().unwrap();
    assert!(x - 7.0 * 0.7 * 11.0 >= 152.0, "the loss ends at {x}");
}

#[test]
fn print_kpi_strip_breaks_a_row_too_narrow_for_its_figures() {
    let item =
        json!({ "component": "kpi_strip", "props": {}, "snapshot": web_sample("kpi")["kpiStrip"] });
    let boxed = |width: f64| {
        let options = json!({ "locale": "en", "width": width });
        let svg = chart_svg_at(item.clone(), options).unwrap();
        clip_width(&svg, "751.8B").expect("the figure is drawn")
    };
    // Five characters of 0.6 em and a capital of 0.68, at 20 pt.
    for width in [240.0, 300.0, 360.0, 712.0] {
        assert!(boxed(width) >= 73.6, "{width}: {}", boxed(width));
    }
    // Three tiles to a row where they fit: a third of the width each.
    assert!(boxed(712.0) < 712.0 / 3.0);
}

#[test]
fn a_gamma_board_leaves_out_what_it_cannot_price_and_names_the_walls() {
    use fin_ui::cards::options::gamma::{GammaTerms, gamma_board, near_strikes};
    use fin_ui::cards::options::spec::OptionChainSnapshot;
    let quote = |open: f64| json!({ "ivPercent": 25, "openInterest": open });
    let chain: OptionChainSnapshot = decode(&json!({
        "asOf": "2026-12-08", "underlying": "DEMO", "currency": "USD", "spot": 100,
        "expiries": [
            { "date": "2026-12-30", "days": 22, "rows": [
                { "strike": 95, "call": quote(10.0), "put": quote(900.0) },
                { "strike": 100, "call": quote(10.0), "put": { "openInterest": 50 } },
                { "strike": 105, "call": quote(800.0), "put": { "openInterest": 0 } },
            ] },
            { "date": "2026-12-08", "days": 0, "rows": [{ "strike": 100, "call": quote(5.0) }] },
        ],
    }));
    let board = gamma_board(
        &chain,
        GammaTerms {
            multiplier: 100.0,
            rate_percent: 0.0,
            dividend_yield_percent: 0.0,
        },
    );
    assert_eq!(board.strikes, [105.0, 100.0, 95.0]);
    // No open puts at 105 need no volatility; the put at 100 does, and the expiry with no days left has no gamma.
    assert!(board.cells[0][0].unwrap() > 0.0);
    assert_eq!(board.cells[1], [None, None]);
    assert!(board.cells[2][0].unwrap() < 0.0);
    assert_eq!(board.left_out, 2);
    // A strike the second expiry does not list is blank without counting as left out.
    assert_eq!(board.cells[0][1], None);
    assert_eq!((board.call_wall, board.put_wall), (Some(105.0), Some(95.0)));
    let sum = board.cells[0][0].unwrap() + board.cells[2][0].unwrap();
    assert!((board.net.unwrap() - sum).abs() < 1e-6);

    let strikes = [130.0, 120.0, 110.0, 100.0, 90.0];
    assert_eq!(near_strikes(&strikes, 119.0, 3), 0..3);
    assert_eq!(near_strikes(&strikes, 80.0, 3), 2..5);
    assert_eq!(near_strikes(&strikes, 80.0, 9), 0..5);
    // By distance, not by count on each side: the strikes are not always evenly spaced.
    let uneven = [200.0, 150.0, 100.0, 99.0, 98.0];
    assert_eq!(near_strikes(&uneven, 100.0, 3), 2..5);
}
