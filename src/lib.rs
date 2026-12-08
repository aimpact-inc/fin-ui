//! `fin-ui`: finance components for NSH apps (an nshm) covering research, asset management and quant.
//!
//! [`core`] is plain Rust with no NSH dependency: every computation lives there and is tested with `cargo test`.
//! [`base`], [`charts`] and [`cards`] are the NSH components that paint `core`'s results.

pub mod base;
pub mod cards;
pub mod charts;
pub mod core;

use nsh_core::prelude::*;

pub use crate::cards::kpi_strip::{KpiStrip, KpiStripProps};
pub use crate::charts::kline::{KLine, KLineIndicator, KLineOverlay, KLineProps};
pub use crate::charts::sankey::{FlowTone, Sankey, SankeyProps};

/// The crate's set: what TSX imports from `fin-ui`.
#[native_module("fin-ui")]
fn native(registry: &mut Registry) {
    registry.register::<KLine>();
    registry.register::<KpiStrip>();
    registry.register::<Sankey>();
}
