//! `fin-ui`: finance components for NSH apps (an nshm) covering research, asset management and quant.
//!
//! [`core`] is plain Rust with no NSH dependency: every computation lives there and is tested with `cargo test`.
//! [`base`], [`charts`] and [`cards`] are the NSH components that paint `core`'s results.

pub mod base;
pub mod cards;
pub mod charts;
pub mod core;
pub mod exports;

use nsh_core::prelude::*;

pub use crate::base::{
    AsOf, AsOfProps, DeltaBadge, DeltaBadgeProps, RangeBar, RangeBarProps, SentimentTag,
    SentimentTagProps, SourceLine, SourceLineProps, Sparkline, SparklineProps, WeightBar,
    WeightBarProps,
};
pub use crate::cards::backtest::{BacktestReport, BacktestReportEvent, BacktestReportProps};
pub use crate::cards::change_list::{ChangeListCard, ChangeListCardProps};
pub use crate::cards::crypto_quote::{CryptoQuote, CryptoQuoteProps};
pub use crate::cards::event_timeline::{
    EventTimelineCard, EventTimelineCardProps, EventTimelineEvent,
};
pub use crate::cards::figure_chip::{FigureChip, FigureChipEvent, FigureChipProps};
pub use crate::cards::kpi_strip::{KpiStrip, KpiStripProps};
pub use crate::cards::metric_compare::{MetricCompareCard, MetricCompareCardProps};
pub use crate::cards::metric_table::{MetricTableCard, MetricTableCardProps};
pub use crate::cards::options::chain::{OptionChain, OptionChainProps};
pub use crate::cards::options::greeks::{OptionGreeks, OptionGreeksProps};
pub use crate::cards::portfolio::allocation::{Allocation, AllocationProps};
pub use crate::cards::portfolio::cashflow::{CashflowList, CashflowListProps};
pub use crate::cards::portfolio::contribution::{Contribution, ContributionProps};
pub use crate::cards::portfolio::holdings::{Holdings, HoldingsProps};
pub use crate::cards::portfolio::rebalance::{Rebalance, RebalanceProps};
pub use crate::cards::portfolio::risk::{RiskPanel, RiskPanelProps};
pub use crate::cards::portfolio::summary::{PortfolioSummary, PortfolioSummaryProps};
pub use crate::cards::research::analyst::{AnalystRange, AnalystRangeProps};
pub use crate::cards::research::calendar::{EconomicCalendar, EconomicCalendarProps};
pub use crate::cards::research::news::{NewsFeed, NewsFeedProps};
pub use crate::cards::research::peers::{PeerTable, PeerTableProps};
pub use crate::cards::research::quote::{QuoteHeader, QuoteHeaderProps};
pub use crate::cards::research::treemap::{Treemap, TreemapProps};
pub use crate::cards::security_summary::{SecuritySummaryCard, SecuritySummaryCardProps};
pub use crate::cards::shareholding::{ShareholdingCard, ShareholdingCardProps};
pub use crate::cards::valuation_sensitivity::{
    ValuationSensitivityCard, ValuationSensitivityCardProps,
};
pub use crate::cards::warrants::calendar::{CalledCalendar, CalledCalendarProps};
pub use crate::cards::warrants::levels::{CallLevelMap, CallLevelMapProps};
pub use crate::cards::warrants::quote::{WarrantQuote, WarrantQuoteProps};
pub use crate::cards::warrants::table::{WarrantTable, WarrantTableProps};
pub use crate::charts::finance::{
    FinancialTrendChart, PeerComparisonChart, PriceChart, PriceTrendChart, RelativeTrendChart,
    StatementChart,
};
pub use crate::charts::gamma::{GammaExposure, GammaExposureProps};
pub use crate::charts::heatmap::{HeatScaleKind, Heatmap, HeatmapProps};
pub use crate::charts::kline::{
    KLine, KLineChartType, KLineCompare, KLineComparePoint, KLineDrawing, KLineDrawingKind,
    KLineDrawingPoint, KLineDrawingSource, KLineEvent, KLineIndicator, KLineIndicatorSpec,
    KLineOverlay, KLinePaneKind, KLinePaneSpec, KLinePriceScale, KLineProps, KLineRange,
    KLineSession, KLineStudy,
    tape::{KLineTrade, KLineTradeSide, KLineTradeTape, KLineTradeTapeProps},
    toolbar::{KLineToolbar, KLineToolbarEvent, KLineToolbarProps},
    view::{KLineSettings, KLineSettingsRestored, KLineViewCommand, KLineViewCommandResult},
    watchlist::{KLineWatchItem, KLineWatchlist, KLineWatchlistEvent, KLineWatchlistProps},
};
pub use crate::charts::more::{
    DividendHistory, DividendHistoryProps, Intraday, IntradayProps, MoneyFlow, MoneyFlowProps,
    PeBand, PeBandProps, Scatter, ScatterProps, Waterfall, WaterfallProps,
};
pub use crate::charts::options::{
    OpenInterest, OpenInterestProps, StrategyPayoff, StrategyPayoffProps, VolSmile, VolSmileProps,
};
pub use crate::charts::portfolio::{NavChart, NavChartProps, YieldCurve, YieldCurveProps};
pub use crate::charts::sankey::{FlowTone, Sankey, SankeyProps};
pub use crate::charts::sector_map::{SectorMapChart, SectorMapChartProps};
pub use crate::charts::statement_sankey::{StatementSankeyChart, StatementSankeyChartProps};
pub use crate::charts::warrants::{
    CalledCbbc, CalledCbbcProps, CbbcPayoff, CbbcPayoffProps, GearingScatter, GearingScatterProps,
    IssuerVol, IssuerVolProps,
};

