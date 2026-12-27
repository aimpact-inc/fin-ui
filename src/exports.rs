//! NSH module exports of fin-ui's formatter, data helpers and localized labels.
//!
//! Each function is a thin wrapper over [`crate::core::format`], [`crate::cards::data`] or
//! [`crate::cards::labels`], registered into the `fin-ui` native module set in [`crate`].

use nsh_core::JsonValue;
use nsh_core::element::{
    JsError, JsHost, JsIn, JsKind, JsOwned, JsRaw, JsValue, PropError, Rows, TsTypes,
};
use nsh_core::prelude::{JsObject, PropEnum, SharedString, module};

use crate::base::{CHART_TOKENS, ChartPaletteName, Locale, PaletteColors, PriceConvention};
use crate::cards::data::{self, DataCell, DataTableModel, FinanceItem, RebasedChange};
use crate::cards::labels::{
    self, ColumnLabels, ComponentLabels, EventLabels, FinanceLabels, IndicatorLabels, PeriodLabels,
    ReportLabels,
};
use crate::cards::print::{self, ChartSvgOptions};
use crate::cards::spec::*;
use crate::charts::kline::view::{
    self as kline_view, KLineSettings, KLineSettingsRestored, KLineViewCommandArg,
    KLineViewCommandResult,
};
use crate::charts::kline::{
    KLineDrawing, KLineDrawingKind, KLineDrawingSource, KLineIndicatorSpec, KLineSession,
    KLineStudy, bars_of,
};
use crate::core::format::{self, AmountUnit, Comparison, Delta, Direction, Figure, Measure};
use crate::core::kline::Session;
use crate::core::kline::command::{self as kline_command, Command, ErrorCode, StudyPane};
use crate::core::kline::drawing::{self as kline_drawing, DrawingErrorCode};

fn expect_object(value: JsIn<'_>) -> Result<(), PropError> {
    if value.kind() != JsKind::Object {
        return Err(value.expected("an object"));
    }
    Ok(())
}

fn read_field<T: JsValue>(value: JsIn<'_>, key: &str) -> Result<T, PropError> {
    let field = value.field(key)?;
    T::from_js(field.get()).map_err(|error| PropError(format!("`{key}`: {error}")))
}

fn string_object<'a>(
    host: &'a dyn JsHost,
    entries: &[(&str, &str)],
) -> Result<JsOwned<'a>, PropError> {
    let owned = JsOwned::new(host, host.new_object()?);
    let obj = owned.get().raw();
    for &(key, value) in entries {
        host.set_field(obj, key, host.new_string(value)?)?;
    }
    Ok(owned)
}

fn unit_of(unit: AmountUnit) -> Unit {
    match unit {
        AmountUnit::One => Unit::One,
        AmountUnit::Thousand => Unit::Thousand,
        AmountUnit::TenThousand => Unit::TenThousand,
        AmountUnit::Million => Unit::Million,
        AmountUnit::HundredMillion => Unit::HundredMillion,
        AmountUnit::Trillion => Unit::Trillion,
    }
}

fn set_measure(host: &dyn JsHost, obj: JsRaw, measure: Measure) -> Result<(), PropError> {
    let kind = match measure {
        Measure::Amount(unit) => {
            host.set_field(obj, "unit", host.new_string(unit_of(unit).js_name())?)?;
            "amount"
        }
        Measure::PerShare => "per_share",
        Measure::Percent => "percent",
        Measure::Ratio => "ratio",
        Measure::Count => "count",
        Measure::Days => "days",
        Measure::Price { sig_digits } => {
            host.set_field(obj, "sigDigits", host.new_number(sig_digits.into()))?;
            "price"
        }
        Measure::Quantity { decimals } => {
            host.set_field(obj, "decimals", host.new_number(decimals.into()))?;
            "quantity"
        }
        Measure::Rate { places } => {
            host.set_field(obj, "places", host.new_number(places.into()))?;
            "rate"
        }
        Measure::Points => "points",
        Measure::Bps => "bps",
    };
    host.set_field(obj, "kind", host.new_string(kind)?)?;
    Ok(())
}

/// Reads a small whole-number field that must lie in `range`, so the formatter's own bounds are never crossed.
fn read_digits(
    value: JsIn<'_>,
    key: &str,
    range: std::ops::RangeInclusive<u8>,
) -> Result<u8, PropError> {
    let n: u16 = read_field(value, key)?;
    u8::try_from(n)
        .ok()
        .filter(|n| range.contains(n))
        .ok_or_else(|| {
            PropError(format!(
                "`{key}`: expected {}..={}, got {n}",
                range.start(),
                range.end()
            ))
        })
}

