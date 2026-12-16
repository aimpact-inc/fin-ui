//! Pure computation shared by every component: formatting, statistics, layout. Must never import `nsh_*`.

pub mod bonds;
pub mod book;
pub mod chips;
pub mod format;
pub mod funding;
pub mod kline;
pub mod layout;
pub mod options;
pub mod signals;
pub mod stats;
pub mod warrants;
