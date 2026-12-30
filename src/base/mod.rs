//! Base components: the small NSH building blocks finance views are made of.
//!
//! They style with the app's own theme, by name: shadcn's tokens (`bg-card`, `text-muted-foreground`, `border-border`)
//! and the finance pair `price-up` / `price-down` (rise green, fall red; [`PriceConvention::RedUp`] swaps them). The
//! classes resolve against the app's `nsh.json` at run time. Data colors are `chart-1` to `chart-5` and `heat-low` /
//! `heat-high`; fin-ui offers palettes of them in [`ChartPaletteName`] for an app to lay over its theme.
//!
//! The generic looks (card, badge, segmented) come from one place, `look`: fin-ui's own classes, or nsh-design's
//! recipes with the `nsh-design` feature. Everything that carries a financial meaning stays here either way.

mod as_of;
mod atoms;
mod badge;
mod card;
mod columns;
mod cue;
mod delta;
mod frozen_table;
mod ledger;
mod locale;
mod look;
mod missing;
mod palette;
mod segmented;
mod source;
mod table;
mod weight_bar;

pub use as_of::{AsOf, AsOfProps};
pub use atoms::{
    DeltaBadge, DeltaBadgeProps, DeltaUnit, RangeBar, RangeBarProps, SentimentTag,
    SentimentTagProps, Sparkline, SparklineProps, Tilt, WeightBar, WeightBarProps,
    position as range_position, range_track, tilt_tag, trend_direction, trend_line,
};
pub use badge::{Tone, badge};
pub use card::{card, footnote};
pub(crate) use columns::{broken_label, columns_pane, figures_width, small_widths, widest};
pub use cue::info_cue;
pub use delta::{delta, direction_class};
pub use frozen_table::{
    FrozenCell, FrozenCellTone, FrozenColumn, FrozenQuoteTable, FrozenQuoteTableProps, FrozenRow,
    FrozenSortDirection, FrozenTableSnapshot, next_frozen_sort, order_frozen_rows,
};
pub use ledger::{
    LedgerAlign, LedgerColumn, LedgerFigure, LedgerFigures, LedgerFiguresProps, LedgerTable,
    LedgerTableProps,
};
pub use locale::{Locale, PriceConvention};
pub use missing::{MISSING_VALUE_TEST_ID, missing_value};
pub use palette::{CHART_TOKENS, ChartColors, ChartPaletteName, PaletteColors};
pub use segmented::segmented;
pub use source::{SourceLine, SourceLineProps, source_text};
pub use table::{Align, Cell, Column, table};
pub use weight_bar::{share_bar, stacked_bar};
