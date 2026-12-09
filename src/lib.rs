//! `fin-ui`: finance components for NSH apps (an nshm) covering research, asset management and quant.
//!
//! [`core`] is plain Rust with no NSH dependency: every computation lives there and is tested with `cargo test`.
//! [`base`], [`charts`] and [`cards`] are the NSH components that paint `core`'s results.

pub mod base;
pub mod cards;
pub mod charts;
pub mod core;

use nsh_core::prelude::*;

pub use crate::base::{AsOf, AsOfProps};
pub use crate::cards::change_list::{ChangeListCard, ChangeListCardProps};
pub use crate::cards::event_timeline::{
    EventTimelineCard, EventTimelineCardProps, EventTimelineEvent,
};
pub use crate::cards::kpi_strip::{KpiStrip, KpiStripProps};
pub use crate::cards::metric_compare::{MetricCompareCard, MetricCompareCardProps};
pub use crate::cards::metric_table::{MetricTableCard, MetricTableCardProps};
pub use crate::cards::shareholding::{ShareholdingCard, ShareholdingCardProps};
pub use crate::cards::valuation_sensitivity::{
    ValuationSensitivityCard, ValuationSensitivityCardProps,
};
pub use crate::charts::finance::{
    FinancialTrendChart, PeerComparisonChart, PriceChart, PriceTrendChart, RelativeTrendChart,
    StatementChart,
};
pub use crate::charts::kline::{KLine, KLineIndicator, KLineOverlay, KLineProps};
pub use crate::charts::sankey::{FlowTone, Sankey, SankeyProps};

// Derivatives account views.
pub use crate::cards::margin_summary::{MarginSummary, MarginSummaryProps};
pub use crate::cards::position_table::{PositionTable, PositionTableProps};
pub use crate::charts::performance::{PerformanceChart, PerformanceChartProps};

/// The crate's set: what TSX imports from `fin-ui`.
#[native_module("fin-ui")]
fn native(registry: &mut Registry) {
    registry.register::<AsOf>();
    registry.register::<KLine>();
    registry.register::<KpiStrip>();
    registry.register::<MetricCompareCard>();
    registry.register::<ShareholdingCard>();
    registry.register::<MetricTableCard>();
    registry.register::<EventTimelineCard>();
    registry.register::<ChangeListCard>();
    registry.register::<ValuationSensitivityCard>();
    registry.register::<Sankey>();
    registry.register::<PriceChart>();
    registry.register::<PriceTrendChart>();
    registry.register::<RelativeTrendChart>();
    registry.register::<FinancialTrendChart>();
    registry.register::<StatementChart>();
    registry.register::<PeerComparisonChart>();

    // Derivatives account views.
    registry.register::<PositionTable>();
    registry.register::<MarginSummary>();
    registry.register::<PerformanceChart>();
}