pub use crate::cards::web_sourced::{WebSourced, WebSourcedEvent, WebSourcedProps};
// Signals (#35).
pub use crate::cards::signal_list::{SignalList, SignalListProps};
pub use crate::charts::bias_gauge::{BiasGauge, BiasGaugeProps};
pub use crate::charts::radar::{RadarAxis, RadarChart, RadarChartProps, RadarSeries};
pub use crate::charts::regime_quadrant::{RegimeQuadrant, RegimeQuadrantProps};
// Derivatives account views.
pub use crate::cards::margin_summary::{MarginSummary, MarginSummaryProps};
pub use crate::cards::position_table::{PositionTable, PositionTableProps};
pub use crate::charts::performance::{PerformanceChart, PerformanceChartProps};
// Token supply (#37).
pub use crate::cards::token_supply::{TokenSupply, TokenSupplyProps};
pub use crate::cards::token_unlock::{TokenUnlock, TokenUnlockProps};
// Funding (#33).
pub use crate::charts::funding::{
    FundingDistribution, FundingDistributionProps, FundingMatrix, FundingMatrixProps, FundingRate,
    FundingRateProps,
};
// Order-book depth.
pub use crate::charts::depth::{DepthChart, DepthChartProps};
// Order book ladder, chip distribution (#25).
pub use crate::cards::order_book::{OrderBook, OrderBookProps};
pub use crate::charts::chips::{ChipDistribution, ChipDistributionProps};
// Written tables and figures, ruled as a statement.
pub use crate::base::{LedgerFigures, LedgerFiguresProps, LedgerTable, LedgerTableProps};
// Frozen-column sortable quote table & fixed-income / bonds vertical.
pub use crate::base::{FrozenQuoteTable, FrozenQuoteTableProps};
pub use crate::cards::bonds::calculator::{BondCalculator, BondCalculatorProps};
pub use crate::cards::bonds::credit_events::{
    BondOfferCard, BondOfferCardProps, DefaultBondCard, DefaultBondCardProps, LeagueTable,
    LeagueTableProps, NewIssueCard, NewIssueCardProps,
};
pub use crate::cards::bonds::credit_heatmap::{CreditHeatmap, CreditHeatmapProps};
pub use crate::cards::bonds::dealer_quotes::{DealerQuoteCard, DealerQuoteCardProps};
pub use crate::cards::bonds::newsflash::{
    MarketTickerStrip, MarketTickerStripProps, NewsflashTimeline, NewsflashTimelineProps,
    UnusualMoveFeed, UnusualMoveFeedProps,
};
pub use crate::cards::bonds::peer_rank::{
    PeerRankBars, PeerRankBarsProps, RatingDistributionBar, RatingDistributionBarProps,
};
pub use crate::cards::bonds::pricing_matrix::{NewIssuePricingMatrix, NewIssuePricingMatrixProps};
pub use crate::cards::bonds::quote::{BondQuoteHeader, BondQuoteHeaderProps};
pub use crate::cards::bonds::quote_book::{BondQuoteBook, BondQuoteBookProps};
pub use crate::cards::bonds::rating_changes::{RatingChangesTable, RatingChangesTableProps};
pub use crate::cards::bonds::risk::{BondRiskPanel, BondRiskPanelProps};
pub use crate::cards::bonds::terms::{BondTermsCard, BondTermsCardProps};
pub use crate::charts::bonds::{
    BondCurveCompare, BondCurveCompareProps, BondPriceYieldChart, BondPriceYieldChartProps,
    MaturityWall, MaturityWallProps, StackedBarLineChart, StackedBarLineChartProps,
    YieldTenorScatter, YieldTenorScatterProps,
};

