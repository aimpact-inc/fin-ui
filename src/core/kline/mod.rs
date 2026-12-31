//! Everything the chart computes, in plain Rust with no NSH types: [`Bar`]s, [`Viewport`], [`Scale`],
//! [`SeriesChange`]s for live updates, trading-day date ticks and continuous-session UTC clock ticks, KLineChart-compatible technical [`indicators`], platform-neutral [`gesture`] recognition,
//! and paintable [`layout`] geometry. The view paints what this module returns.

#![warn(missing_docs)]

pub mod axis;
pub mod bars;
pub mod command;
pub mod compare;
pub mod drawing;
pub mod editor;
pub mod gesture;
pub mod indicators;
pub mod layout;
pub mod markers;
pub mod profile;
pub mod scale;
pub mod studies;
pub mod update;
pub mod view;
pub mod viewport;

/// A 2D point in chart-local coordinates, in points from the top-left corner.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Point {
    /// Horizontal coordinate from the left edge, in points.
    pub x: f32,
    /// Vertical coordinate from the top edge, in points.
    pub y: f32,
}

impl Point {
    /// Origin `(0.0, 0.0)` in points.
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    /// Creates a point at `(x, y)` in points.
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

pub use axis::{DateTick, DateTickKind, Session, UtcDateTime, date_ticks, time_ticks};
pub use bars::{Bar, Direction, bars_from_columns, heikin_ashi, series_from_columns};
pub use compare::compare_closes;
pub use gesture::{Action, Claim, GestureOutput, GestureRecognizer, InputEvent, Key};
pub use indicators::{
    BollOutput, Indicator, IndicatorName, IndicatorOutput, KdjOutput, MacdOutput, StudySpec,
    compute,
};
pub use layout::{
    Candle, ChartData, ChartType, ComparedLine, Frame, HistogramBar, IndicatorPane, IndicatorValue,
    LastPrice, LayoutOptions, Pane, PaneRatios, PaneSeries, Polyline, PositionedDateTick,
    PriceScale, Readout, Rect, SeriesKind, SeriesPane, SeriesStyle, Sign, Size, SubPaneFamily,
    ValueTick, VolumeBar, VolumePane, layout, layout_compared, layout_data, readout,
};
pub use markers::{Extremes, cutoff_bar, marker_bar, window_extremes};
pub use profile::{ProfileRow, VolumeProfile, volume_profile};
pub use scale::{Scale, ScaleMode, nice_ticks, target_ticks};
pub use update::SeriesChange;
pub use viewport::{Fling, Viewport};
