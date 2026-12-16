use nsh_core::prelude::*;

/// A requested widget size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum WidgetSize {
    /// Small.
    Sm,
    /// Medium.
    #[default]
    Md,
    /// Large.
    Lg,
}

/// A requested widget layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum WidgetLayout {
    /// Compact.
    Compact,
    /// Full.
    #[default]
    Full,
}

/// Display options shared by finance cards.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FinanceProps {
    /// Card title.
    #[prop(skip_none)]
    pub title: Option<SharedString>,
    /// Requested size.
    #[prop(skip_none)]
    pub size: Option<WidgetSize>,
    /// Requested layout.
    #[prop(skip_none)]
    pub layout: Option<WidgetLayout>,
}

/// Display options for a metric comparison. The Host requires unique metric IDs.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct MetricCompareProps {
    /// Card title.
    #[prop(skip_none)]
    pub title: Option<SharedString>,
    /// Requested size.
    #[prop(skip_none)]
    pub size: Option<WidgetSize>,
    /// Requested layout.
    #[prop(skip_none)]
    pub layout: Option<WidgetLayout>,
    /// Selected metric IDs, in display order.
    pub metrics: Vec<SharedString>,
}

/// The overlay drawn over the candles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PriceOverlay {
    /// Moving averages over 5, 10, 20, and 60 bars.
    #[default]
    Ma,
    /// Exponential moving averages over 6, 12, and 20 bars.
    Ema,
    /// Bollinger bands with parameters 20 and 2.
    Boll,
    /// No overlay.
    None,
}

/// The lower indicator pane under the volume.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PriceIndicator {
    /// No lower indicator pane.
    #[default]
    None,
    /// MACD with parameters 12, 26, and 9.
    Macd,
    /// RSI over 6, 12, and 24 bars.
    Rsi,
    /// KDJ with parameters 9, 3, and 3.
    Kdj,
}

/// Display options for a price trend.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PriceTrendProps {
    /// Card title.
    #[prop(skip_none)]
    pub title: Option<SharedString>,
    /// Requested size.
    #[prop(skip_none)]
    pub size: Option<WidgetSize>,
    /// Requested layout.
    #[prop(skip_none)]
    pub layout: Option<WidgetLayout>,
    /// Candle overlay. The renderer defaults to moving averages.
    #[prop(skip_none)]
    pub overlay: Option<PriceOverlay>,
    /// Lower indicator. The renderer defaults to no lower indicator.
    #[prop(skip_none)]
    pub indicator: Option<PriceIndicator>,
}

/// Display options for a frameless view: none, since it has no title or frame of its own.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct FramelessProps {}

/// Display options for a statement chart.
pub type StatementChartProps = FinanceProps;
/// Display options for a price chart.
pub type PriceChartProps = FinanceProps;
/// Display options for a relative trend.
pub type RelativeTrendProps = FinanceProps;
/// Display options for a financial trend.
pub type FinancialTrendProps = FinanceProps;
/// Display options for a shareholding card.
pub type ShareholdingProps = FinanceProps;
/// Display options for a peer comparison.
pub type PeerComparisonProps = FinanceProps;
/// Display options for a metric table.
pub type MetricTableProps = FinanceProps;
/// Display options for an event timeline.
pub type EventTimelineProps = FinanceProps;
/// Display options for a change list.
pub type ChangeListProps = FinanceProps;
/// Display options for a KPI strip.
pub type KpiStripProps = FinanceProps;
/// Display options for a valuation sensitivity grid.
pub type ValuationSensitivityProps = FinanceProps;
/// Display options for a security summary.
pub type SecuritySummaryProps = FinanceProps;
/// Display options for a statement sankey.
pub type StatementSankeyProps = FinanceProps;
/// Display options for a sector map.
pub type SectorMapProps = FinanceProps;
// An alias, as above: fin-ui's NSH module names a component's props `{Component}Props`, so a struct of this name
// would merge with the `FigureChip` component's props in TS.
/// Display options for a figure chip.
pub type FigureChipProps = FramelessProps;