/// The crate's set: what TSX imports from `fin-ui`.
#[native_module("fin-ui")]
fn native(registry: &mut Registry) {
    registry.register::<AsOf>();
    registry.register::<FrozenQuoteTable>();
    registry.register::<LedgerTable>();
    registry.register::<LedgerFigures>();
    registry.register::<SourceLine>();
    registry.register::<KLine>();
    registry.register::<KLineToolbar>();
    registry.register::<KLineWatchlist>();
    registry.register::<KLineTradeTape>();
    registry.register::<KpiStrip>();
    registry.register::<WebSourced>();
    registry.register::<FigureChip>();
    registry.register::<SecuritySummaryCard>();
    registry.register::<StatementSankeyChart>();
    registry.register::<SectorMapChart>();
    registry.register::<MetricCompareCard>();
    registry.register::<ShareholdingCard>();
    registry.register::<MetricTableCard>();
    registry.register::<EventTimelineCard>();
    registry.register::<ChangeListCard>();
    registry.register::<ValuationSensitivityCard>();
    registry.register::<CryptoQuote>();
    registry.register::<Sankey>();
    registry.register::<Heatmap>();
    registry.register::<PriceChart>();
    registry.register::<PriceTrendChart>();
    registry.register::<RelativeTrendChart>();
    registry.register::<FinancialTrendChart>();
    registry.register::<StatementChart>();
    registry.register::<PeerComparisonChart>();
    registry.register::<PortfolioSummary>();
    registry.register::<Allocation>();
    registry.register::<Holdings>();
    registry.register::<Contribution>();
    registry.register::<RiskPanel>();
    registry.register::<Rebalance>();
    registry.register::<CashflowList>();
    registry.register::<NavChart>();
    registry.register::<YieldCurve>();
    registry.register::<DeltaBadge>();
    registry.register::<Sparkline>();
    registry.register::<RangeBar>();
    registry.register::<WeightBar>();
    registry.register::<SentimentTag>();
    registry.register::<QuoteHeader>();
    registry.register::<AnalystRange>();
    registry.register::<NewsFeed>();
    registry.register::<EconomicCalendar>();
    registry.register::<Treemap>();
    registry.register::<PeerTable>();
    registry.register::<Waterfall>();
    registry.register::<PeBand>();
    registry.register::<Scatter>();
    registry.register::<MoneyFlow>();
    registry.register::<Intraday>();
    registry.register::<DividendHistory>();
    registry.module::<exports::FinanceExports>();
    // Signals (#35).
    registry.register::<SignalList>();
    registry.register::<BiasGauge>();
    registry.register::<RegimeQuadrant>();
    registry.register::<RadarChart>();

    // Derivatives account views.
    registry.register::<PositionTable>();
    registry.register::<MarginSummary>();
    registry.register::<PerformanceChart>();

    registry.register::<BacktestReport>();

    // Options.
    registry.register::<OptionChain>();
    registry.register::<OptionGreeks>();
    registry.register::<VolSmile>();
    registry.register::<OpenInterest>();
    registry.register::<GammaExposure>();
    registry.register::<StrategyPayoff>();

    // Warrants and CBBCs.
    registry.register::<WarrantQuote>();
    registry.register::<WarrantTable>();
    registry.register::<CallLevelMap>();
    registry.register::<CbbcPayoff>();
    registry.register::<GearingScatter>();
    registry.register::<IssuerVol>();
    registry.register::<CalledCbbc>();
    registry.register::<CalledCalendar>();

    // Token supply (#37).
    registry.register::<TokenSupply>();
    registry.register::<TokenUnlock>();

    // Funding (#33).
    registry.register::<FundingRate>();
    registry.register::<FundingDistribution>();
    registry.register::<FundingMatrix>();
    // Order-book depth.
    registry.register::<DepthChart>();
    // Order book ladder, chip distribution (#25).
    registry.register::<OrderBook>();
    registry.register::<ChipDistribution>();

    // Fixed income / bonds.
    registry.register::<BondQuoteHeader>();
    registry.register::<DealerQuoteCard>();
    registry.register::<BondRiskPanel>();
    registry.register::<BondTermsCard>();
    registry.register::<BondQuoteBook>();
    registry.register::<BondCalculator>();
    registry.register::<CreditHeatmap>();
    registry.register::<NewIssuePricingMatrix>();
    registry.register::<BondPriceYieldChart>();
    registry.register::<MaturityWall>();
    registry.register::<StackedBarLineChart>();
    registry.register::<BondCurveCompare>();
    registry.register::<YieldTenorScatter>();
    registry.register::<RatingChangesTable>();
    registry.register::<DefaultBondCard>();
    registry.register::<NewIssueCard>();
    registry.register::<BondOfferCard>();
    registry.register::<LeagueTable>();
    registry.register::<PeerRankBars>();
    registry.register::<RatingDistributionBar>();
    registry.register::<NewsflashTimeline>();
    registry.register::<UnusualMoveFeed>();
    registry.register::<MarketTickerStrip>();
}
