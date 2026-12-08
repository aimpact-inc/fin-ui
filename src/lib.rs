//! `fin-ui`: finance components for NSH apps (an nshm) covering research, asset management and quant.
//!
//! [`core`] is plain Rust with no NSH dependency: every computation lives there and is tested with `cargo test`.
//! [`base`], [`charts`] and [`cards`] are the NSH components that paint `core`'s results.

pub mod base;
pub mod cards;
pub mod charts;
pub mod core;
