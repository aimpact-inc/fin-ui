//! Cards: composed finance cards built from base components and charts. Each card's props are the widget spec a data
//! tool fills: byok-sdk generates its JSON schema from these types.

pub mod backtest;
pub mod bonds;
pub mod change_list;
pub(crate) mod common;
pub mod crypto_quote;
pub mod data;
pub mod event_timeline;
pub mod figure_chip;
pub mod kpi_strip;
pub mod labels;
pub mod margin_summary;
pub mod metric_compare;
pub mod metric_table;
pub mod options;
pub mod order_book;
pub mod portfolio;
pub mod position_table;
pub mod print;
pub mod research;
pub mod security_summary;
pub mod shareholding;
pub mod signal_list;
pub mod spec;
pub mod token_supply;
pub mod token_unlock;
pub mod valuation_sensitivity;
pub mod warrants;
pub mod web_sourced;