impl JsValue for Direction {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("Direction", |_| {
            "export type Direction = \"up\" | \"down\" | \"flat\";".to_owned()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.as_string().as_deref() {
            Some("up") => Ok(Self::Up),
            Some("down") => Ok(Self::Down),
            Some("flat") => Ok(Self::Flat),
            _ => Err(value.expected("one of \"up\" | \"down\" | \"flat\"")),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let name = match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Flat => "flat",
        };
        Ok(JsOwned::new(host, host.new_string(name)?))
    }
}

impl JsValue for Delta {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("Delta", |types| {
            let direction = Option::<Direction>::ts_type(types);
            format!("export interface Delta {{\n  direction: {direction};\n  text: string;\n}}")
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        expect_object(value)?;
        Ok(Self {
            direction: read_field(value, "direction")?,
            text: read_field(value, "text")?,
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        let obj = owned.get().raw();
        host.set_field(obj, "direction", self.direction.to_js(host)?.into_raw())?;
        host.set_field(obj, "text", host.new_string(&self.text)?)?;
        Ok(owned)
    }
}

impl JsValue for Measure {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("Measure", |types| {
            let unit = Unit::ts_type(types);
            format!(
                "export type Measure =\n  | {{ kind: \"amount\"; unit: {unit} }}\n  | {{ kind: \"per_share\" | \"percent\" | \"ratio\" | \"count\" | \"days\" | \"points\" | \"bps\"; unit?: never }}\n  | {{ kind: \"price\"; sigDigits: number }}\n  | {{ kind: \"quantity\"; decimals: number }}\n  | {{ kind: \"rate\"; places: number }};"
            )
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        expect_object(value)?;
        let kind: String = read_field(value, "kind")?;
        Ok(match kind.as_str() {
            "amount" => Self::Amount(read_field::<Unit>(value, "unit")?.into()),
            "per_share" => Self::PerShare,
            "percent" => Self::Percent,
            "ratio" => Self::Ratio,
            "count" => Self::Count,
            "days" => Self::Days,
            "price" => Self::Price {
                sig_digits: read_digits(value, "sigDigits", 1..=17)?,
            },
            "quantity" => Self::Quantity {
                decimals: read_digits(value, "decimals", 0..=100)?,
            },
            "rate" => Self::Rate {
                places: read_digits(value, "places", 0..=100)?,
            },
            "points" => Self::Points,
            "bps" => Self::Bps,
            _ => {
                return Err(PropError(format!(
                    "`kind`: expected one of \"amount\" | \"per_share\" | \"percent\" | \"ratio\" | \"count\" | \"days\" | \"price\" | \"quantity\" | \"rate\" | \"points\" | \"bps\", got {kind:?}"
                )));
            }
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        set_measure(host, owned.get().raw(), *self)?;
        Ok(owned)
    }
}

impl JsValue for Figure {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("Figure", |types| {
            let measure = Measure::ts_type(types);
            format!("export type Figure = {measure} & {{ value?: number | null }};")
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let measure = Measure::from_js(value)?;
        let num = read_field(value, "value")?;
        Ok(Self::new(measure, num))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        let obj = owned.get().raw();
        set_measure(host, obj, self.measure)?;
        host.set_field(obj, "value", self.value.to_js(host)?.into_raw())?;
        Ok(owned)
    }
}

impl JsValue for Comparison {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("Comparison", |types| {
            let measure = Measure::ts_type(types);
            format!(
                "export type Comparison = {measure} & {{ current?: number | null; previous?: number | null }};"
            )
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let measure = Measure::from_js(value)?;
        let current = read_field(value, "current")?;
        let previous = read_field(value, "previous")?;
        Ok(Self::new(measure, current, previous))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        let obj = owned.get().raw();
        set_measure(host, obj, self.measure)?;
        host.set_field(obj, "current", self.current.to_js(host)?.into_raw())?;
        host.set_field(obj, "previous", self.previous.to_js(host)?.into_raw())?;
        Ok(owned)
    }
}

/// A numeric figure value that may be missing (`null` or `undefined`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FigureValue(pub Option<f64>);

impl JsValue for FigureValue {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("FigureValue", |_| {
            "export type FigureValue = number | null | undefined;".to_owned()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Option::<f64>::from_js(value).map(Self)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

/// Any object carrying a declared `kind` (e.g. `Metric`, `AmountMetric`, `Kpi`, `SensitivityMetric`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetricKindInput {
    pub kind: MetricKind,
}

impl JsValue for MetricKindInput {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("{{ kind: {} }}", MetricKind::ts_type(types))
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        expect_object(value)?;
        Ok(Self {
            kind: read_field(value, "kind")?,
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        host.set_field(owned.get().raw(), "kind", self.kind.to_js(host)?.into_raw())?;
        Ok(owned)
    }
}

/// Non-exact `Period` input so `StatementPeriod` (which carries `metrics`) passes without error.
#[derive(Debug, Clone, PartialEq)]
pub struct PeriodInput(pub Period);

impl JsValue for PeriodInput {
    fn ts_type(types: &mut TsTypes) -> String {
        Period::ts_type(types)
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        expect_object(value)?;
        Ok(Self(Period {
            period_end: read_field(value, "periodEnd")?,
            period_type: read_field(value, "periodType")?,
        }))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

impl JsValue for RebasedChange {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("RebasedChange", |_| {
            "export type RebasedChange =\n  | { value: number | null; outOfRange?: never }\n  | { value: null; outOfRange: \"up\" | \"down\" };".to_owned()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        expect_object(value)?;
        let out_of_range = value.field("outOfRange")?;
        if !out_of_range.get().is_nullish() {
            return match out_of_range.get().as_string().as_deref() {
                Some("up") => Ok(Self::AboveRange),
                Some("down") => Ok(Self::BelowRange),
                _ => Err(PropError(format!(
                    "`outOfRange`: {}",
                    out_of_range.get().expected("one of \"up\" | \"down\"")
                ))),
            };
        }
        Ok(Self::Value(read_field(value, "value")?))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        let obj = owned.get().raw();
        match self {
            Self::Value(v) => {
                host.set_field(obj, "value", v.to_js(host)?.into_raw())?;
            }
            Self::AboveRange => {
                host.set_field(obj, "value", host.null())?;
                host.set_field(obj, "outOfRange", host.new_string("up")?)?;
            }
            Self::BelowRange => {
                host.set_field(obj, "value", host.null())?;
                host.set_field(obj, "outOfRange", host.new_string("down")?)?;
            }
        }
        Ok(owned)
    }
}

impl JsValue for DataCell {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("DataCell", |_| {
            "export interface DataCell {\n  text: string;\n  numeric?: boolean;\n  wide?: boolean;\n  value?: number;\n  note?: string;\n}".to_owned()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        expect_object(value)?;
        Ok(Self {
            text: read_field(value, "text")?,
            numeric: read_field::<Option<bool>>(value, "numeric")?.unwrap_or(false),
            wide: read_field::<Option<bool>>(value, "wide")?.unwrap_or(false),
            value: read_field(value, "value")?,
            note: read_field(value, "note")?,
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        let obj = owned.get().raw();
        host.set_field(obj, "text", host.new_string(&self.text)?)?;
        if self.numeric {
            host.set_field(obj, "numeric", host.new_bool(true))?;
        }
        if self.wide {
            host.set_field(obj, "wide", host.new_bool(true))?;
        }
        // Omit absent value/note so `cell.value === undefined` holds in CSV export.
        if let Some(v) = self.value {
            host.set_field(obj, "value", host.new_number(v))?;
        }
        if let Some(note) = &self.note {
            host.set_field(obj, "note", host.new_string(note)?)?;
        }
        Ok(owned)
    }
}

impl JsValue for DataTableModel {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("DataTableModel", |types| {
            let header = Vec::<DataCell>::ts_type(types);
            let rows = Vec::<Vec<DataCell>>::ts_type(types);
            format!(
                "export interface DataTableModel {{\n  title: string;\n  header: {header};\n  rows: {rows};\n  source?: string;\n}}"
            )
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        expect_object(value)?;
        Ok(Self {
            title: read_field(value, "title")?,
            header: read_field(value, "header")?,
            rows: read_field(value, "rows")?,
            source: read_field(value, "source")?,
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        let obj = owned.get().raw();
        host.set_field(obj, "title", host.new_string(&self.title)?)?;
        host.set_field(obj, "header", self.header.to_js(host)?.into_raw())?;
        host.set_field(obj, "rows", self.rows.to_js(host)?.into_raw())?;
        if let Some(source) = &self.source {
            host.set_field(obj, "source", host.new_string(source)?)?;
        }
        Ok(owned)
    }
}

/// The finance widget component identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum FinanceComponent {
    #[prop(rename = "metric_compare")]
    MetricCompare,
    #[prop(rename = "statement_chart")]
    StatementChart,
    #[prop(rename = "price_chart")]
    PriceChart,
    #[prop(rename = "price_trend")]
    PriceTrend,
    #[prop(rename = "relative_trend")]
    RelativeTrend,
    #[prop(rename = "financial_trend")]
    FinancialTrend,
    Shareholding,
    #[prop(rename = "peer_comparison")]
    PeerComparison,
    #[prop(rename = "metric_table")]
    MetricTable,
    #[prop(rename = "event_timeline")]
    EventTimeline,
    #[prop(rename = "change_list")]
    ChangeList,
    #[prop(rename = "kpi_strip")]
    KpiStrip,
    #[prop(rename = "valuation_sensitivity")]
    ValuationSensitivity,
    #[prop(rename = "figure_chip")]
    FigureChip,
    #[prop(rename = "security_summary")]
    SecuritySummary,
    #[prop(rename = "statement_sankey")]
    StatementSankey,
    #[prop(rename = "sector_map")]
    SectorMap,
}

/// Owned finance widget item decoded from JS (`{ component, props, snapshot }`, ignoring Host envelope fields).
#[derive(Debug, Clone, PartialEq)]
pub enum OwnedFinanceItem {
    MetricCompare(MetricCompareProps, MetricCompareSnapshot),
    StatementChart(StatementChartProps, StatementChartSnapshot),
    PriceChart(PriceChartProps, PriceChartSnapshot),
    PriceTrend(PriceTrendProps, PriceTrendSnapshot),
    RelativeTrend(RelativeTrendProps, RelativeTrendSnapshot),
    FinancialTrend(FinancialTrendProps, FinancialTrendSnapshot),
    Shareholding(ShareholdingProps, ShareholdingSnapshot),
    PeerComparison(PeerComparisonProps, PeerComparisonSnapshot),
    MetricTable(MetricTableProps, MetricTableSnapshot),
    EventTimeline(EventTimelineProps, EventTimelineSnapshot),
    ChangeList(ChangeListProps, ChangeListSnapshot),
    KpiStrip(KpiStripProps, KpiSnapshot),
    ValuationSensitivity(ValuationSensitivityProps, ValuationSensitivitySnapshot),
    FigureChip(FigureChipProps, FigureChipSnapshot),
    SecuritySummary(SecuritySummaryProps, SecuritySummarySnapshot),
    StatementSankey(StatementSankeyProps, StatementSankeySnapshot),
    SectorMap(SectorMapProps, SectorMapSnapshot),
}

impl OwnedFinanceItem {
    /// Borrows this item as [`FinanceItem`].
    #[must_use]
    pub fn as_item(&self) -> FinanceItem<'_> {
        match self {
            Self::MetricCompare(p, s) => FinanceItem::MetricCompare(p, s),
            Self::StatementChart(p, s) => FinanceItem::StatementChart(p, s),
            Self::PriceChart(p, s) => FinanceItem::PriceChart(p, s),
            Self::PriceTrend(p, s) => FinanceItem::PriceTrend(p, s),
            Self::RelativeTrend(p, s) => FinanceItem::RelativeTrend(p, s),
            Self::FinancialTrend(p, s) => FinanceItem::FinancialTrend(p, s),
            Self::Shareholding(p, s) => FinanceItem::Shareholding(p, s),
            Self::PeerComparison(p, s) => FinanceItem::PeerComparison(p, s),
            Self::MetricTable(p, s) => FinanceItem::MetricTable(p, s),
            Self::EventTimeline(p, s) => FinanceItem::EventTimeline(p, s),
            Self::ChangeList(p, s) => FinanceItem::ChangeList(p, s),
            Self::KpiStrip(p, s) => FinanceItem::KpiStrip(p, s),
            Self::ValuationSensitivity(p, s) => FinanceItem::ValuationSensitivity(p, s),
            Self::FigureChip(p, s) => FinanceItem::FigureChip(p, s),
            Self::SecuritySummary(p, s) => FinanceItem::SecuritySummary(p, s),
            Self::StatementSankey(p, s) => FinanceItem::StatementSankey(p, s),
            Self::SectorMap(p, s) => FinanceItem::SectorMap(p, s),
        }
    }
}

impl JsValue for OwnedFinanceItem {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("FinanceItem", |types| {
            let branches = [
                (
                    FinanceComponent::MetricCompare,
                    MetricCompareProps::ts_type(types),
                    MetricCompareSnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::StatementChart,
                    StatementChartProps::ts_type(types),
                    StatementChartSnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::PriceChart,
                    PriceChartProps::ts_type(types),
                    PriceChartSnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::PriceTrend,
                    PriceTrendProps::ts_type(types),
                    PriceTrendSnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::RelativeTrend,
                    RelativeTrendProps::ts_type(types),
                    RelativeTrendSnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::FinancialTrend,
                    FinancialTrendProps::ts_type(types),
                    FinancialTrendSnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::Shareholding,
                    ShareholdingProps::ts_type(types),
                    ShareholdingSnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::PeerComparison,
                    PeerComparisonProps::ts_type(types),
                    PeerComparisonSnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::MetricTable,
                    MetricTableProps::ts_type(types),
                    MetricTableSnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::EventTimeline,
                    EventTimelineProps::ts_type(types),
                    EventTimelineSnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::ChangeList,
                    ChangeListProps::ts_type(types),
                    ChangeListSnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::KpiStrip,
                    KpiStripProps::ts_type(types),
                    KpiSnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::ValuationSensitivity,
                    ValuationSensitivityProps::ts_type(types),
                    ValuationSensitivitySnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::FigureChip,
                    FigureChipProps::ts_type(types),
                    FigureChipSnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::SecuritySummary,
                    SecuritySummaryProps::ts_type(types),
                    SecuritySummarySnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::StatementSankey,
                    StatementSankeyProps::ts_type(types),
                    StatementSankeySnapshot::ts_type(types),
                ),
                (
                    FinanceComponent::SectorMap,
                    SectorMapProps::ts_type(types),
                    SectorMapSnapshot::ts_type(types),
                ),
            ];
            let body = branches
                .into_iter()
                .map(|(component, props, snapshot)| {
                    format!(
                        "  | {{ component: {:?}; props: {props}; snapshot: {snapshot} }}",
                        component.js_name()
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            format!("export type FinanceItem =\n{body};")
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        expect_object(value)?;
        let component: FinanceComponent = read_field(value, "component")?;
        Ok(match component {
            FinanceComponent::MetricCompare => {
                Self::MetricCompare(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::StatementChart => {
                Self::StatementChart(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::PriceChart => {
                Self::PriceChart(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::PriceTrend => {
                Self::PriceTrend(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::RelativeTrend => {
                Self::RelativeTrend(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::FinancialTrend => {
                Self::FinancialTrend(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::Shareholding => {
                Self::Shareholding(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::PeerComparison => {
                Self::PeerComparison(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::MetricTable => {
                Self::MetricTable(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::EventTimeline => {
                Self::EventTimeline(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::ChangeList => {
                Self::ChangeList(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::KpiStrip => {
                Self::KpiStrip(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::ValuationSensitivity => Self::ValuationSensitivity(
                read_field(value, "props")?,
                read_field(value, "snapshot")?,
            ),
            FinanceComponent::FigureChip => {
                Self::FigureChip(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::SecuritySummary => {
                Self::SecuritySummary(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::StatementSankey => {
                Self::StatementSankey(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
            FinanceComponent::SectorMap => {
                Self::SectorMap(read_field(value, "props")?, read_field(value, "snapshot")?)
            }
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        let obj = owned.get().raw();
        let (component, props, snapshot) = match self {
            Self::MetricCompare(p, s) => (
                FinanceComponent::MetricCompare,
                p.to_js(host)?,
                s.to_js(host)?,
            ),
            Self::StatementChart(p, s) => (
                FinanceComponent::StatementChart,
                p.to_js(host)?,
                s.to_js(host)?,
            ),
            Self::PriceChart(p, s) => {
                (FinanceComponent::PriceChart, p.to_js(host)?, s.to_js(host)?)
            }
            Self::PriceTrend(p, s) => {
                (FinanceComponent::PriceTrend, p.to_js(host)?, s.to_js(host)?)
            }
            Self::RelativeTrend(p, s) => (
                FinanceComponent::RelativeTrend,
                p.to_js(host)?,
                s.to_js(host)?,
            ),
            Self::FinancialTrend(p, s) => (
                FinanceComponent::FinancialTrend,
                p.to_js(host)?,
                s.to_js(host)?,
            ),
            Self::Shareholding(p, s) => (
                FinanceComponent::Shareholding,
                p.to_js(host)?,
                s.to_js(host)?,
            ),
            Self::PeerComparison(p, s) => (
                FinanceComponent::PeerComparison,
                p.to_js(host)?,
                s.to_js(host)?,
            ),
            Self::MetricTable(p, s) => (
                FinanceComponent::MetricTable,
                p.to_js(host)?,
                s.to_js(host)?,
            ),
            Self::EventTimeline(p, s) => (
                FinanceComponent::EventTimeline,
                p.to_js(host)?,
                s.to_js(host)?,
            ),
            Self::ChangeList(p, s) => {
                (FinanceComponent::ChangeList, p.to_js(host)?, s.to_js(host)?)
            }
            Self::KpiStrip(p, s) => (FinanceComponent::KpiStrip, p.to_js(host)?, s.to_js(host)?),
            Self::ValuationSensitivity(p, s) => (
                FinanceComponent::ValuationSensitivity,
                p.to_js(host)?,
                s.to_js(host)?,
            ),
            Self::FigureChip(p, s) => {
                (FinanceComponent::FigureChip, p.to_js(host)?, s.to_js(host)?)
            }
            Self::SecuritySummary(p, s) => (
                FinanceComponent::SecuritySummary,
                p.to_js(host)?,
                s.to_js(host)?,
            ),
            Self::StatementSankey(p, s) => (
                FinanceComponent::StatementSankey,
                p.to_js(host)?,
                s.to_js(host)?,
            ),
            Self::SectorMap(p, s) => (FinanceComponent::SectorMap, p.to_js(host)?, s.to_js(host)?),
        };
        host.set_field(obj, "component", host.new_string(component.js_name())?)?;
        host.set_field(obj, "props", props.into_raw())?;
        host.set_field(obj, "snapshot", snapshot.into_raw())?;
        Ok(owned)
    }
}

impl nsh_core::element::Ret for &'static FinanceLabels {
    fn ts_type(types: &mut TsTypes) -> String {
        let columns = types.declare("ColumnLabels", |_| {
            "export interface ColumnLabels {\n  date: string;\n  open: string;\n  high: string;\n  low: string;\n  close: string;\n  volume: string;\n  metric: string;\n  previous: string;\n  change: string;\n  periodEnd: string;\n  revenue: string;\n  parentNetIncome: string;\n  holder: string;\n  heldPercent: string;\n  heldShares: string;\n  company: string;\n  type: string;\n  event: string;\n  terms: string;\n  code: string;\n  name: string;\n  note: string;\n  item: string;\n  value: string;\n  versus: string;\n}".to_owned()
        });
        let indicators = types.declare("IndicatorLabels", |_| {
            "export interface IndicatorLabels {\n  menu: string;\n  main: string;\n  pane: string;\n  none: string;\n  ma: string;\n  ema: string;\n  boll: string;\n  macd: string;\n  rsi: string;\n  kdj: string;\n}".to_owned()
        });
        types.declare("FinanceLabels", |types| {
            let component = <FinanceComponent as JsValue>::ts_type(types);
            let report = <ReportKind as JsValue>::ts_type(types);
            let period = <PeriodType as JsValue>::ts_type(types);
            let event = <EventType as JsValue>::ts_type(types);
            format!(
                "export interface FinanceLabels {{\n  days: string;\n  points: string;\n  components: Record<{component}, string>;\n  reports: Record<{report}, string>;\n  periods: Record<{period}, string>;\n  events: Record<{event}, string>;\n  columns: {columns};\n  indicators: {indicators};\n  benchmark: string;\n  subject: string;\n  totalHolders: string;\n  freeFloat: string;\n  issuedShares: string;\n  otherHolders: string;\n  summary: string;\n  outOfRange: string;\n  baseCase: string;\n}}"
            )
        })
    }

    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let ComponentLabels {
            metric_compare,
            statement_chart,
            price_chart,
            price_trend,
            relative_trend,
            financial_trend,
            shareholding,
            peer_comparison,
            metric_table,
            event_timeline,
            change_list,
            kpi_strip,
            valuation_sensitivity,
            figure_chip,
            security_summary,
            statement_sankey,
            sector_map,
        } = self.components;
        let components = string_object(
            host,
            &[
                (FinanceComponent::MetricCompare.js_name(), metric_compare),
                (FinanceComponent::StatementChart.js_name(), statement_chart),
                (FinanceComponent::PriceChart.js_name(), price_chart),
                (FinanceComponent::PriceTrend.js_name(), price_trend),
                (FinanceComponent::RelativeTrend.js_name(), relative_trend),
                (FinanceComponent::FinancialTrend.js_name(), financial_trend),
                (FinanceComponent::Shareholding.js_name(), shareholding),
                (FinanceComponent::PeerComparison.js_name(), peer_comparison),
                (FinanceComponent::MetricTable.js_name(), metric_table),
                (FinanceComponent::EventTimeline.js_name(), event_timeline),
                (FinanceComponent::ChangeList.js_name(), change_list),
                (FinanceComponent::KpiStrip.js_name(), kpi_strip),
                (
                    FinanceComponent::ValuationSensitivity.js_name(),
                    valuation_sensitivity,
                ),
                (FinanceComponent::FigureChip.js_name(), figure_chip),
                (
                    FinanceComponent::SecuritySummary.js_name(),
                    security_summary,
                ),
                (
                    FinanceComponent::StatementSankey.js_name(),
                    statement_sankey,
                ),
                (FinanceComponent::SectorMap.js_name(), sector_map),
            ],
        )?;

        let ReportLabels {
            income_statement,
            balance_sheet,
            cash_flow,
            ratios,
        } = self.reports;
        let reports = string_object(
            host,
            &[
                (ReportKind::IncomeStatement.js_name(), income_statement),
                (ReportKind::BalanceSheet.js_name(), balance_sheet),
                (ReportKind::CashFlow.js_name(), cash_flow),
                (ReportKind::Ratios.js_name(), ratios),
            ],
        )?;

        let PeriodLabels {
            fy,
            h1,
            q1,
            q2,
            q3,
            q4,
            nine_months,
            ttm,
        } = self.periods;
        let periods = string_object(
            host,
            &[
                (PeriodType::Fy.js_name(), fy),
                (PeriodType::H1.js_name(), h1),
                (PeriodType::Q1.js_name(), q1),
                (PeriodType::Q2.js_name(), q2),
                (PeriodType::Q3.js_name(), q3),
                (PeriodType::Q4.js_name(), q4),
                (PeriodType::NineMonths.js_name(), nine_months),
                (PeriodType::Ttm.js_name(), ttm),
            ],
        )?;

        let EventLabels {
            dividend,
            buyback,
            split,
            consolidation,
            bonus,
            rights,
            placing,
            earnings,
            insider,
            ipo,
            lockup,
            announcement,
            other,
        } = self.events;
        let events = string_object(
            host,
            &[
                (EventType::Dividend.js_name(), dividend),
                (EventType::Buyback.js_name(), buyback),
                (EventType::Split.js_name(), split),
                (EventType::Consolidation.js_name(), consolidation),
                (EventType::Bonus.js_name(), bonus),
                (EventType::Rights.js_name(), rights),
                (EventType::Placing.js_name(), placing),
                (EventType::Earnings.js_name(), earnings),
                (EventType::Insider.js_name(), insider),
                (EventType::Ipo.js_name(), ipo),
                (EventType::Lockup.js_name(), lockup),
                (EventType::Announcement.js_name(), announcement),
                (EventType::Other.js_name(), other),
            ],
        )?;

        let ColumnLabels {
            date,
            open,
            high,
            low,
            close,
            volume,
            metric,
            previous,
            change,
            period_end,
            revenue,
            parent_net_income,
            holder,
            held_percent,
            held_shares,
            company,
            r#type,
            event,
            terms,
            code,
            name,
            note,
            item,
            value,
            versus,
        } = self.columns;
        let columns = string_object(
            host,
            &[
                ("date", date),
                ("open", open),
                ("high", high),
                ("low", low),
                ("close", close),
                ("volume", volume),
                ("metric", metric),
                ("previous", previous),
                ("change", change),
                ("periodEnd", period_end),
                ("revenue", revenue),
                ("parentNetIncome", parent_net_income),
                ("holder", holder),
                ("heldPercent", held_percent),
                ("heldShares", held_shares),
                ("company", company),
                ("type", r#type),
                ("event", event),
                ("terms", terms),
                ("code", code),
                ("name", name),
                ("note", note),
                ("item", item),
                ("value", value),
                ("versus", versus),
            ],
        )?;

        let IndicatorLabels {
            menu,
            main,
            pane,
            none,
            ma,
            ema,
            boll,
            macd,
            rsi,
            kdj,
        } = self.indicators;
        let indicators = string_object(
            host,
            &[
                ("menu", menu),
                ("main", main),
                ("pane", pane),
                ("none", none),
                ("ma", ma),
                ("ema", ema),
                ("boll", boll),
                ("macd", macd),
                ("rsi", rsi),
                ("kdj", kdj),
            ],
        )?;

        let owned = string_object(
            host,
            &[
                ("days", self.format.days),
                ("points", self.format.points),
                ("benchmark", self.benchmark),
                ("subject", self.subject),
                ("totalHolders", self.total_holders),
                ("freeFloat", self.free_float),
                ("issuedShares", self.issued_shares),
                ("otherHolders", self.other_holders),
                ("summary", self.summary),
                ("outOfRange", self.out_of_range),
                ("baseCase", self.base_case),
            ],
        )?;
        let obj = owned.get().raw();
        host.set_field(obj, "components", components.into_raw())?;
        host.set_field(obj, "reports", reports.into_raw())?;
        host.set_field(obj, "periods", periods.into_raw())?;
        host.set_field(obj, "events", events.into_raw())?;
        host.set_field(obj, "columns", columns.into_raw())?;
        host.set_field(obj, "indicators", indicators.into_raw())?;
        Ok(owned)
    }
}

impl nsh_core::element::Ret for PaletteColors {
    fn ts_type(types: &mut TsTypes) -> String {
        let token = types.declare("ChartToken", |_| {
            let names: Vec<String> = CHART_TOKENS.iter().map(|t| format!("\"{t}\"")).collect();
            format!("export type ChartToken = {};", names.join(" | "))
        });
        types.declare("ChartPaletteTokens", |_| {
            format!(
                "export interface ChartPaletteTokens {{\n  light: Record<{token}, string>;\n  dark: Record<{token}, string>;\n}}"
            )
        })
    }

    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let map = |colors: [&str; 7]| {
            let entries: Vec<(&str, &str)> = CHART_TOKENS.into_iter().zip(colors).collect();
            string_object(host, &entries)
        };
        let light = map(self.light)?;
        let dark = map(self.dark)?;
        let owned = JsOwned::new(host, host.new_object()?);
        let obj = owned.get().raw();
        host.set_field(obj, "light", light.into_raw())?;
        host.set_field(obj, "dark", dark.into_raw())?;
        Ok(owned)
    }
}

/// Formatter, data and label helpers exported as flat functions from `fin-ui`.
#[module]
#[derive(Debug)]
pub struct FinanceExports;

#[module(flat)]
impl FinanceExports {
    /// Formats a figure for display in `locale`.
    pub fn format_figure(figure: Figure, locale: Locale) -> String {
        format::format_figure(figure, locale.format())
    }

    /// Formats the difference `current - previous` of two figures of the same measure.
    pub fn format_difference(comparison: Comparison, locale: Locale) -> Delta {
        format::format_difference(comparison, locale.format())
    }

    /// Formats a relative change already expressed as a percentage.
    pub fn format_percent_change(value: Option<f64>) -> Delta {
        format::format_percent_change(value)
    }

    /// Formats a precomputed change value according to `unit`.
    pub fn format_change(
        measure: Measure,
        value: FigureValue,
        unit: ChangeKind,
        locale: Locale,
    ) -> Delta {
        format::format_change(measure, value.0, unit.into(), locale.format())
    }

    /// Returns a figure's unscaled numeric value as exported to CSV, or `null` when missing.
    pub fn figure_value(figure: Figure) -> Option<f64> {
        format::figure_value(figure)
    }

    /// Builds a figure from a metric's declared kind, optional unit, and value.
    pub fn metric_figure(
        metric: MetricKindInput,
        unit: Option<Unit>,
        value: Option<f64>,
    ) -> Result<Figure, JsError> {
        if metric.kind == MetricKind::Amount && unit.is_none() {
            return Err(JsError::Type("amount metric requires a unit".into()));
        }
        Ok(data::metric_figure(metric.kind, unit, value))
    }

    /// Formats a per-share price, keeping all its digits.
    pub fn price_text(value: FigureValue, locale: Locale) -> String {
        data::price_text(value.0, locale)
    }

    /// Formats an amount in ones of its currency.
    pub fn currency_text(value: FigureValue, locale: Locale) -> String {
        data::currency_text(value.0, locale)
    }

    /// Formats a count shortened using the locale's scales.
    pub fn count_text(value: FigureValue, locale: Locale) -> String {
        data::count_text(value.0, locale)
    }

    /// Formats a percentage figure.
    pub fn percent_text(value: FigureValue, locale: Locale) -> String {
        data::percent_text(value.0, locale)
    }

    /// Formats a fiscal period label followed by its ISO end date.
    pub fn period_text(period: PeriodInput, locale: Locale) -> String {
        data::period_text(&period.0, locale)
    }

    /// Rebases the level at `index` to a percentage change from the first level.
    pub fn rebased(values: Vec<Option<f64>>, index: usize) -> RebasedChange {
        data::rebased(&values, index)
    }

    /// Formats a relative change rounded to four significant digits.
    pub fn relative_change(values: Vec<Option<f64>>, index: usize, locale: Locale) -> Delta {
        data::relative_change(&values, index, locale)
    }

    /// Builds the Data tables for a finance widget item.
    pub fn finance_tables(item: OwnedFinanceItem, locale: Locale) -> Vec<DataTableModel> {
        data::finance_tables(item.as_item(), locale)
    }

    /// Counts the null figures that contribute to a finance item's degraded state.
    pub fn finance_missing_values(item: OwnedFinanceItem) -> usize {
        data::finance_missing_values(item.as_item())
    }

    /// A security's name in `locale`, as a security summary and its frame write it: zh-HK reads the Traditional
    /// Chinese name.
    pub fn security_name(names: SecurityNames, locale: Locale) -> String {
        data::security_name(&names, locale).to_owned()
    }

    /// Returns the localized finance labels for `locale`.
    pub fn finance_labels(locale: Locale) -> &'static FinanceLabels {
        labels::labels(locale)
    }

    /// Formats `label` qualified by `qualifier` in `locale` (e.g. `"Revenue (HKD)"` / `"营业收入（HKD）"`).
    pub fn qualified_label(label: SharedString, qualifier: SharedString, locale: Locale) -> String {
        (labels::labels(locale).qualified)(&label, &qualifier)
    }

    /// The data colors of a built-in chart palette as a token map, `{ light, dark }`, to merge into the app's theme
    /// for `setTheme`.
    pub fn chart_palette(name: ChartPaletteName) -> PaletteColors {
        name.colors()
    }

    /// Draws an item's view as a self-contained SVG document, for print and any surface that does not run NSH: the
    /// eight charts, the seven cards (`kpi_strip`, `metric_compare`, `shareholding`, `change_list`, `event_timeline`,
    /// `valuation_sensitivity`, `security_summary`) and `figure_chip`. Throws for `metric_table` (its projection is its
    /// `financeTables`), an out-of-range width or a snapshot the view cannot draw.
    pub fn render_chart_svg(
        item: OwnedFinanceItem,
        options: ChartSvgOptionsInput,
    ) -> Result<String, JsError> {
        print::render_chart_svg(item.as_item(), &options.into_options()?)
            .map_err(|error| JsError::Type(error.to_string()))
    }

    /// Draws a web-sourced view as a self-contained SVG document with its mark, sites, dates and numbered pages. Throws
    /// where `renderChartSvg` does, for a metric table (print its `webSourcedTables`), and for a snapshot with a
    /// figure that has no page wording or quote.
    pub fn render_web_sourced_svg(
        snapshot: WebSourcedSnapshot,
        options: ChartSvgOptionsInput,
    ) -> Result<String, JsError> {
        print::render_web_sourced_svg(&snapshot, &options.into_options()?)
            .map_err(|error| JsError::Type(error.to_string()))
    }

    /// Builds the Data tables of a web-sourced view: the view's own, then the status, page wording, quote, address and
    /// dates of each figure, then the numbered pages. Throws for a snapshot `renderWebSourcedSvg` cannot draw.
    pub fn web_sourced_tables(
        snapshot: WebSourcedSnapshot,
        props: FinanceProps,
        locale: Locale,
    ) -> Result<Vec<DataTableModel>, JsError> {
        data::web_sourced_tables(&snapshot, &props, locale).map_err(JsError::Type)
    }

    /// A K-line workbench's chart as a self-contained SVG document: the screenshot. It draws the `data` rows the chart
    /// draws, with the workbench's `settings` (chart type, price scale, volume, the high and low labels, indicators)
    /// and its `drawings`, over the sessions `view` names: by default every bar that fits, newest last. Hand it
    /// `onRangeChange`'s dates to picture what the reader sees. The app saves the SVG, or turns it into a PNG where it
    /// needs one. An agent can call it to show what it drew.
    ///
    /// # Errors
    ///
    /// No bars, no bar between `from` and `to`, a width or height out of range, or a palette whose `chart` does not
    /// hold exactly five colors.
    pub fn render_k_line_svg(
        data: Rows,
        settings: KLineSettings,
        drawings: Vec<KLineDrawing>,
        view: KLineSvgView,
        options: ChartSvgOptionsInput,
    ) -> Result<String, JsError> {
        let bars = bars_of(&data);
        let drawings: Vec<_> = drawings.iter().map(KLineDrawing::core).collect();
        let picture = print::KLinePicture {
            settings: &settings,
            drawings: &drawings,
            session: view.session.unwrap_or_default(),
            from: view.from.as_deref(),
            to: view.to.as_deref(),
            height: view.height.unwrap_or(print::DEFAULT_KLINE_HEIGHT),
        };
        print::render_kline_svg(&bars, &picture, &options.into_options()?)
            .map_err(|error| JsError::Type(error.to_string()))
    }

    /// Applies an indicator command to a K-line chart's `indicators` list over its `data` rows, the same rows the
    /// chart draws. The result holds the new list to hand back to the chart, and for `compute` the values. A command
    /// that fails does not throw: `ok` is false, `error` says why and `indicators` is the list unchanged. This is the
    /// call an agent's indicator tool makes; `kLineCommandSchema` is that tool's input schema.
    pub fn apply_k_line_command(
        indicators: Vec<KLineIndicatorSpec>,
        command: KLineCommandArg,
        data: Rows,
    ) -> KLineCommandResult {
        apply_kline_command(&indicators, command.0, &data)
    }

    /// The JSON schema of `applyKLineCommand`'s command object, for an agent's tool definition: the operations, the
    /// indicator names and each indicator's parameters with their ranges and defaults.
    pub fn k_line_command_schema() -> String {
        kline_command::command_schema()
    }

    /// Applies a drawing command to a K-line chart's `drawings` list over its `data` rows, the same rows the chart
    /// draws, and marks what it adds as an agent's. The result holds the new list to hand back to the chart, the new
    /// drawing's id for `add`, and every drawing's readings for `list`. A command that fails does not throw: `ok` is
    /// false, `error` says why and `drawings` is the list unchanged. This is the call an agent's drawing tool makes;
    /// `kLineDrawingCommandSchema` is that tool's input schema.
    pub fn apply_k_line_drawing_command(
        drawings: Vec<KLineDrawing>,
        command: KLineDrawingCommandArg,
        data: Rows,
    ) -> KLineDrawingCommandResult {
        apply_kline_drawing_command(&drawings, command.0, &data)
    }

    /// The JSON schema of `applyKLineDrawingCommand`'s command object, for an agent's tool definition: the
    /// operations, the drawing kinds with the points each takes, and the fields.
    pub fn k_line_drawing_command_schema() -> String {
        kline_drawing::command_schema()
    }

    /// Applies a view command to a K-line workbench's `settings`, with the bar `periods` the app offers: the chart
    /// type, the price scale, the volume pane, the high and low labels, the period, or a reset to the defaults. The result holds the new
    /// settings to keep and hand to the chart, and for `get` the periods. A command that fails does not throw: `ok`
    /// is false, `error` says why and `settings` is unchanged. This is the call an agent's view tool makes;
    /// `kLineViewCommandSchema` is that tool's input schema. The indicators inside `settings` change through
    /// `applyKLineCommand`.
    pub fn apply_k_line_view_command(
        settings: KLineSettings,
        command: KLineViewCommandArg,
        periods: Vec<String>,
    ) -> KLineViewCommandResult {
        kline_view::apply_view_command(&settings, command.0, &periods)
    }

    /// The JSON schema of `applyKLineViewCommand`'s command object, for an agent's tool definition.
    pub fn k_line_view_command_schema() -> String {
        crate::core::kline::view::command_schema()
    }

    /// Reads saved K-line workbench settings back, such as from local storage, given the `periods` the app offers
    /// now. Each field is checked on its own: a missing one takes its default, and one the chart no longer accepts
    /// (an unknown chart type, a period no longer offered, an indicator with bad parameters) takes its default and is
    /// listed in `dropped`, so a stale field never loses the rest. Anything that is not an object gives the defaults.
    pub fn restore_k_line_settings(
        saved: JsonValue,
        periods: Vec<String>,
    ) -> KLineSettingsRestored {
        kline_view::restore_settings(&saved, &periods)
    }
}

/// A command to `applyKLineCommand`: change the indicators a K-line chart shows, or read their values.
#[derive(Debug, Clone, PartialEq, JsObject)]
#[prop(tag = "op", exact)]
pub enum KLineCommand {
    /// Changes nothing; the result carries the catalog of every indicator.
    List,
    /// Shows `name`; fails if it already shows.
    Add {
        /// Which indicator.
        name: KLineStudy,
        /// Its parameters; the defaults when left out or empty.
        #[prop(skip_none)]
        params: Option<Vec<f64>>,
    },
    /// Changes the parameters of `name`, which must show.
    Update {
        /// Which indicator.
        name: KLineStudy,
        /// The new parameters; the defaults when left out or empty.
        #[prop(skip_none)]
        params: Option<Vec<f64>>,
    },
    /// Stops showing `name`.
    Remove {
        /// Which indicator.
        name: KLineStudy,
    },
    /// Stops showing every indicator.
    Clear,
    /// Computes `name` over the rows without changing what shows.
    Compute {
        /// Which indicator.
        name: KLineStudy,
        /// Its parameters; those it shows with, or the defaults, when left out.
        #[prop(skip_none)]
        params: Option<Vec<f64>>,
        /// How many of the latest bars to return values for; all of them when left out.
        #[prop(skip_none)]
        last: Option<f64>,
    },
}

impl KLineCommand {
    fn into_core(self) -> Result<Command, kline_command::CommandError> {
        let params = |p: Option<Vec<f64>>| p.unwrap_or_default();
        Ok(match self {
            Self::List => Command::List,
            Self::Clear => Command::Clear,
            Self::Add { name, params: p } => Command::Add {
                name: name.name(),
                params: params(p),
            },
            Self::Update { name, params: p } => Command::Update {
                name: name.name(),
                params: params(p),
            },
            Self::Remove { name } => Command::Remove { name: name.name() },
            Self::Compute {
                name,
                params: p,
                last,
            } => Command::Compute {
                name: name.name(),
                params: p,
                last: match last {
                    None => None,
                    Some(n) if n.is_finite() && n >= 1.0 && n.fract() == 0.0 => Some(n as usize),
                    Some(n) => {
                        return Err(kline_command::CommandError::new(
                            ErrorCode::BadCommand,
                            format!("`last` must be a whole number of at least 1, got {n}"),
                        ));
                    }
                },
            },
        })
    }
}

/// `applyKLineCommand`'s command as given: a command object that does not parse becomes a `badCommand` result
/// rather than a thrown error, so that an agent reads what it got wrong.
#[derive(Debug, Clone, PartialEq)]
pub struct KLineCommandArg(Result<KLineCommand, String>);

impl JsValue for KLineCommandArg {
    fn ts_type(types: &mut TsTypes) -> String {
        KLineCommand::ts_type(types)
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self(KLineCommand::from_js(value).map_err(|error| error.0)))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match &self.0 {
            Ok(command) => command.to_js(host),
            Err(error) => Err(PropError(error.clone())),
        }
    }
}

/// Why a K-line command failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KLineCommandErrorCode {
    /// The command object is not one the chart knows, names an indicator the chart does not know, or is missing a
    /// field.
    #[default]
    BadCommand,
    /// A parameter is missing, out of range, not a whole number, or there are too many.
    BadParams,
    /// The indicator already shows; update it instead.
    AlreadyShown,
    /// The indicator does not show.
    NotShown,
    /// There are no bars to compute over.
    NoBars,
    /// The indicator reads volume and no bar has any.
    NoVolume,
}

impl From<ErrorCode> for KLineCommandErrorCode {
    fn from(code: ErrorCode) -> Self {
        match code {
            ErrorCode::BadCommand => Self::BadCommand,
            ErrorCode::BadParams => Self::BadParams,
            ErrorCode::AlreadyShown => Self::AlreadyShown,
            ErrorCode::NotShown => Self::NotShown,
            ErrorCode::NoBars => Self::NoBars,
            ErrorCode::NoVolume => Self::NoVolume,
        }
    }
}

/// A failed K-line command.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct KLineCommandError {
    /// Why it failed.
    pub code: KLineCommandErrorCode,
    /// What went wrong, for a person or a model to read.
    pub message: String,
}

/// Where an indicator draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KLineStudyPane {
    /// Over the candles.
    #[default]
    Main,
    /// Over the volume bars.
    Volume,
    /// In a pane of its own under the price.
    Sub,
}

/// One parameter an indicator takes.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct KLineStudyParam {
    /// What it is, such as `period` or `multiplier`.
    pub name: String,
    /// The smallest value accepted.
    pub min: f64,
    /// The largest value accepted.
    pub max: f64,
    /// Whether it must be a whole number.
    pub integer: bool,
}

/// What an indicator is and which parameters it takes, from `applyKLineCommand`'s `list`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct KLineStudyInfo {
    /// The indicator.
    pub name: KLineStudy,
    /// What it shows, in a few words.
    pub title: String,
    /// Where it draws.
    pub pane: KLineStudyPane,
    /// Its parameters. With `repeats`, the one entry describes each period of the list.
    pub params: Vec<KLineStudyParam>,
    /// Whether the parameters are a list of periods, one line each.
    pub repeats: bool,
    /// The parameters it takes when given none.
    pub defaults: Vec<f64>,
    /// Whether it reads volume.
    pub needs_volume: bool,
}

/// One computed line of an indicator.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct KLineStudyLine {
    /// Its name as the legend writes it: `MA5`, `UP`, `DIF`, `K`, `VOL MA5`.
    pub label: String,
    /// One value per date of the result's `dates`; `null` while the indicator warms up.
    pub values: Vec<Option<f64>>,
}

/// What `applyKLineCommand` gives back.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct KLineCommandResult {
    /// Whether the command applied.
    pub ok: bool,
    /// The chart's indicator list after the command, each indicator once with its parameters filled in; unchanged
    /// when the command failed.
    pub indicators: Vec<KLineIndicatorSpec>,
    /// Every indicator the chart knows, for `list`.
    #[prop(skip_none)]
    pub catalog: Option<Vec<KLineStudyInfo>>,
    /// The computed lines, for `compute`.
    #[prop(skip_none)]
    pub lines: Option<Vec<KLineStudyLine>>,
    /// The dates the lines' values belong to, for `compute`.
    #[prop(skip_none)]
    pub dates: Option<Vec<String>>,
    /// Why the command failed.
    #[prop(skip_none)]
    pub error: Option<KLineCommandError>,
}

fn apply_kline_command(
    indicators: &[KLineIndicatorSpec],
    command: Result<KLineCommand, String>,
    data: &Rows,
) -> KLineCommandResult {
    let studies: Vec<kline_command::Study> = indicators
        .iter()
        .map(|spec| {
            kline_command::Study::new(spec.name.name(), spec.params.clone().unwrap_or_default())
        })
        .collect();
    let specs = |studies: &[kline_command::Study]| {
        studies
            .iter()
            .map(|s| KLineIndicatorSpec {
                name: KLineStudy::of(s.name),
                params: Some(s.params.clone()),
            })
            .collect()
    };
    let fail = |error: kline_command::CommandError| KLineCommandResult {
        ok: false,
        indicators: indicators.to_vec(),
        error: Some(KLineCommandError {
            code: error.code.into(),
            message: error.message,
        }),
        ..KLineCommandResult::default()
    };
    let command = match command {
        Ok(command) => command,
        Err(message) => {
            return fail(kline_command::CommandError::new(
                ErrorCode::BadCommand,
                format!("{message}. See kLineCommandSchema()"),
            ));
        }
    };
    let listing = matches!(command, KLineCommand::List);
    let computing = matches!(command, KLineCommand::Compute { .. });
    let command = match command.into_core() {
        Ok(command) => command,
        Err(error) => return fail(error),
    };
    // Only `compute` reads the rows.
    let bars = if computing { bars_of(data) } else { Vec::new() };
    let applied = match kline_command::apply(&studies, &command, &bars) {
        Ok(applied) => applied,
        Err(error) => return fail(error),
    };
    KLineCommandResult {
        ok: true,
        indicators: specs(&applied.studies),
        catalog: listing.then(|| {
            kline_command::catalog()
                .into_iter()
                .map(|info| KLineStudyInfo {
                    name: KLineStudy::of(info.name),
                    title: info.title.to_owned(),
                    pane: match info.pane {
                        StudyPane::Main => KLineStudyPane::Main,
                        StudyPane::Volume => KLineStudyPane::Volume,
                        StudyPane::Sub => KLineStudyPane::Sub,
                    },
                    params: info
                        .params
                        .iter()
                        .map(|p| KLineStudyParam {
                            name: p.name.to_owned(),
                            min: p.min,
                            max: p.max,
                            integer: p.integer,
                        })
                        .collect(),
                    repeats: info.repeats,
                    defaults: info.defaults().to_vec(),
                    needs_volume: info.needs_volume,
                })
                .collect()
        }),
        lines: computing.then(|| {
            applied
                .lines
                .into_iter()
                .map(|l| KLineStudyLine {
                    label: l.label,
                    values: l.values,
                })
                .collect()
        }),
        dates: computing.then(|| {
            bars[applied.from..]
                .iter()
                .map(|b| b.date.clone())
                .collect()
        }),
        error: None,
    }
}

/// Colors of a print chart; each one left out keeps the light gallery default.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ChartPaletteInput {
    /// Fill behind the chart; transparent when left out.
    #[prop(skip_none)]
    pub background: Option<SharedString>,
    /// Primary text.
    #[prop(skip_none)]
    pub foreground: Option<SharedString>,
    /// Secondary text, ticks and the zero line.
    #[prop(skip_none)]
    pub muted_foreground: Option<SharedString>,
    /// Grid lines and the rules between a list's rows.
    #[prop(skip_none)]
    pub border: Option<SharedString>,
    /// The `muted` token: a card's tiles, a bar's empty track and the boxed base case.
    #[prop(skip_none)]
    pub muted: Option<SharedString>,
    /// The five series colors `chart-1` to `chart-5`.
    #[prop(skip_none)]
    pub chart: Option<Vec<SharedString>>,
    /// The `price-up` token.
    #[prop(skip_none)]
    pub price_up: Option<SharedString>,
    /// The `price-down` token.
    #[prop(skip_none)]
    pub price_down: Option<SharedString>,
    /// The `heat-low` token.
    #[prop(skip_none)]
    pub heat_low: Option<SharedString>,
    /// The `heat-high` token.
    #[prop(skip_none)]
    pub heat_high: Option<SharedString>,
}

/// How `renderChartSvg` draws.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ChartSvgOptionsInput {
    /// The language of the figures and chrome.
    pub locale: Locale,
    /// Width in CSS pixels (240 to 4096, 712 by default); the height follows from the chart.
    #[prop(skip_none)]
    pub width: Option<f64>,
    /// Which color a rise takes; the locale's by default.
    #[prop(skip_none)]
    pub convention: Option<PriceConvention>,
    /// Colors; the light gallery theme by default.
    #[prop(skip_none)]
    pub palette: Option<ChartPaletteInput>,
    /// The CSS font family of all text.
    #[prop(skip_none)]
    pub font_family: Option<SharedString>,
    /// What screen readers say of the chart; the component's localized name by default.
    #[prop(skip_none)]
    pub label: Option<SharedString>,
}

/// Which sessions `renderKLineSvg` pictures, and how tall.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct KLineSvgView {
    /// How the bars are keyed in time, as the chart's `session`; trading days by default.
    #[prop(skip_none)]
    pub session: Option<KLineSession>,
    /// The first session shown: the first bar on or after this date. The oldest bar that fits by default.
    #[prop(skip_none)]
    pub from: Option<SharedString>,
    /// The last session shown: the last bar on or before this date. The newest bar by default.
    #[prop(skip_none)]
    pub to: Option<SharedString>,
    /// The chart's height in CSS pixels, without the legend above it (160 to 4096, 420 by default).
    #[prop(skip_none)]
    pub height: Option<f64>,
}

impl ChartSvgOptionsInput {
    /// The renderer's options, the defaults filling what is left out.
    ///
    /// # Errors
    ///
    /// A palette whose `chart` does not hold exactly five colors.
    pub fn into_options(self) -> Result<ChartSvgOptions, JsError> {
        let mut options = ChartSvgOptions::new(self.locale);
        if let Some(width) = self.width {
            options.width = width;
        }
        options.convention = self.convention;
        if let Some(family) = self.font_family {
            options.font_family = family.to_string();
        }
        options.label = self.label.map(|l| l.to_string());
        if let Some(p) = self.palette {
            let palette = &mut options.palette;
            let set = |slot: &mut String, value: Option<SharedString>| {
                if let Some(v) = value {
                    *slot = v.to_string();
                }
            };
            palette.background = p.background.map(|b| b.to_string());
            set(&mut palette.foreground, p.foreground);
            set(&mut palette.muted_foreground, p.muted_foreground);
            set(&mut palette.border, p.border);
            set(&mut palette.muted, p.muted);
            set(&mut palette.price_up, p.price_up);
            set(&mut palette.price_down, p.price_down);
            set(&mut palette.heat_low, p.heat_low);
            set(&mut palette.heat_high, p.heat_high);
            if let Some(chart) = p.chart {
                let chart: [SharedString; 5] =
                    chart.try_into().map_err(|c: Vec<SharedString>| {
                        JsError::Type(format!("palette.chart needs 5 colors, got {}", c.len()))
                    })?;
                palette.chart = chart.map(|c| c.to_string());
            }
        }
        Ok(options)
    }
}

/// A point of a drawing command: a bar's `date` and a price. A horizontal line needs only the price and a vertical
/// line only the date.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct KLineDrawingPointInput {
    /// The bar's date, exactly as `data` writes it.
    #[prop(skip_none)]
    pub date: Option<String>,
    /// The price.
    #[prop(skip_none)]
    pub price: Option<f64>,
}

impl KLineDrawingPointInput {
    fn core(self) -> kline_drawing::PointInput {
        kline_drawing::PointInput {
            date: self.date,
            price: self.price,
        }
    }
}

/// A command to `applyKLineDrawingCommand`: change the drawings on a K-line chart's price pane, or read them.
#[derive(Debug, Clone, PartialEq, JsObject)]
#[prop(tag = "op", exact)]
pub enum KLineDrawingCommand {
    /// Changes nothing; the result carries every drawing's readings and the kinds.
    List,
    /// Draws `kind` at `points`; the result carries the new drawing's id.
    Add {
        /// What to draw.
        kind: KLineDrawingKind,
        /// Its points.
        points: Vec<KLineDrawingPointInput>,
        /// A note's text, or a label by the drawing's first point.
        #[prop(skip_none)]
        text: Option<String>,
        /// Its color: an index into the chart's `drawingClasses` (default 0).
        #[prop(skip_none)]
        color: Option<f64>,
    },
    /// Changes drawing `id`: each part given replaces the old one.
    Update {
        /// Which drawing.
        id: String,
        /// New points.
        #[prop(skip_none)]
        points: Option<Vec<KLineDrawingPointInput>>,
        /// New text; an empty string removes the label.
        #[prop(skip_none)]
        text: Option<String>,
        /// New color.
        #[prop(skip_none)]
        color: Option<f64>,
        /// Locks or unlocks it; a locked drawing changes only in the update that unlocks it.
        #[prop(skip_none)]
        locked: Option<bool>,
    },
    /// Removes drawing `id`, which must not be locked.
    Remove {
        /// Which drawing.
        id: String,
    },
    /// Removes every unlocked drawing, or only those `source` made.
    Clear {
        /// Whose drawings; every one when left out.
        #[prop(skip_none)]
        source: Option<KLineDrawingSource>,
    },
}

impl KLineDrawingCommand {
    fn into_core(self) -> Result<kline_drawing::DrawingCommand, kline_drawing::DrawingError> {
        let color = |c: Option<f64>| match c {
            None => Ok(None),
            Some(c) if c.is_finite() && c >= 0.0 && c.fract() == 0.0 => Ok(Some(c as usize)),
            Some(c) => Err(kline_drawing::DrawingError {
                code: DrawingErrorCode::BadColor,
                message: format!(
                    "`color` must be a whole number from 0 to {}, got {c}",
                    kline_drawing::COLOR_SLOTS - 1
                ),
            }),
        };
        let points = |p: Vec<KLineDrawingPointInput>| {
            p.into_iter()
                .map(KLineDrawingPointInput::core)
                .collect::<Vec<_>>()
        };
        Ok(match self {
            Self::List => kline_drawing::DrawingCommand::List,
            Self::Add {
                kind,
                points: p,
                text,
                color: c,
            } => kline_drawing::DrawingCommand::Add {
                kind: kind.core(),
                points: points(p),
                text,
                color: color(c)?,
            },
            Self::Update {
                id,
                points: p,
                text,
                color: c,
                locked,
            } => kline_drawing::DrawingCommand::Update {
                id,
                points: p.map(points),
                text,
                color: color(c)?,
                locked,
            },
            Self::Remove { id } => kline_drawing::DrawingCommand::Remove { id },
            Self::Clear { source } => kline_drawing::DrawingCommand::Clear {
                source: source.map(KLineDrawingSource::core),
            },
        })
    }
}

/// `applyKLineDrawingCommand`'s command as given: a command object that does not parse becomes a `badCommand`
/// result rather than a thrown error, so that an agent reads what it got wrong.
#[derive(Debug, Clone, PartialEq)]
pub struct KLineDrawingCommandArg(Result<KLineDrawingCommand, String>);

impl JsValue for KLineDrawingCommandArg {
    fn ts_type(types: &mut TsTypes) -> String {
        KLineDrawingCommand::ts_type(types)
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self(
            KLineDrawingCommand::from_js(value).map_err(|error| error.0),
        ))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match &self.0 {
            Ok(command) => command.to_js(host),
            Err(error) => Err(PropError(error.clone())),
        }
    }
}

/// Why a drawing command failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KLineDrawingErrorCode {
    /// The command object is not one the chart knows, names a kind the chart does not know, or is missing a field.
    #[default]
    BadCommand,
    /// The points are the wrong number for the kind, or one is missing its date or price.
    BadPoints,
    /// A point's date matches no bar.
    NoBar,
    /// There are no bars to place the drawing on.
    NoBars,
    /// No drawing has that id.
    NotFound,
    /// The drawing is locked.
    Locked,
    /// The text is empty or too long.
    BadText,
    /// The color is not one of the chart's drawing colors.
    BadColor,
    /// The chart already holds as many drawings as it can.
    TooMany,
}

impl From<DrawingErrorCode> for KLineDrawingErrorCode {
    fn from(code: DrawingErrorCode) -> Self {
        match code {
            DrawingErrorCode::BadCommand => Self::BadCommand,
            DrawingErrorCode::BadPoints => Self::BadPoints,
            DrawingErrorCode::NoBar => Self::NoBar,
            DrawingErrorCode::NoBars => Self::NoBars,
            DrawingErrorCode::NotFound => Self::NotFound,
            DrawingErrorCode::Locked => Self::Locked,
            DrawingErrorCode::BadText => Self::BadText,
            DrawingErrorCode::BadColor => Self::BadColor,
            DrawingErrorCode::TooMany => Self::TooMany,
        }
    }
}

/// A failed drawing command.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct KLineDrawingCommandError {
    /// Why it failed.
    pub code: KLineDrawingErrorCode,
    /// What went wrong, for a person or a model to read.
    pub message: String,
}

/// One value a drawing reads off the chart.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct KLineDrawingReading {
    /// What it is, such as `atLast`, `top`, `changePercent` or a Fibonacci level such as `0.618`.
    pub label: String,
    /// Its value.
    pub value: f64,
}

/// What one drawing reads off the chart, from `applyKLineDrawingCommand`'s `list`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct KLineDrawingReadings {
    /// Which drawing.
    pub id: String,
    /// Its values: where a line reaches the last bar, a box's top and bottom, a range's change, a level's price.
    pub values: Vec<KLineDrawingReading>,
}

/// A kind of drawing and the points it takes, from `applyKLineDrawingCommand`'s `list`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct KLineDrawingKindInfo {
    /// The kind.
    pub kind: KLineDrawingKind,
    /// What it draws, in a few words.
    pub title: String,
    /// How many points it takes.
    pub points: f64,
}

/// What `applyKLineDrawingCommand` gives back.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct KLineDrawingCommandResult {
    /// Whether the command applied.
    pub ok: bool,
    /// The chart's drawings after the command, with their points on their bars' dates; unchanged when the command
    /// failed.
    pub drawings: Vec<KLineDrawing>,
    /// The new drawing's id, for `add`.
    #[prop(skip_none)]
    pub id: Option<String>,
    /// Every drawing's readings, for `list`.
    #[prop(skip_none)]
    pub readings: Option<Vec<KLineDrawingReadings>>,
    /// Every kind of drawing, for `list`.
    #[prop(skip_none)]
    pub kinds: Option<Vec<KLineDrawingKindInfo>>,
    /// Why the command failed.
    #[prop(skip_none)]
    pub error: Option<KLineDrawingCommandError>,
}

fn apply_kline_drawing_command(
    drawings: &[KLineDrawing],
    command: Result<KLineDrawingCommand, String>,
    data: &Rows,
) -> KLineDrawingCommandResult {
    let fail = |error: kline_drawing::DrawingError| KLineDrawingCommandResult {
        ok: false,
        drawings: drawings.to_vec(),
        error: Some(KLineDrawingCommandError {
            code: error.code.into(),
            message: error.message,
        }),
        ..KLineDrawingCommandResult::default()
    };
    let command = match command {
        Ok(command) => command,
        Err(message) => {
            return fail(kline_drawing::DrawingError {
                code: DrawingErrorCode::BadCommand,
                message: format!("{message}. See kLineDrawingCommandSchema()"),
            });
        }
    };
    let listing = matches!(command, KLineDrawingCommand::List);
    let command = match command.into_core() {
        Ok(command) => command,
        Err(error) => return fail(error),
    };
    let bars = bars_of(data);
    // A continuous market's dates are UTC timestamps; a trading day's are plain dates.
    let session = if bars.iter().any(|b| b.date.contains('T')) {
        Session::Continuous
    } else {
        Session::TradingDay
    };
    let current: Vec<_> = drawings.iter().map(KLineDrawing::core).collect();
    let applied = match kline_drawing::apply(
        &current,
        command,
        &bars,
        session,
        kline_drawing::Source::Agent,
    ) {
        Ok(applied) => applied,
        Err(error) => return fail(error),
    };
    KLineDrawingCommandResult {
        ok: true,
        drawings: applied.drawings.iter().map(KLineDrawing::of).collect(),
        id: applied.id,
        readings: listing.then(|| {
            applied
                .readings
                .into_iter()
                .map(|r| KLineDrawingReadings {
                    id: r.id,
                    values: r
                        .values
                        .into_iter()
                        .map(|v| KLineDrawingReading {
                            label: v.label,
                            value: v.value,
                        })
                        .collect(),
                })
                .collect()
        }),
        kinds: listing.then(|| {
            kline_drawing::DrawingKind::ALL
                .into_iter()
                .map(|k| KLineDrawingKindInfo {
                    kind: KLineDrawingKind::of(k),
                    title: k.title().to_owned(),
                    points: k.points() as f64,
                })
                .collect()
        }),
        error: None,
    }
}
