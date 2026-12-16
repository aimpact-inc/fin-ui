//! The statement flow snapshot: how one period's figures run between the lines of a statement, as the data tool
//! projected them. The lines and links are the tool's; fin-ui names none of them.

use nsh_core::prelude::*;

use super::{Period, Subject, Unit};
use crate::charts::sankey::FlowTone;

/// The statement template a flow's lines come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StatementTemplate {
    /// The income statement of a company that is not a bank.
    #[default]
    #[prop(rename = "non_bank")]
    NonBank,
}

/// A statement line in a flow.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct StatementFlowNode {
    /// Unique among the lines; links name it.
    pub id: SharedString,
    /// The line's name, as the tool wrote it.
    pub label: SharedString,
    /// How the line stands out; neutral when absent.
    #[prop(skip_none)]
    pub tone: Option<FlowTone>,
}

/// An amount running from one line into another.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct StatementFlowLink {
    /// The line it leaves.
    pub source: SharedString,
    /// The line it enters.
    pub target: SharedString,
    /// The amount, in `unit`; zero or more.
    pub value: f64,
}

/// Statement sankey snapshot: one period's flows between the lines of a statement.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct StatementSankeySnapshot {
    /// ISO date of the snapshot.
    pub as_of: SharedString,
    /// The security the snapshot is about, as the data tool returned it.
    pub subject: Subject,
    /// Three-letter currency code.
    pub currency: SharedString,
    /// Unit of the amounts.
    pub unit: Unit,
    /// The template the lines come from.
    pub template: StatementTemplate,
    /// The period the amounts are for.
    pub period: Period,
    /// The lines.
    pub nodes: Vec<StatementFlowNode>,
    /// The flows between them: no line flows into itself or back into a line it came from, and no line sends out
    /// more than it takes in, except a line nothing flows into.
    pub links: Vec<StatementFlowLink>,
    /// Who published the data, such as `HKEX filings`; drawn beside the as-of line.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}
