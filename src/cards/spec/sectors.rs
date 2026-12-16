use nsh_core::prelude::*;

use super::{MissingReasons, Unit};

/// A sector's move and its money flow.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct Sector {
    /// The sector's name, unique in the map.
    pub name: SharedString,
    /// Its price change, in percent (`1.23` is 1.23%); null when the tool has none.
    pub change_percent: Option<f64>,
    /// Its net money inflow in `unit` of `currency`, negative for an outflow; null when the tool has none.
    pub net_inflow: Option<f64>,
}

/// Sector map snapshot: sectors in the tool's rank order, each with its move and net inflow.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct SectorMapSnapshot {
    /// ISO date, or UTC date-time for an intraday map.
    pub as_of: SharedString,
    /// Three-letter currency code of the inflows.
    pub currency: SharedString,
    /// Unit of the inflows.
    pub unit: Unit,
    /// The sectors, in the tool's rank order.
    pub sectors: Vec<Sector>,
    /// Why some null figures are missing, keyed by pointer (`/sectors/2/netInflow`).
    #[prop(skip_none)]
    pub missing_reasons: Option<MissingReasons>,
    /// Who published the data, such as `HKEX filings`; drawn beside the as-of line.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}
