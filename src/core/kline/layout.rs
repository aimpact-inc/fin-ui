//! Chart layout and paintable frame geometry in points from the chart's top-left corner.
//!
//! Computes pane rectangles, linear value scales, nice value ticks, right axis width (via an injected text-width
//! measurer), visible candles, optional close line, indicator overlay polylines with gaps, volume bars, optional
//! indicator sub-pane series, extra series sub-panes (diverging bars or a line), last-price marker, date or clock
//! ticks, and per-bar readouts. Every pane shares the one viewport, so they pan, zoom and read the crosshair together.

use std::ops::Range;
use std::sync::{Arc, OnceLock};

use super::{
    Bar, Direction, Point,
    axis::{DateTickKind, Session, date_ticks, time_ticks},
    bars::heikin_ashi,
    compare::rebased,
    indicators::{Indicator, IndicatorName, IndicatorOutput, compute},
    scale::{DEFAULT_PADDING, Scale, ScaleMode},
    viewport::Viewport,
};

/// Default share of vertical pane space assigned to the main candlestick pane.
pub const DEFAULT_MAIN_RATIO: f32 = 0.70;

/// Default share of vertical pane space assigned to the volume pane when requested.
pub const DEFAULT_VOLUME_RATIO: f32 = 0.15;

/// Default share of vertical pane space assigned to the indicator sub-pane when requested.
pub const DEFAULT_INDICATOR_RATIO: f32 = 0.15;

/// Default share of vertical pane space assigned to each extra series sub-pane.
pub const DEFAULT_SERIES_RATIO: f32 = 0.15;

/// Default height reserved at the bottom for the date axis, in points.
pub const DEFAULT_DATE_AXIS_HEIGHT: f32 = 20.0;

/// Default vertical gap between stacked panes, in points.
pub const DEFAULT_PANE_GAP: f32 = 4.0;

/// Default horizontal padding added to the widest measured value tick label, in points.
pub const DEFAULT_RIGHT_AXIS_PADDING: f32 = 12.0;

/// Default horizontal gap added to a measured sample date label when spacing date ticks, in points.
pub const DEFAULT_DATE_LABEL_GAP: f32 = 12.0;

/// Width and height in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    /// Horizontal extent, in points.
    pub width: f32,
    /// Vertical extent, in points.
    pub height: f32,
}

/// Axis-aligned rectangle in points relative to the chart's top-left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// Left coordinate, in points.
    pub x: f32,
    /// Top coordinate, in points.
    pub y: f32,
    /// Width, in points.
    pub width: f32,
    /// Height, in points.
    pub height: f32,
}

impl Rect {
    /// Right edge (`x + width`), in points.
    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    /// Bottom edge (`y + height`), in points.
    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }
}

/// Relative height weights for the main, volume, indicator and series panes (normalized across active panes only).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaneRatios {
    /// Weight for the main price pane (default: `0.70`).
    pub main: f32,
    /// Weight for the volume pane when enabled (default: `0.15`).
    pub volume: f32,
    /// Weight for the indicator sub-pane when enabled (default: `0.15`).
    pub indicator: f32,
    /// Weight for each extra series sub-pane (default: `0.15`).
    pub series: f32,
}

impl Default for PaneRatios {
    fn default() -> Self {
        Self {
            main: DEFAULT_MAIN_RATIO,
            volume: DEFAULT_VOLUME_RATIO,
            indicator: DEFAULT_INDICATOR_RATIO,
            series: DEFAULT_SERIES_RATIO,
        }
    }
}

/// How the main pane draws the sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartType {
    /// Filled candlesticks.
    #[default]
    Candle,
    /// Candlesticks with a rising session's body outlined, a falling one's filled.
    HollowCandle,
    /// OHLC bars: a high-low stem with the open ticked left and the close right.
    Ohlc,
    /// A line through the closes.
    Line,
    /// A line through the closes, filled down to the pane's bottom.
    Area,
    /// Heikin-Ashi candlesticks ([`heikin_ashi`]); indicators, the last price and the readout keep the real prices.
    HeikinAshi,
}

impl ChartType {
    /// Whether the sessions draw as the close line rather than as candles or bars.
    pub fn is_line(self) -> bool {
        matches!(self, Self::Line | Self::Area)
    }
}

/// How the main pane's value axis is spaced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PriceScale {
    /// Equal price steps take equal heights.
    #[default]
    Linear,
    /// Equal ratios take equal heights; a series with a price at or below zero stays linear.
    Log,
    /// Linear, labelled as the change from the first visible close, in percent.
    Percent,
}

/// Configuration controlling which panes, overlays, and spacing are produced by [`layout`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutOptions {
    /// Relative vertical weights for active panes.
    pub pane_ratios: PaneRatios,
    /// Whether to include the volume sub-pane (also enabled automatically if [`Indicator::VolMa`] is selected).
    pub show_volume: bool,
    /// Whether to emit a continuous close-price polyline across visible bars in [`Frame::close_line`].
    pub show_close_line: bool,
    /// Vertical gap between adjacent panes, in points.
    pub pane_gap: f32,
    /// Height reserved for the horizontal date axis at the bottom, in points.
    pub date_axis_height: f32,
    /// Horizontal padding added to the widest measured value tick label for [`Frame::right_axis_width`], in points.
    pub right_axis_padding: f32,
    /// Extra horizontal spacing added to a measured sample date width for date tick separation, in points.
    pub date_label_gap: f32,
    /// Height at the top of the main pane kept clear of data (and ticks) for its legend lines, in points.
    pub main_legend_height: f32,
    /// Height at the top of the volume, indicator and series panes kept clear of data for their legend line, in
    /// points.
    pub sub_legend_height: f32,
    /// How the bars are keyed in time, which decides the date axis ticks.
    pub session: Session,
    /// How the main pane draws the sessions.
    pub chart_type: ChartType,
    /// How the main pane's value axis is spaced.
    pub price_scale: PriceScale,
}

impl Default for LayoutOptions {
    fn default() -> Self {
        Self {
            pane_ratios: PaneRatios::default(),
            show_volume: false,
            show_close_line: false,
            pane_gap: DEFAULT_PANE_GAP,
            date_axis_height: DEFAULT_DATE_AXIS_HEIGHT,
            right_axis_padding: DEFAULT_RIGHT_AXIS_PADDING,
            date_label_gap: DEFAULT_DATE_LABEL_GAP,
            main_legend_height: 0.0,
            sub_legend_height: 0.0,
            session: Session::TradingDay,
            chart_type: ChartType::Candle,
            price_scale: PriceScale::Linear,
        }
    }
}

/// One labeled horizontal tick on a pane's right-hand value axis.
#[derive(Debug, Clone, PartialEq)]
pub struct ValueTick {
    /// Numeric value at this tick.
    pub value: f64,
    /// Vertical coordinate in points relative to the chart's top edge.
    pub y: f32,
    /// Formatted label string that was measured to size [`Frame::right_axis_width`].
    pub label: String,
}

/// Common geometry and vertical axis metadata for one chart pane.
#[derive(Debug, Clone, PartialEq)]
pub struct Pane {
    /// Plot rectangle of the pane, in points.
    pub rect: Rect,
    /// Linear mapping between data values and vertical coordinates inside `rect`.
    pub scale: Scale,
    /// Nice value ticks inside `scale`'s domain, ordered ascending by `value`.
    pub ticks: Vec<ValueTick>,
}

/// One visible session's candlestick geometry, in points.
#[derive(Debug, Clone, PartialEq)]
pub struct Candle {
    /// Index of the session in the source bar slice.
    pub index: usize,
    /// Horizontal center of the session's slot, in points.
    pub x: f32,
    /// Candle body width, in points.
    pub width: f32,
    /// Body top and bottom y coordinates (`top <= bottom`), in points; equal for flat and close-only sessions.
    pub body: (f32, f32),
    /// Wick top (high) and bottom (low) y coordinates in points; `None` for close-only sessions.
    pub wick: Option<(f32, f32)>,
    /// Open-to-close direction, or `None` for close-only sessions.
    pub direction: Option<Direction>,
    /// `true` when any of `open`, `high`, or `low` is missing so only the close is plotted.
    pub close_only: bool,
}

/// Semantic identifier for a plotted indicator series, used for color assignment and readouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeriesKind {
    /// Simple moving average of close (`period` bars).
    Ma(usize),
    /// Exponential moving average of close (`period` bars).
    Ema(usize),
    /// Bollinger upper band.
    BollUpper,
    /// Bollinger middle band.
    BollMid,
    /// Bollinger lower band.
    BollLower,
    /// Volume moving average (`period` bars).
    VolMa(usize),
    /// MACD `DIF` line.
    MacdDif,
    /// MACD `DEA` signal line.
    MacdDea,
    /// MACD histogram `(DIF - DEA) * 2`.
    MacdHistogram,
    /// Relative Strength Index line (`period` bars).
    Rsi(usize),
    /// KDJ `K` line.
    KdjK,
    /// KDJ `D` line.
    KdjD,
    /// KDJ `J` line.
    KdjJ,
    /// Line `line` of a [`crate::core::kline::StudySpec`]; `period` is that line's own period for the indicators
    /// that draw one line per period, else `0`.
    Study {
        /// The indicator.
        name: IndicatorName,
        /// Which of its lines, from `0`.
        line: u8,
        /// The line's own period, or `0`.
        period: u16,
    },
}

impl SeriesKind {
    /// Whether the series draws one dot per bar rather than a line (`SAR`).
    pub const fn is_dots(self) -> bool {
        matches!(self, Self::Study { name, .. } if name.is_dots())
    }

    /// The legend's name for the series: `MA5`, `UP`, `DIF`, `SAR`.
    pub fn label(self) -> String {
        match self {
            Self::Ma(n) => format!("MA{n}"),
            Self::Ema(n) => format!("EMA{n}"),
            Self::BollUpper => "UP".into(),
            Self::BollMid => "MID".into(),
            Self::BollLower => "DN".into(),
            Self::VolMa(n) => format!("VOL MA{n}"),
            Self::MacdDif => "DIF".into(),
            Self::MacdDea => "DEA".into(),
            Self::MacdHistogram => "MACD".into(),
            Self::Rsi(n) => format!("RSI{n}"),
            Self::KdjK => "K".into(),
            Self::KdjD => "D".into(),
            Self::KdjJ => "J".into(),
            Self::Study { name, line, period } => name.line_label(line.into(), period.into()),
        }
    }
}

/// A plotted line series split into contiguous point segments across missing (`None`) warm-up or gap values.
#[derive(Debug, Clone, PartialEq)]
pub struct Polyline {
    /// Which indicator line this represents.
    pub kind: SeriesKind,
    /// Contiguous runs of `(x, y)` points in chart-local points; each run is drawn without bridging across gaps.
    pub segments: Vec<Vec<Point>>,
}

/// One visible bar in the volume pane, in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeBar {
    /// Index of the session in the source bar slice.
    pub index: usize,
    /// Horizontal center of the bar, in points.
    pub x: f32,
    /// Width of the bar, in points.
    pub width: f32,
    /// Top y coordinate of the bar (`y(volume)`), in points.
    pub top: f32,
    /// Bottom y coordinate of the bar (`y(0.0)`), in points.
    pub bottom: f32,
    /// Session open-to-close direction for coloring, or `None` for close-only sessions.
    pub direction: Option<Direction>,
}

/// Layout output for the volume sub-pane.
#[derive(Debug, Clone, PartialEq)]
pub struct VolumePane {
    /// Pane rectangle, vertical scale, and value ticks.
    pub pane: Pane,
    /// Visible volume bars (sessions with `volume == None` are omitted).
    pub bars: Vec<VolumeBar>,
    /// Volume moving-average overlays (`VOL MA`), broken into segments across warm-up gaps.
    pub overlays: Vec<Polyline>,
}

/// Which way a histogram bar points: against the zero line for MACD, against the bar before for AO (KLineChart
/// colors AO by whether it rose).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    /// Strictly above zero (`> 0.0`).
    Positive,
    /// Strictly below zero (`< 0.0`).
    Negative,
    /// Exactly zero (`== 0.0`).
    Zero,
}

/// One visible bar of a signed indicator histogram (such as MACD), anchored at the zero baseline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HistogramBar {
    /// Index of the session in the source bar slice.
    pub index: usize,
    /// Horizontal center of the bar, in points.
    pub x: f32,
    /// Width of the bar, in points.
    pub width: f32,
    /// Top y coordinate (`top <= bottom`), in points.
    pub top: f32,
    /// Bottom y coordinate, in points.
    pub bottom: f32,
    /// Sign of the histogram value for directional styling.
    pub sign: Sign,
}

/// The indicator a sub-pane draws: lines of the same family share one pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubPaneFamily {
    /// `MACD`: `DIF` and `DEA` lines over a histogram and a zero line.
    Macd,
    /// `RSI`: one line per period.
    Rsi,
    /// `KDJ`: `K`, `D` and `J` lines.
    Kdj,
    /// One of the KLineChart sub-pane indicators past these three (`BIAS`, `DMI`, `AO`...): its lines, or AO's
    /// histogram over a zero line.
    Study(IndicatorName),
}

impl SubPaneFamily {
    /// The sub-pane family `indicator` draws in, or `None` for an overlay on the price or volume pane.
    pub const fn of(indicator: &Indicator) -> Option<Self> {
        match indicator {
            Indicator::Macd { .. } => Some(Self::Macd),
            Indicator::Rsi(_) => Some(Self::Rsi),
            Indicator::Kdj { .. } => Some(Self::Kdj),
            Indicator::Study(spec) if !spec.name().is_main_overlay() => {
                Some(Self::Study(spec.name()))
            }
            _ => None,
        }
    }
}

/// Layout output for one indicator sub-pane (`MACD`, `RSI`, or `KDJ`).
#[derive(Debug, Clone, PartialEq)]
pub struct IndicatorPane {
    /// Which indicator the pane draws.
    pub family: SubPaneFamily,
    /// Pane rectangle, vertical scale, and value ticks.
    pub pane: Pane,
    /// Line series plotted in this pane (e.g. `DIF`/`DEA`, `RSI` lines, or `K`/`D`/`J`).
    pub lines: Vec<Polyline>,
    /// Signed histogram bars (non-empty for `MACD`).
    pub histogram: Vec<HistogramBar>,
    /// Vertical coordinate of the zero baseline in points when zero is meaningful (present for `MACD`).
    pub zero_y: Option<f32>,
}

/// How an extra series sub-pane draws its values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeriesStyle {
    /// Bars up or down from a zero line (such as a funding rate), signed for directional styling; the scale always
    /// includes zero.
    Diverging,
    /// A line over the visible values (such as open interest), broken across missing values.
    Line,
}

/// One extra series drawn in its own sub-pane under the built-in panes, one value per bar (aligned by index).
#[derive(Debug, Clone, PartialEq)]
pub struct PaneSeries {
    /// How the pane draws the values.
    pub style: SeriesStyle,
    /// The value at each bar, `None` where the source has none.
    pub values: Vec<Option<f64>>,
}

/// Layout output for one extra series sub-pane.
#[derive(Debug, Clone, PartialEq)]
pub struct SeriesPane {
    /// Pane rectangle, vertical scale, and value ticks.
    pub pane: Pane,
    /// How the pane draws its values.
    pub style: SeriesStyle,
    /// Signed bars from the zero line ([`SeriesStyle::Diverging`] only).
    pub bars: Vec<HistogramBar>,
    /// Contiguous runs of points across missing values ([`SeriesStyle::Line`] only).
    pub line: Vec<Vec<Point>>,
    /// Vertical coordinate of the zero line in points ([`SeriesStyle::Diverging`] only).
    pub zero_y: Option<f32>,
}

/// Another instrument's line over the price pane, from the first bar on screen.
#[derive(Debug, Clone, PartialEq)]
pub struct ComparedLine {
    /// Contiguous runs of points across missing values.
    pub segments: Vec<Vec<Point>>,
    /// The first visible bar's close, which every line starts from.
    start: f64,
    /// The line's value at each bar on the price scale; `None` off screen.
    values: Vec<Option<f64>>,
}

impl ComparedLine {
    /// The instrument's change at bar `index` since its first value on screen, in percent.
    pub fn change(&self, index: usize) -> Option<f64> {
        let value = self.values.get(index).copied().flatten()?;
        Some((value / self.start - 1.0) * 100.0)
    }
}

/// The most recent session's closing price projected onto the main pane, for the last-price line and axis tag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LastPrice {
    /// Closing price of the final bar in the series.
    pub value: f64,
    /// Vertical coordinate on the main pane scale, in points.
    pub y: f32,
    /// Direction of the final bar, or `None` if close-only.
    pub direction: Option<Direction>,
}

/// One positioned date or clock tick along the horizontal axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PositionedDateTick {
    /// Index of the session in the source bar slice.
    pub index: usize,
    /// Horizontal center coordinate, in points.
    pub x: f32,
    /// Calendar boundary granularity for label formatting.
    pub kind: DateTickKind,
}

/// One indicator value at a queried bar inside a [`Readout`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IndicatorValue {
    /// Semantic identifier of the indicator series.
    pub kind: SeriesKind,
    /// Value at the queried bar, or `None` during warm-up.
    pub value: Option<f64>,
}

/// Complete session and indicator summary for a bar, used for tooltips and accessibility readouts.
#[derive(Debug, Clone, PartialEq)]
pub struct Readout {
    /// Index of the session in the source bar slice.
    pub index: usize,
    /// The bar's date or timestamp as the source wrote it.
    pub date: String,
    /// Session opening price, if present.
    pub open: Option<f64>,
    /// Session highest price, if present.
    pub high: Option<f64>,
    /// Session lowest price, if present.
    pub low: Option<f64>,
    /// Session closing price.
    pub close: f64,
    /// Session volume, if present.
    pub volume: Option<f64>,
    /// Session direction (open vs close), or `None` for close-only sessions.
    pub direction: Option<Direction>,
    /// Absolute change from the previous session's close (`close - prev_close`), or `None` for bar `0`.
    pub change: Option<f64>,
    /// Percentage change from the previous session's close, or `None` for bar `0` or when previous close is zero.
    pub change_pct: Option<f64>,
    /// Computed values for every active indicator series at this bar.
    pub indicators: Vec<IndicatorValue>,
    /// The value of each extra series at this bar, in [`Frame::series`] order.
    pub series: Vec<Option<f64>>,
}

/// Complete paintable chart layout computed for one frame, in points from the chart's top-left corner.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    /// Total chart size passed to [`layout`], in points.
    pub size: Size,
    /// Index range of bars visible within the plot area.
    pub visible: Range<usize>,
    /// Width reserved on the right side for value tick labels (widest measured label plus padding), in points.
    pub right_axis_width: f32,
    /// Rectangle reserved along the bottom for date labels, in points.
    pub date_axis_rect: Rect,
    /// Main price pane rectangle, scale, and value ticks.
    pub main: Pane,
    /// How the main pane draws the sessions, from [`LayoutOptions::chart_type`].
    pub chart_type: ChartType,
    /// Candlesticks for bars in `visible` only, Heikin-Ashi ones for [`ChartType::HeikinAshi`]. Kept for a line or
    /// area chart too, where they place markers but are not drawn.
    pub candles: Vec<Candle>,
    /// Close-price polyline across bars in `visible` when `options.show_close_line` is set or the chart is a line or
    /// an area.
    pub close_line: Option<Vec<Point>>,
    /// Main-pane overlay polylines (`MA`, `EMA`, `BOLL`) broken across warm-up gaps.
    pub overlays: Vec<Polyline>,
    /// The compared instruments' lines on the main pane, in the order given to [`layout_compared`].
    pub compares: Vec<ComparedLine>,
    /// Volume sub-pane when requested (or when `VolMa` is selected).
    pub volume: Option<VolumePane>,
    /// One sub-pane per indicator family (`MACD`, `RSI`, `KDJ`), top to bottom in the order the families first appear
    /// in the indicators given to [`layout`]; lines of one family (such as RSI 6, 12, 24) share a pane.
    pub indicators: Vec<IndicatorPane>,
    /// One sub-pane per extra series, top to bottom under the indicator panes, in the order given to [`layout`].
    pub series: Vec<SeriesPane>,
    /// Final bar's closing price marker on the main pane, or `None` if `bars` is empty.
    pub last_price: Option<LastPrice>,
    /// Non-overlapping date ticks across `visible`: trading-day or clock boundaries, by [`LayoutOptions::session`].
    pub date_ticks: Vec<PositionedDateTick>,
    /// What was laid out, shared so [`readout`] can serve tooltips and screen readers directly from `Frame`.
    data: ChartData,
}

impl Frame {
    /// Returns the total number of bars in the underlying series.
    pub fn bar_count(&self) -> usize {
        self.data.0.bars.len()
    }

    /// Builds a [`Readout`] for `bar_index`, or `None` if `bar_index` is out of bounds.
    pub fn readout(&self, bar_index: usize) -> Option<Readout> {
        readout(self, bar_index)
    }

    /// Every pane top to bottom: main, volume, the indicator panes, then the series panes.
    pub fn panes(&self) -> impl Iterator<Item = &Pane> {
        std::iter::once(&self.main)
            .chain(self.volume.as_ref().map(|v| &v.pane))
            .chain(self.indicators.iter().map(|i| &i.pane))
            .chain(self.series.iter().map(|s| &s.pane))
    }
}

/// Produces a [`Readout`] (OHLCV, change vs previous close, and active indicator values) for `bar_index`.
///
impl Frame {
    /// The date of bar `index` as the source wrote it; `None` past the bars.
    pub fn date(&self, index: usize) -> Option<&str> {
        self.data.0.bars.get(index).map(|bar| bar.date.as_str())
    }
}

/// Returns `None` if `bar_index >= frame.bar_count()`.
pub fn readout(frame: &Frame, bar_index: usize) -> Option<Readout> {
    let bar = frame.data.0.bars.get(bar_index)?;
    let (change, change_pct) = if bar_index > 0 {
        let prev_close = frame.data.0.bars[bar_index - 1].close;
        let diff = bar.close - prev_close;
        let pct = if prev_close != 0.0 {
            Some((diff / prev_close) * 100.0)
        } else {
            None
        };
        (Some(diff), pct)
    } else {
        (None, None)
    };
    let indicators = frame
        .data
        .0
        .all_series
        .iter()
        .map(|(kind, values)| IndicatorValue {
            kind: *kind,
            value: values.get(bar_index).copied().flatten(),
        })
        .collect();

    Some(Readout {
        index: bar_index,
        date: bar.date.clone(),
        open: bar.open,
        high: bar.high,
        low: bar.low,
        close: bar.close,
        volume: bar.volume,
        direction: bar.direction(),
        change,
        change_pct,
        indicators,
        series: frame
            .data
            .0
            .extra
            .iter()
            .map(|series| series.values.get(bar_index).copied().flatten())
            .collect(),
    })
}

/// One indicator sub-pane's series.
#[derive(Debug)]
struct SubGroup {
    family: SubPaneFamily,
    lines: Vec<(SeriesKind, Vec<Option<f64>>)>,
    histogram: Option<Vec<Option<f64>>>,
    /// Whether a histogram bar's [`Sign`] says whether it rose from the bar before (AO) rather than its side of zero.
    sign_by_trend: bool,
}

/// What a chart draws whatever its viewport and size: the bars, the indicators computed over all of them, and the extra
/// and compared series. Computing it costs time in proportion to the whole history, so a chart makes it once per change
/// of data or indicators and lays it out ([`layout_data`]) on every pan and zoom. A clone shares it.
#[derive(Debug, Clone)]
pub struct ChartData(Arc<Computed>);

#[derive(Debug)]
struct Computed {
    bars: Vec<Bar>,
    /// The Heikin-Ashi bars, once a chart of that type asks for them.
    heikin_ashi: OnceLock<Vec<Bar>>,
    main_overlays: Vec<(SeriesKind, Vec<Option<f64>>)>,
    volume_overlays: Vec<(SeriesKind, Vec<Option<f64>>)>,
    subs: Vec<SubGroup>,
    all_series: Vec<(SeriesKind, Vec<Option<f64>>)>,
    extra: Vec<PaneSeries>,
    /// The compared instruments' closes, one per bar.
    compares: Vec<Vec<Option<f64>>>,
}

impl PartialEq for ChartData {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (&*self.0, &*other.0);
        Arc::ptr_eq(&self.0, &other.0)
            || (a.bars == b.bars
                && a.all_series == b.all_series
                && a.extra == b.extra
                && a.compares == b.compares)
    }
}

struct PaneBands {
    main: (f32, f32),
    volume: Option<(f32, f32)>,
    indicators: Vec<(f32, f32)>,
    series: Vec<(f32, f32)>,
}

/// Computes a complete paintable [`Frame`] from `bars`, `viewport`, chosen `indicators`, extra `series`, chart `size`
/// (points), `options`, and a text-width measurement callback `measure` (returning width in points).
///
/// Only the panes requested are allocated: the volume pane appears when `options.show_volume` is true or any
/// [`Indicator::VolMa`] is included; each sub-pane indicator family in `indicators` (`MACD`, `RSI`, `KDJ`) gets a pane,
/// in the order it first appears, with every line of that family in it (a family's second `MACD` or `KDJ` is
/// ignored); each of `series` gets a pane of its own below those.
pub fn layout(
    bars: &[Bar],
    viewport: &Viewport,
    indicators: &[Indicator],
    series: &[PaneSeries],
    size: Size,
    options: &LayoutOptions,
    measure: &dyn Fn(&str) -> f32,
) -> Frame {
    let data = ChartData::new(bars.to_vec(), indicators, series.to_vec(), Vec::new());
    layout_data(&data, viewport, size, options, measure)
}

/// [`layout`] with other instruments' lines over the price pane: `compares` holds each one's closes, one per bar, as
/// [`compare_closes`](super::compare_closes) aligns them. Each line starts from the first visible bar's close, so
/// together they read as changes over what is on screen, and the price axis covers them all.
#[allow(clippy::too_many_arguments)]
pub fn layout_compared(
    bars: &[Bar],
    viewport: &Viewport,
    indicators: &[Indicator],
    series: &[PaneSeries],
    compares: &[Vec<Option<f64>>],
    size: Size,
    options: &LayoutOptions,
    measure: &dyn Fn(&str) -> f32,
) -> Frame {
    let data = ChartData::new(
        bars.to_vec(),
        indicators,
        series.to_vec(),
        compares.to_vec(),
    );
    layout_data(&data, viewport, size, options, measure)
}

/// [`layout_compared`] of data computed before: what a pan, a zoom or a resize runs. It computes no indicator and copies
/// no bar.
pub fn layout_data(
    data: &ChartData,
    viewport: &Viewport,
    size: Size,
    options: &LayoutOptions,
    measure: &dyn Fn(&str) -> f32,
) -> Frame {
    if !size.width.is_finite()
        || !size.height.is_finite()
        || size.width <= 0.0
        || size.height <= 0.0
    {
        let zero_rect = Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        };
        return Frame {
            size,
            visible: 0..0,
            right_axis_width: 0.0,
            date_axis_rect: zero_rect,
            main: Pane {
                rect: zero_rect,
                scale: Scale::new(0.0, 1.0, 0.0, 0.0),
                ticks: Vec::new(),
            },
            chart_type: options.chart_type,
            candles: Vec::new(),
            close_line: None,
            overlays: Vec::new(),
            compares: Vec::new(),
            volume: None,
            indicators: Vec::new(),
            series: Vec::new(),
            last_price: None,
            date_ticks: Vec::new(),
            data: data.clone(),
        };
    }

    let computed = &*data.0;
    let (bars, series, compares) = (
        computed.bars.as_slice(),
        computed.extra.as_slice(),
        computed.compares.as_slice(),
    );
    // The bars the candles draw: Heikin-Ashi ones for that chart type, else the sessions themselves.
    let shape = match options.chart_type {
        ChartType::HeikinAshi => computed.heikin_ashi.get_or_init(|| heikin_ashi(bars)),
        _ => bars,
    };
    let has_volume = options.show_volume || !computed.volume_overlays.is_empty();

    let date_axis_height = options.date_axis_height.max(0.0).min(size.height);
    let panes_total_height = (size.height - date_axis_height).max(0.0);
    let bands = allocate_pane_bands(
        panes_total_height,
        options.pane_ratios,
        options.pane_gap.max(0.0),
        has_volume,
        computed.subs.len(),
        series.len(),
    );

    // Two-pass right-axis width convergence:
    // Pass 1 estimates ticks over `size.width`; Pass 2 re-evaluates visible range and ticks on `plot_width`.
    let mut right_axis_width = estimate_right_axis_width(
        bars, shape, viewport, size.width, computed, &bands, options, measure,
    )
    .min(size.width);

    let plot_width_pass2 = (size.width - right_axis_width).max(0.0);
    let refined_axis = estimate_right_axis_width(
        bars,
        shape,
        viewport,
        plot_width_pass2,
        computed,
        &bands,
        options,
        measure,
    )
    .min(size.width);
    right_axis_width = right_axis_width.max(refined_axis).min(size.width);
    let plot_width = (size.width - right_axis_width).max(0.0);

    let visible = viewport.visible(plot_width, bars.len());
    let bar_width = (viewport.spacing * 0.7).max(1.0);

    // Main pane.
    let main_rect = Rect {
        x: 0.0,
        y: bands.main.0,
        width: plot_width,
        height: (bands.main.1 - bands.main.0).max(0.0),
    };
    let main_scale = build_main_scale(
        bars,
        shape,
        &visible,
        &computed.main_overlays,
        compares,
        options.price_scale,
        below(main_rect.y, options.main_legend_height, main_rect.bottom()),
        main_rect.bottom(),
    );
    let main_ticks = build_value_ticks(&main_scale, false);
    let main_pane = Pane {
        rect: main_rect,
        scale: main_scale,
        ticks: main_ticks,
    };

    let candles: Vec<Candle> = visible
        .clone()
        .map(|i| {
            let bar = &shape[i];
            let x = viewport.index_to_x(i, plot_width);
            let close_only = !bar.is_ohlc();
            if close_only {
                let cy = main_scale.value_to_y(bar.close);
                Candle {
                    index: i,
                    x,
                    width: bar_width,
                    body: (cy, cy),
                    wick: None,
                    direction: None,
                    close_only: true,
                }
            } else {
                let open = bar.open.unwrap();
                let high = bar.high.unwrap();
                let low = bar.low.unwrap();
                let top = main_scale.value_to_y(open.max(bar.close));
                let bottom = main_scale.value_to_y(open.min(bar.close));
                let wick_top = main_scale.value_to_y(high);
                let wick_bottom = main_scale.value_to_y(low);
                Candle {
                    index: i,
                    x,
                    width: bar_width,
                    body: (top, bottom),
                    wick: Some((wick_top, wick_bottom)),
                    direction: bar.direction(),
                    close_only: false,
                }
            }
        })
        .collect();

    let close_line = if options.show_close_line || options.chart_type.is_line() {
        Some(
            visible
                .clone()
                .map(|i| Point {
                    x: viewport.index_to_x(i, plot_width),
                    y: main_scale.value_to_y(bars[i].close),
                })
                .collect(),
        )
    } else {
        None
    };

    let overlays: Vec<Polyline> = computed
        .main_overlays
        .iter()
        .map(|(kind, values)| {
            build_polyline(*kind, values, &visible, viewport, plot_width, &main_scale)
        })
        .collect();

    let compares = compares
        .iter()
        .map(|closes| {
            let values = rebased(bars, &visible, closes);
            ComparedLine {
                segments: segments(&values, &visible, viewport, plot_width, &main_scale),
                start: bars.get(visible.start).map_or(f64::NAN, |b| b.close),
                values,
            }
        })
        .collect();

    // Volume pane.
    let volume = bands.volume.map(|(top, bottom)| {
        let rect = Rect {
            x: 0.0,
            y: top,
            width: plot_width,
            height: (bottom - top).max(0.0),
        };
        let scale = build_volume_scale(
            bars,
            &visible,
            &computed.volume_overlays,
            below(rect.y, options.sub_legend_height, rect.bottom()),
            rect.bottom(),
        );
        let ticks = build_value_ticks(&scale, true);
        let baseline_y = scale.value_to_y(0.0);
        let vol_bars: Vec<VolumeBar> = visible
            .clone()
            .filter_map(|i| {
                let bar = &bars[i];
                let vol = bar.volume?;
                Some(VolumeBar {
                    index: i,
                    x: viewport.index_to_x(i, plot_width),
                    width: bar_width,
                    top: scale.value_to_y(vol.max(0.0)),
                    bottom: baseline_y,
                    direction: bar.direction(),
                })
            })
            .collect();
        let vol_overlays = computed
            .volume_overlays
            .iter()
            .map(|(kind, values)| {
                build_polyline(*kind, values, &visible, viewport, plot_width, &scale)
            })
            .collect();
        VolumePane {
            pane: Pane { rect, scale, ticks },
            bars: vol_bars,
            overlays: vol_overlays,
        }
    });

    // Indicator sub-panes.
    let indicators: Vec<IndicatorPane> = computed
        .subs
        .iter()
        .zip(&bands.indicators)
        .map(|(sub, &(top, bottom))| {
            let rect = Rect {
                x: 0.0,
                y: top,
                width: plot_width,
                height: (bottom - top).max(0.0),
            };
            let has_zero = sub.histogram.is_some();
            let scale = build_indicator_scale(
                &visible,
                &sub.lines,
                sub.histogram.as_deref(),
                has_zero,
                below(rect.y, options.sub_legend_height, rect.bottom()),
                rect.bottom(),
            );
            let ticks = build_value_ticks(&scale, false);
            let lines = sub
                .lines
                .iter()
                .map(|(kind, values)| {
                    build_polyline(*kind, values, &visible, viewport, plot_width, &scale)
                })
                .collect();
            let zero_y = has_zero.then(|| scale.value_to_y(0.0));
            let histogram = match (sub.histogram.as_deref(), zero_y) {
                (Some(hist), Some(zy)) => visible
                    .clone()
                    .filter_map(|i| {
                        let v = hist.get(i).copied().flatten()?;
                        let vy = scale.value_to_y(v);
                        let (bar_top, bar_bottom, mut sign) = if v > 0.0 {
                            (vy, zy, Sign::Positive)
                        } else if v < 0.0 {
                            (zy, vy, Sign::Negative)
                        } else {
                            (zy, zy, Sign::Zero)
                        };
                        if sub.sign_by_trend {
                            let prev = i
                                .checked_sub(1)
                                .and_then(|j| hist.get(j).copied().flatten());
                            sign = if prev.is_none_or(|p| v > p) {
                                Sign::Positive
                            } else {
                                Sign::Negative
                            };
                        }
                        Some(HistogramBar {
                            index: i,
                            x: viewport.index_to_x(i, plot_width),
                            width: bar_width,
                            top: bar_top,
                            bottom: bar_bottom,
                            sign,
                        })
                    })
                    .collect(),
                _ => Vec::new(),
            };
            IndicatorPane {
                family: sub.family,
                pane: Pane { rect, scale, ticks },
                lines,
                histogram,
                zero_y,
            }
        })
        .collect();

    let series_panes: Vec<SeriesPane> = series
        .iter()
        .zip(&bands.series)
        .map(|(input, &(top, bottom))| {
            let rect = Rect {
                x: 0.0,
                y: top,
                width: plot_width,
                height: (bottom - top).max(0.0),
            };
            let scale = build_series_scale(
                input,
                &visible,
                below(rect.y, options.sub_legend_height, rect.bottom()),
                rect.bottom(),
            );
            let ticks = build_value_ticks(&scale, is_large(&scale));
            let at = |i: usize| input.values.get(i).copied().flatten();
            let x = |i: usize| viewport.index_to_x(i, plot_width);
            match input.style {
                SeriesStyle::Diverging => {
                    let zy = scale.value_to_y(0.0);
                    let bars = visible
                        .clone()
                        .filter_map(|i| {
                            let v = at(i)?;
                            let vy = scale.value_to_y(v);
                            let sign = if v > 0.0 {
                                Sign::Positive
                            } else if v < 0.0 {
                                Sign::Negative
                            } else {
                                Sign::Zero
                            };
                            Some(HistogramBar {
                                index: i,
                                x: x(i),
                                width: bar_width,
                                top: vy.min(zy),
                                bottom: vy.max(zy),
                                sign,
                            })
                        })
                        .collect();
                    SeriesPane {
                        pane: Pane { rect, scale, ticks },
                        style: input.style,
                        bars,
                        line: Vec::new(),
                        zero_y: Some(zy),
                    }
                }
                SeriesStyle::Line => SeriesPane {
                    line: segments(&input.values, &visible, viewport, plot_width, &scale),
                    pane: Pane { rect, scale, ticks },
                    style: input.style,
                    bars: Vec::new(),
                    zero_y: None,
                },
            }
        })
        .collect();

    let last_price = bars.last().map(|last| LastPrice {
        value: last.close,
        y: main_scale.value_to_y(last.close),
        direction: last.direction(),
    });

    let date_axis_rect = Rect {
        x: 0.0,
        y: panes_total_height,
        width: plot_width,
        height: date_axis_height,
    };
    let sample_date_width =
        measure("2026-12-31").max(measure("2026-01")).max(1.0) + options.date_label_gap.max(0.0);
    let dates: Vec<&str> = bars.iter().map(|b| b.date.as_str()).collect();
    let ticks = match options.session {
        Session::TradingDay => date_ticks,
        Session::Continuous => time_ticks,
    };
    let date_ticks: Vec<PositionedDateTick> =
        ticks(&dates, visible.clone(), viewport.spacing, sample_date_width)
            .into_iter()
            .map(|t| PositionedDateTick {
                index: t.index,
                x: viewport.index_to_x(t.index, plot_width),
                kind: t.kind,
            })
            .collect();

    Frame {
        size,
        visible,
        right_axis_width,
        date_axis_rect,
        main: main_pane,
        chart_type: options.chart_type,
        candles,
        close_line,
        overlays,
        compares,
        volume,
        indicators,
        series: series_panes,
        last_price,
        date_ticks,
        data: data.clone(),
    }
}

impl ChartData {
    /// Computes `indicators` over all of `bars`. `extra` and `compares` hold one value per bar, as [`layout_compared`]
    /// takes them.
    pub fn new(
        bars: Vec<Bar>,
        indicators: &[Indicator],
        extra: Vec<PaneSeries>,
        compares: Vec<Vec<Option<f64>>>,
    ) -> Self {
        Self(Arc::new(compute_all(bars, indicators, extra, compares)))
    }
}

fn compute_all(
    bars: Vec<Bar>,
    indicators: &[Indicator],
    extra: Vec<PaneSeries>,
    compares: Vec<Vec<Option<f64>>>,
) -> Computed {
    let mut main_overlays = Vec::new();
    let mut volume_overlays = Vec::new();
    let mut subs: Vec<SubGroup> = Vec::new();
    let mut all_series = Vec::new();

    for &ind in indicators {
        match ind {
            Indicator::Ma(p) => {
                if let IndicatorOutput::Line(vals) = compute(&bars, ind) {
                    let kind = SeriesKind::Ma(p);
                    all_series.push((kind, vals.clone()));
                    main_overlays.push((kind, vals));
                }
            }
            Indicator::Ema(p) => {
                if let IndicatorOutput::Line(vals) = compute(&bars, ind) {
                    let kind = SeriesKind::Ema(p);
                    all_series.push((kind, vals.clone()));
                    main_overlays.push((kind, vals));
                }
            }
            Indicator::Boll { .. } => {
                if let IndicatorOutput::Boll(out) = compute(&bars, ind) {
                    for (kind, vals) in [
                        (SeriesKind::BollUpper, out.upper),
                        (SeriesKind::BollMid, out.middle),
                        (SeriesKind::BollLower, out.lower),
                    ] {
                        all_series.push((kind, vals.clone()));
                        main_overlays.push((kind, vals));
                    }
                }
            }
            Indicator::VolMa(p) => {
                if let IndicatorOutput::Line(vals) = compute(&bars, ind) {
                    let kind = SeriesKind::VolMa(p);
                    all_series.push((kind, vals.clone()));
                    volume_overlays.push((kind, vals));
                }
            }
            Indicator::Study(spec) if spec.name().is_main_overlay() => {
                if let IndicatorOutput::Study(lines) = compute(&bars, ind) {
                    for (i, vals) in lines.into_iter().enumerate() {
                        let kind = study_kind(spec, i);
                        all_series.push((kind, vals.clone()));
                        main_overlays.push((kind, vals));
                    }
                }
            }
            Indicator::Macd { .. }
            | Indicator::Rsi(_)
            | Indicator::Kdj { .. }
            | Indicator::Study(_) => {
                let Some(family) = SubPaneFamily::of(&ind) else {
                    continue;
                };
                let k = match subs.iter().position(|g| g.family == family) {
                    // RSI lines share their pane; a second MACD or KDJ has no lines of its own to add.
                    Some(k) if family == SubPaneFamily::Rsi => k,
                    Some(_) => continue,
                    None => {
                        subs.push(SubGroup {
                            family,
                            lines: Vec::new(),
                            histogram: None,
                            sign_by_trend: false,
                        });
                        subs.len() - 1
                    }
                };
                let group = &mut subs[k];
                match compute(&bars, ind) {
                    IndicatorOutput::Macd(out) => {
                        all_series.push((SeriesKind::MacdDif, out.dif.clone()));
                        all_series.push((SeriesKind::MacdDea, out.dea.clone()));
                        all_series.push((SeriesKind::MacdHistogram, out.histogram.clone()));
                        group.lines.push((SeriesKind::MacdDif, out.dif));
                        group.lines.push((SeriesKind::MacdDea, out.dea));
                        group.histogram = Some(out.histogram);
                    }
                    IndicatorOutput::Line(vals) => {
                        if let Indicator::Rsi(p) = ind {
                            let kind = SeriesKind::Rsi(p);
                            all_series.push((kind, vals.clone()));
                            group.lines.push((kind, vals));
                        }
                    }
                    IndicatorOutput::Kdj(out) => {
                        for (kind, vals) in [
                            (SeriesKind::KdjK, out.k),
                            (SeriesKind::KdjD, out.d),
                            (SeriesKind::KdjJ, out.j),
                        ] {
                            all_series.push((kind, vals.clone()));
                            group.lines.push((kind, vals));
                        }
                    }
                    IndicatorOutput::Study(lines) => {
                        let Indicator::Study(spec) = ind else {
                            continue;
                        };
                        for (i, vals) in lines.into_iter().enumerate() {
                            let kind = study_kind(spec, i);
                            all_series.push((kind, vals.clone()));
                            if spec.name().is_histogram() {
                                group.histogram = Some(vals);
                                group.sign_by_trend = true;
                            } else {
                                group.lines.push((kind, vals));
                            }
                        }
                    }
                    IndicatorOutput::Boll(_) => {}
                }
            }
        }
    }

    Computed {
        bars,
        heikin_ashi: OnceLock::new(),
        extra,
        compares,
        main_overlays,
        volume_overlays,
        subs,
        all_series,
    }
}

/// The series kind of line `line` of `spec`.
fn study_kind(spec: crate::core::kline::StudySpec, line: usize) -> SeriesKind {
    SeriesKind::Study {
        name: spec.name(),
        line: line.min(u8::MAX as usize) as u8,
        period: if spec.name().per_period_lines() {
            u16::try_from(spec.period(line)).unwrap_or(u16::MAX)
        } else {
            0
        },
    }
}

/// Allocates `(top, bottom)` vertical bands for active panes only, normalizing their weights to fill `total_height`.
fn allocate_pane_bands(
    total_height: f32,
    ratios: PaneRatios,
    gap: f32,
    has_volume: bool,
    indicator_count: usize,
    series_count: usize,
) -> PaneBands {
    let weight = |w: f32, default: f32| if w.is_finite() && w > 0.0 { w } else { default };
    let mut weights = vec![weight(ratios.main, DEFAULT_MAIN_RATIO)];
    if has_volume {
        weights.push(weight(ratios.volume, DEFAULT_VOLUME_RATIO));
    }
    weights.extend(std::iter::repeat_n(
        weight(ratios.indicator, DEFAULT_INDICATOR_RATIO),
        indicator_count,
    ));
    weights.extend(std::iter::repeat_n(
        weight(ratios.series, DEFAULT_SERIES_RATIO),
        series_count,
    ));

    let total_gaps = gap * (weights.len().saturating_sub(1) as f32);
    let usable = (total_height - total_gaps).max(0.0);
    let weight_sum: f32 = weights.iter().sum();

    let mut y = 0.0;
    let mut bands = weights.iter().enumerate().map(|(k, w)| {
        if k > 0 {
            y += gap;
        }
        let top = y;
        y += usable * (w / weight_sum);
        (top, y.min(total_height))
    });
    let main = bands.next().unwrap_or((0.0, 0.0));
    let volume = if has_volume { bands.next() } else { None };
    let indicators = bands.by_ref().take(indicator_count).collect();
    PaneBands {
        main,
        volume,
        indicators,
        series: bands.collect(),
    }
}

#[allow(clippy::too_many_arguments)]
fn estimate_right_axis_width(
    bars: &[Bar],
    shape: &[Bar],
    viewport: &Viewport,
    probe_width: f32,
    computed: &Computed,
    bands: &PaneBands,
    options: &LayoutOptions,
    measure: &dyn Fn(&str) -> f32,
) -> f32 {
    let padding = options.right_axis_padding.max(0.0);
    if bars.is_empty() || probe_width <= 0.0 {
        return 0.0;
    }
    let visible = viewport.visible(probe_width, bars.len());
    let mut max_label_w = 0.0_f32;

    let main_scale = build_main_scale(
        bars,
        shape,
        &visible,
        &computed.main_overlays,
        &computed.compares,
        options.price_scale,
        below(bands.main.0, options.main_legend_height, bands.main.1),
        bands.main.1,
    );
    for tick in build_value_ticks(&main_scale, false) {
        max_label_w = max_label_w.max(measure(&tick.label));
    }
    // The last price's change is written finer than the ticks' round percentages.
    if let Some(pct) = bars.last().and_then(|b| main_scale.percent(b.close)) {
        max_label_w = max_label_w.max(measure(&format_percent(pct, 2)));
    }

    if let Some((top, bottom)) = bands.volume {
        let vol_scale = build_volume_scale(
            bars,
            &visible,
            &computed.volume_overlays,
            below(top, options.sub_legend_height, bottom),
            bottom,
        );
        for tick in build_value_ticks(&vol_scale, true) {
            max_label_w = max_label_w.max(measure(&tick.label));
        }
    }

    for (sub, &(top, bottom)) in computed.subs.iter().zip(&bands.indicators) {
        let ind_scale = build_indicator_scale(
            &visible,
            &sub.lines,
            sub.histogram.as_deref(),
            sub.histogram.is_some(),
            below(top, options.sub_legend_height, bottom),
            bottom,
        );
        for tick in build_value_ticks(&ind_scale, false) {
            max_label_w = max_label_w.max(measure(&tick.label));
        }
    }

    for (input, &(top, bottom)) in computed.extra.iter().zip(&bands.series) {
        let scale = build_series_scale(
            input,
            &visible,
            below(top, options.sub_legend_height, bottom),
            bottom,
        );
        for tick in build_value_ticks(&scale, is_large(&scale)) {
            max_label_w = max_label_w.max(measure(&tick.label));
        }
    }

    if max_label_w > 0.0 {
        max_label_w + padding
    } else {
        0.0
    }
}

/// The top of a pane's data area: `inset` below its top, never past its bottom.
fn below(top: f32, inset: f32, bottom: f32) -> f32 {
    (top + inset.max(0.0)).min(bottom)
}

/// The main pane's scale over the visible `shape` bars (what the candles draw), the sessions' closes and the
/// overlays and compared lines, spaced as `price_scale` asks; a percent scale reads from the first visible session's close.
#[allow(clippy::too_many_arguments)]
fn build_main_scale(
    bars: &[Bar],
    shape: &[Bar],
    visible: &Range<usize>,
    overlays: &[(SeriesKind, Vec<Option<f64>>)],
    compares: &[Vec<Option<f64>>],
    price_scale: PriceScale,
    top: f32,
    bottom: f32,
) -> Scale {
    let mut values = Vec::with_capacity(visible.len() * (5 + overlays.len()));
    for i in visible.clone() {
        let bar = &shape[i];
        values.push(bar.close);
        values.push(bars[i].close);
        if bar.is_ohlc() {
            if let Some(o) = bar.open {
                values.push(o);
            }
            if let Some(h) = bar.high {
                values.push(h);
            }
            if let Some(l) = bar.low {
                values.push(l);
            }
        }
        for (_, series) in overlays {
            if let Some(v) = series.get(i).copied().flatten() {
                values.push(v);
            }
        }
    }
    for closes in compares {
        values.extend(rebased(bars, visible, closes).into_iter().flatten());
    }
    match price_scale {
        PriceScale::Linear => Scale::from_values(values, top, bottom),
        PriceScale::Log => Scale::log_from_values(values, top, bottom),
        PriceScale::Percent => {
            let base = bars.get(visible.start).map_or(f64::NAN, |b| b.close);
            Scale::from_values(values, top, bottom).percent_from(base)
        }
    }
}

fn build_volume_scale(
    bars: &[Bar],
    visible: &Range<usize>,
    overlays: &[(SeriesKind, Vec<Option<f64>>)],
    top: f32,
    bottom: f32,
) -> Scale {
    let mut values = Vec::with_capacity(visible.len() * (1 + overlays.len()));
    for i in visible.clone() {
        if let Some(v) = bars[i].volume {
            values.push(v);
        }
        for (_, series) in overlays {
            if let Some(v) = series.get(i).copied().flatten() {
                values.push(v);
            }
        }
    }
    Scale::from_zero_to_max(values, DEFAULT_PADDING, top, bottom)
}

fn build_indicator_scale(
    visible: &Range<usize>,
    lines: &[(SeriesKind, Vec<Option<f64>>)],
    histogram: Option<&[Option<f64>]>,
    include_zero: bool,
    top: f32,
    bottom: f32,
) -> Scale {
    let mut values = Vec::with_capacity(visible.len() * (lines.len() + 1) + 1);
    if include_zero {
        values.push(0.0);
    }
    for i in visible.clone() {
        for (_, series) in lines {
            if let Some(v) = series.get(i).copied().flatten() {
                values.push(v);
            }
        }
        if let Some(hist) = histogram
            && let Some(v) = hist.get(i).copied().flatten()
        {
            values.push(v);
        }
    }
    Scale::from_values(values, top, bottom)
}

/// A diverging series' scale always holds zero, so its bars stand on a visible zero line; a line's spans its values.
fn build_series_scale(series: &PaneSeries, visible: &Range<usize>, top: f32, bottom: f32) -> Scale {
    let zero = (series.style == SeriesStyle::Diverging).then_some(0.0);
    let values = visible
        .clone()
        .filter_map(|i| series.values.get(i).copied().flatten());
    Scale::from_values(zero.into_iter().chain(values), top, bottom)
}

/// Whether a series pane's ticks read better compact (`1.25M`) than in full: from ten thousand up.
fn is_large(scale: &Scale) -> bool {
    scale.min.abs().max(scale.max.abs()) >= 10_000.0
}

fn build_value_ticks(scale: &Scale, compact_volume: bool) -> Vec<ValueTick> {
    let raw = scale.ticks();
    // A percent scale's labels are its percentages, with as many decimals as their step needs.
    let read = |v: f64| scale.percent(v).unwrap_or(v);
    let step = match raw.as_slice() {
        [a, b, ..] => (read(*b) - read(*a)).abs(),
        // A log scale's ticks are uneven: its smallest tick decides.
        _ => (read(scale.max) - read(scale.min)).abs(),
    };
    let step = match (scale.mode, raw.first()) {
        (ScaleMode::Log, Some(first)) => step.min(first.abs() / 10.0),
        _ => step,
    };
    let decimals = decimals_for_step(step);
    raw.into_iter()
        .map(|value| ValueTick {
            value,
            y: scale.value_to_y(value),
            label: if compact_volume {
                format_volume(value)
            } else if let Some(pct) = scale.percent(value) {
                format_percent(pct, decimals)
            } else {
                format_number(value, decimals)
            },
        })
        .collect()
}

/// A change in percent with its sign: `+12.5%`, `-3%`, `0%`.
pub fn format_percent(value: f64, decimals: usize) -> String {
    let text = format_number(value, decimals);
    if text.parse::<f64>().is_ok_and(|shown| shown > 0.0) {
        format!("+{text}%")
    } else {
        format!("{text}%")
    }
}

fn decimals_for_step(step: f64) -> usize {
    if !step.is_finite() || step <= 0.0 {
        return 2;
    }
    let exp = step.log10().floor() as i32;
    if exp < 0 { (-exp).min(6) as usize } else { 0 }
}

fn format_number(value: f64, decimals: usize) -> String {
    let v = if value == 0.0 { 0.0 } else { value };
    format!("{v:.decimals$}")
}

fn format_volume(value: f64) -> String {
    let abs = value.abs();
    if abs >= 1_000_000_000.0 {
        format!("{:.2}B", value / 1_000_000_000.0)
    } else if abs >= 1_000_000.0 {
        format!("{:.2}M", value / 1_000_000.0)
    } else if abs >= 1_000.0 {
        format!("{:.1}K", value / 1_000.0)
    } else {
        format!("{value:.0}")
    }
}

fn build_polyline(
    kind: SeriesKind,
    values: &[Option<f64>],
    visible: &Range<usize>,
    viewport: &Viewport,
    plot_width: f32,
    scale: &Scale,
) -> Polyline {
    Polyline {
        kind,
        segments: segments(values, visible, viewport, plot_width, scale),
    }
}

/// The visible values as runs of points, broken where a value is missing.
fn segments(
    values: &[Option<f64>],
    visible: &Range<usize>,
    viewport: &Viewport,
    plot_width: f32,
    scale: &Scale,
) -> Vec<Vec<Point>> {
    let mut segments: Vec<Vec<Point>> = Vec::new();
    let mut current: Vec<Point> = Vec::new();

    for i in visible.clone() {
        if let Some(val) = values.get(i).copied().flatten() {
            current.push(Point {
                x: viewport.index_to_x(i, plot_width),
                y: scale.value_to_y(val),
            });
        } else if !current.is_empty() {
            segments.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        segments.push(current);
    }
    segments
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_bars() -> Vec<Bar> {
        let mut bars = Vec::new();
        for i in 0..40 {
            let day = (i % 28) + 1;
            let month = 1 + (i / 28);
            let base = 100.0 + (i as f64) * 0.8 + ((i as f64) * 0.5).sin() * 3.0;
            let close_only = i == 15 || i == 25;
            bars.push(Bar {
                date: format!("2026-{month:02}-{day:02}"),
                open: if close_only { None } else { Some(base - 0.5) },
                high: if close_only { None } else { Some(base + 1.5) },
                low: if close_only { None } else { Some(base - 1.5) },
                close: base + if i % 2 == 0 { 0.6 } else { -0.6 },
                volume: if i == 20 {
                    None
                } else {
                    Some(10_000.0 + (i as f64) * 1_500.0)
                },
            });
        }
        bars
    }

    fn fixed_measure(text: &str) -> f32 {
        text.len() as f32 * 7.0
    }

    #[test]
    fn compared_lines_start_at_the_first_visible_close_and_fit_the_axis() {
        let bars: Vec<Bar> = (1..=10)
            .map(|d| Bar {
                date: format!("2026-12-{d:02}"),
                open: None,
                high: None,
                low: None,
                close: 100.0 + d as f64,
                volume: None,
            })
            .collect();
        // Starts on the 3rd, shut on the 8th, and has no close yet for the 10th; doubles from the 6th to the 9th.
        let other = [3, 4, 5, 6, 7, 9].map(|d| {
            let close = if d == 9 {
                60.0
            } else {
                30.0 + (d == 7) as u8 as f64 * 3.0
            };
            (format!("2026-12-{d:02}"), close)
        });
        let closes = crate::core::kline::compare_closes(&bars, &other);
        assert_eq!(closes[1], None);
        assert_eq!(closes[7], Some(33.0));
        assert_eq!(closes[9], None);

        // The last five bars: the 6th to the 10th.
        let vp = Viewport::fit_last(bars.len(), 5, 100.0);
        let frame = layout_compared(
            &bars,
            &vp,
            &[],
            &[],
            &[closes],
            Size {
                width: 100.0,
                height: 200.0,
            },
            &LayoutOptions {
                right_axis_padding: 0.0,
                price_scale: PriceScale::Percent,
                ..Default::default()
            },
            &|label| label.len() as f32,
        );
        assert_eq!(frame.visible, 5..10);
        let line = &frame.compares[0];
        let change = |i: usize| line.change(i).map(|v| v.round());
        assert_eq!(
            [
                change(4),
                change(5),
                change(6),
                change(7),
                change(8),
                change(9)
            ],
            [None, Some(0.0), Some(10.0), Some(10.0), Some(100.0), None]
        );
        // The axis fits the last price's own label.
        assert!(frame.right_axis_width >= "+4.72%".len() as f32);
        // The line at +100% stands where the percent axis reads +100%, inside the pane.
        let top = line.segments[0].last().unwrap().y;
        assert!(top >= frame.main.rect.y);
        let value = frame.main.scale.y_to_value(top);
        assert!((frame.main.scale.percent(value).unwrap() - 100.0).abs() < 0.1);
    }

    #[test]
    fn layout_allocates_only_requested_panes_and_visible_candles() {
        let bars = sample_bars();
        let vp = Viewport::fit_last(bars.len(), 20, 400.0);
        let opts = LayoutOptions {
            show_volume: false,
            show_close_line: true,
            ..Default::default()
        };

        let frame = layout(
            &bars,
            &vp,
            &[Indicator::Ma(5)],
            &[],
            Size {
                width: 460.0,
                height: 320.0,
            },
            &opts,
            &fixed_measure,
        );

        // Only main pane asked for: occupies full height above date axis.
        assert!(frame.volume.is_none());
        assert!(frame.indicators.is_empty());
        assert!((frame.main.rect.height - (320.0 - opts.date_axis_height)).abs() < 1e-3);

        // Right axis width equals widest tick label + padding.
        let expected_w = frame
            .main
            .ticks
            .iter()
            .map(|t| fixed_measure(&t.label))
            .fold(0.0_f32, f32::max)
            + opts.right_axis_padding;
        assert!((frame.right_axis_width - expected_w).abs() < 1e-3);

        // Candles cover visible range only; close-only bar 25 is flagged with no wick.
        assert_eq!(frame.candles.len(), frame.visible.len());
        assert!(frame.visible.len() < bars.len());
        let c25 = frame
            .candles
            .iter()
            .find(|c| c.index == 25)
            .expect("bar 25 visible");
        assert!(c25.close_only);
        assert_eq!(c25.wick, None);
        assert_eq!(c25.direction, None);
        assert_eq!(c25.body.0, c25.body.1);

        // Close line emitted when requested and matches visible bar count.
        let close_line = frame.close_line.as_ref().expect("close line");
        assert_eq!(close_line.len(), frame.visible.len());

        // Last price reflects final bar.
        let lp = frame.last_price.expect("last price");
        assert_eq!(lp.value, bars.last().unwrap().close);
        assert!((lp.y - frame.main.scale.value_to_y(lp.value)).abs() < 1e-4);
    }

    #[test]
    fn price_studies_overlay_the_candles_and_sar_draws_dots() {
        let bars = sample_bars();
        let vp = Viewport::fit_all(bars.len(), 500.0);
        let mut indicators = Vec::new();
        for name in [
            IndicatorName::Sma,
            IndicatorName::Bbi,
            IndicatorName::Sar,
            IndicatorName::Avp,
        ] {
            indicators.extend(name.expand(&[]));
        }
        let frame = layout(
            &bars,
            &vp,
            &indicators,
            &[],
            Size {
                width: 560.0,
                height: 300.0,
            },
            &LayoutOptions::default(),
            &fixed_measure,
        );
        assert!(frame.indicators.is_empty());
        let labels: Vec<String> = frame.overlays.iter().map(|p| p.kind.label()).collect();
        assert_eq!(labels, ["SMA", "BBI", "SAR", "AVP"]);
        let dots: Vec<bool> = frame.overlays.iter().map(|p| p.kind.is_dots()).collect();
        assert_eq!(dots, [false, false, true, false]);
        // SAR has a value from the first bar on, and every one is read out.
        assert_eq!(frame.overlays[2].segments.concat().len(), bars.len());
        let readout = frame.readout(bars.len() - 1).expect("last bar");
        assert_eq!(
            readout
                .indicators
                .iter()
                .filter(|v| v.value.is_some())
                .count(),
            4
        );
    }

    #[test]
    fn sub_pane_studies_get_a_pane_each_and_ao_a_histogram_by_trend() {
        let bars = sample_bars();
        let vp = Viewport::fit_all(bars.len(), 500.0);
        let mut indicators = Vec::new();
        for (name, params) in [
            (IndicatorName::Wr, &[6.0, 10.0][..]),
            (IndicatorName::Dmi, &[5.0, 3.0][..]),
            (IndicatorName::Ao, &[3.0, 8.0][..]),
        ] {
            indicators.extend(name.expand(params));
        }
        let frame = layout(
            &bars,
            &vp,
            &indicators,
            &[],
            Size {
                width: 560.0,
                height: 600.0,
            },
            &LayoutOptions::default(),
            &fixed_measure,
        );
        let families: Vec<_> = frame.indicators.iter().map(|p| p.family).collect();
        assert_eq!(
            families,
            [
                SubPaneFamily::Study(IndicatorName::Wr),
                SubPaneFamily::Study(IndicatorName::Dmi),
                SubPaneFamily::Study(IndicatorName::Ao),
            ]
        );
        let labels = |k: usize| -> Vec<String> {
            frame.indicators[k]
                .lines
                .iter()
                .map(|p| p.kind.label())
                .collect()
        };
        assert_eq!(labels(0), ["WR6", "WR10"]);
        assert_eq!(labels(1), ["PDI", "MDI", "ADX", "ADXR"]);
        assert!(frame.indicators[0].histogram.is_empty());
        assert_eq!(frame.indicators[0].zero_y, None);
        // AO draws bars from a zero line, colored by whether each rose from the one before.
        let ao = &frame.indicators[2];
        assert!(ao.lines.is_empty());
        assert_eq!(ao.histogram.len(), bars.len() - 7);
        assert!(ao.zero_y.is_some());
        let values = match &compute(&bars, indicators[2]) {
            IndicatorOutput::Study(lines) => lines[0].clone(),
            other => panic!("{other:?}"),
        };
        for pair in ao.histogram.windows(2) {
            let (prev, cur) = (
                values[pair[0].index].unwrap(),
                values[pair[1].index].unwrap(),
            );
            let rising = if cur > prev {
                Sign::Positive
            } else {
                Sign::Negative
            };
            assert_eq!(pair[1].sign, rising);
        }
        let readout = frame.readout(bars.len() - 1).expect("last bar");
        let names: Vec<String> = readout.indicators.iter().map(|v| v.kind.label()).collect();
        assert_eq!(names, ["WR6", "WR10", "PDI", "MDI", "ADX", "ADXR", "AO"]);
    }

    #[test]
    fn overlay_polylines_split_across_warmup_gaps() {
        let bars = sample_bars();
        // Fit all 40 bars so MA20 warms up during bars 0..19 (None) and starts at bar 19.
        let vp = Viewport::fit_all(bars.len(), 500.0);
        let opts = LayoutOptions::default();

        let frame = layout(
            &bars,
            &vp,
            &[Indicator::Ma(20), Indicator::default_boll()],
            &[],
            Size {
                width: 560.0,
                height: 300.0,
            },
            &opts,
            &fixed_measure,
        );

        let ma20 = frame
            .overlays
            .iter()
            .find(|p| p.kind == SeriesKind::Ma(20))
            .expect("MA20");
        assert_eq!(ma20.segments.len(), 1);
        assert_eq!(ma20.segments[0].len(), 21); // indices 19..40

        // Also test build_polyline with an interior gap directly.
        let vals = vec![
            Some(10.0),
            Some(11.0),
            None,
            Some(12.0),
            Some(13.0),
            Some(14.0),
        ];
        let scale = Scale::new(9.0, 15.0, 0.0, 100.0);
        let poly = build_polyline(SeriesKind::Ma(2), &vals, &(0..6), &vp, 500.0, &scale);
        assert_eq!(poly.segments.len(), 2);
        assert_eq!(poly.segments[0].len(), 2);
        assert_eq!(poly.segments[1].len(), 3);
    }

    #[test]
    fn legend_heights_keep_each_panes_data_and_ticks_below_its_legend() {
        let bars = sample_bars();
        let vp = Viewport::fit_all(bars.len(), 500.0);
        let opts = LayoutOptions {
            show_volume: true,
            main_legend_height: 34.0,
            sub_legend_height: 16.0,
            ..Default::default()
        };
        let inds = [
            Indicator::Ma(5),
            Indicator::VolMa(5),
            Indicator::default_macd(),
        ];
        let size = Size {
            width: 560.0,
            height: 420.0,
        };
        let frame = layout(&bars, &vp, &inds, &[], size, &opts, &fixed_measure);

        let main_top = frame.main.rect.y + 34.0;
        assert!(frame.main.ticks.iter().all(|t| t.y >= main_top - 1e-3));
        for candle in &frame.candles {
            let (top, _) = candle.wick.unwrap_or(candle.body);
            assert!(
                top.min(candle.body.0) >= main_top - 1e-3,
                "a candle reaches into the legend"
            );
        }
        let vol = frame.volume.as_ref().expect("volume pane");
        assert!(
            vol.bars
                .iter()
                .all(|b| b.top >= vol.pane.rect.y + 16.0 - 1e-3)
        );
        let ind = frame.indicators.first().expect("indicator pane");
        assert!(
            ind.pane
                .ticks
                .iter()
                .all(|t| t.y >= ind.pane.rect.y + 16.0 - 1e-3)
        );
    }

    #[test]
    fn volume_and_macd_panes_and_readout() {
        let bars = sample_bars();
        let vp = Viewport::fit_all(bars.len(), 500.0);
        let opts = LayoutOptions {
            show_volume: true,
            ..Default::default()
        };
        let inds = [
            Indicator::Ma(5),
            Indicator::VolMa(5),
            Indicator::default_macd(),
        ];

        let frame = layout(
            &bars,
            &vp,
            &inds,
            &[],
            Size {
                width: 560.0,
                height: 420.0,
            },
            &opts,
            &fixed_measure,
        );

        // All three panes allocated with 0.70 / 0.15 / 0.15 ratio.
        let vol = frame.volume.as_ref().expect("volume pane");
        let ind = frame.indicators.first().expect("indicator pane");
        assert!(frame.main.rect.height > vol.pane.rect.height * 4.0);
        assert!((vol.pane.rect.height - ind.pane.rect.height).abs() < 1e-2);
        // Bar 20 has volume == None, so 39 volume bars are emitted out of 40.
        assert_eq!(vol.bars.len(), 39);
        assert_eq!(vol.overlays.len(), 1);

        // MACD pane has DIF + DEA lines, zero baseline, and signed histogram bars (bars 33..40 => 7 bars).
        assert_eq!(ind.lines.len(), 2);
        assert!(ind.zero_y.is_some());
        assert_eq!(ind.histogram.len(), 7);
        for h in &ind.histogram {
            assert!(h.top <= h.bottom);
            let zy = ind.zero_y.unwrap();
            match h.sign {
                Sign::Positive => assert!((h.bottom - zy).abs() < 1e-4),
                Sign::Negative => assert!((h.top - zy).abs() < 1e-4),
                Sign::Zero => assert!((h.top - zy).abs() < 1e-4 && (h.bottom - zy).abs() < 1e-4),
            }
        }

        // Readout for bar 0 has None change; bar 39 has exact change and all indicator series.
        let r0 = readout(&frame, 0).expect("bar 0 readout");
        assert_eq!(r0.change, None);
        assert_eq!(r0.change_pct, None);
        assert!(r0.indicators.iter().all(|v| v.value.is_none()));

        let r39 = readout(&frame, 39).expect("bar 39 readout");
        let expected_diff = bars[39].close - bars[38].close;
        assert!((r39.change.unwrap() - expected_diff).abs() < 1e-12);
        assert!((r39.change_pct.unwrap() - (expected_diff / bars[38].close * 100.0)).abs() < 1e-12);
        assert!(
            r39.indicators
                .iter()
                .any(|v| v.kind == SeriesKind::Ma(5) && v.value.is_some())
        );
        assert!(
            r39.indicators
                .iter()
                .any(|v| v.kind == SeriesKind::MacdHistogram && v.value.is_some())
        );
        assert_eq!(readout(&frame, 40), None);
    }

    #[test]
    fn series_panes_stack_under_volume_and_share_the_bars_x() {
        let bars = sample_bars();
        let vp = Viewport::fit_all(bars.len(), 500.0);
        let opts = LayoutOptions {
            show_volume: true,
            ..Default::default()
        };
        // Funding flips sign and has a gap; open interest is a level far from zero.
        let funding: Vec<Option<f64>> = (0..bars.len())
            .map(|i| (i != 7).then_some((i as f64 - 20.0) * 1e-5))
            .collect();
        let open_interest: Vec<Option<f64>> = (0..bars.len())
            .map(|i| (i != 30).then_some(5_000_000.0 + i as f64 * 10_000.0))
            .collect();
        let series = [
            PaneSeries {
                style: SeriesStyle::Diverging,
                values: funding.clone(),
            },
            PaneSeries {
                style: SeriesStyle::Line,
                values: open_interest,
            },
        ];
        let size = Size {
            width: 560.0,
            height: 500.0,
        };
        let frame = layout(&bars, &vp, &[], &series, size, &opts, &fixed_measure);

        // 0.70 / 0.15 / 0.15 / 0.15 of the height left after the date axis and three gaps, top to bottom.
        let usable = 500.0 - opts.date_axis_height - 3.0 * opts.pane_gap;
        let unit = usable / 1.15;
        let volume = &frame.volume.as_ref().expect("volume pane").pane;
        let [funding_pane, oi_pane] = &frame.series[..] else {
            panic!("two series panes");
        };
        assert!((frame.main.rect.height - unit * 0.70).abs() < 1e-2);
        for pane in [volume, &funding_pane.pane, &oi_pane.pane] {
            assert!((pane.rect.height - unit * 0.15).abs() < 1e-2);
        }
        assert!((funding_pane.pane.rect.y - (volume.rect.bottom() + opts.pane_gap)).abs() < 1e-3);
        assert!(
            (oi_pane.pane.rect.y - (funding_pane.pane.rect.bottom() + opts.pane_gap)).abs() < 1e-3
        );
        assert_eq!(frame.panes().count(), 4);

        // Diverging bars stand on a zero line inside the pane; the gap draws no bar.
        let zero = funding_pane.zero_y.expect("zero line");
        assert!(zero > funding_pane.pane.rect.y && zero < funding_pane.pane.rect.bottom());
        assert_eq!(funding_pane.bars.len(), bars.len() - 1);
        for bar in &funding_pane.bars {
            let candle = &frame.candles[bar.index];
            assert!(
                (bar.x - candle.x).abs() < 1e-4,
                "the panes share the bars' x"
            );
            match bar.sign {
                Sign::Positive => assert!((bar.bottom - zero).abs() < 1e-4 && bar.top < zero),
                Sign::Negative => assert!((bar.top - zero).abs() < 1e-4 && bar.bottom > zero),
                Sign::Zero => assert_eq!((bar.top, bar.bottom), (zero, zero)),
            }
        }

        // A line pane spans its values, not zero, and breaks at the gap.
        assert_eq!(oi_pane.zero_y, None);
        assert!(oi_pane.pane.scale.min > 4_000_000.0);
        assert_eq!(oi_pane.line.len(), 2);
        assert!(oi_pane.pane.ticks.iter().all(|t| t.label.ends_with('M')));

        let r = frame.readout(25).expect("bar 25");
        assert_eq!(r.series, vec![funding[25], Some(5_250_000.0)]);
    }

    #[test]
    fn continuous_session_ticks_fall_on_the_clock() {
        let bars: Vec<Bar> = (0..48)
            .map(|h| Bar {
                date: format!("2026-12-{:02}T{:02}:00:00Z", 4 + h / 24, h % 24),
                open: Some(100.0),
                high: Some(101.0),
                low: Some(99.0),
                close: 100.5,
                volume: None,
            })
            .collect();
        let vp = Viewport::fit_all(bars.len(), 480.0);
        let opts = LayoutOptions {
            session: Session::Continuous,
            ..Default::default()
        };
        let size = Size {
            width: 560.0,
            height: 300.0,
        };
        let frame = layout(&bars, &vp, &[], &[], size, &opts, &fixed_measure);
        let midnight = 24;
        assert!(
            frame
                .date_ticks
                .iter()
                .any(|t| t.index == midnight && t.kind == DateTickKind::Day)
        );
        assert!(
            frame
                .date_ticks
                .iter()
                .any(|t| t.kind == DateTickKind::Time)
        );
    }

    #[test]
    fn each_indicator_family_gets_its_own_pane_in_order() {
        let bars = sample_bars();
        let vp = Viewport::fit_all(bars.len(), 500.0);
        let size = Size {
            width: 560.0,
            height: 480.0,
        };
        let mut indicators = vec![Indicator::Rsi(6), Indicator::default_macd()];
        indicators.extend(Indicator::default_ma());
        indicators.push(Indicator::Rsi(12));
        indicators.push(Indicator::default_kdj());
        // A second MACD adds nothing: its lines are already in the MACD pane.
        indicators.push(Indicator::default_macd());
        let opts = LayoutOptions {
            show_volume: true,
            ..LayoutOptions::default()
        };
        let frame = layout(&bars, &vp, &indicators, &[], size, &opts, &fixed_measure);

        let families: Vec<_> = frame.indicators.iter().map(|p| p.family).collect();
        assert_eq!(
            families,
            [SubPaneFamily::Rsi, SubPaneFamily::Macd, SubPaneFamily::Kdj]
        );
        assert_eq!(frame.indicators[0].lines.len(), 2);
        assert_eq!(frame.indicators[1].lines.len(), 2);
        assert!(!frame.indicators[1].histogram.is_empty());
        assert_eq!(frame.indicators[2].lines.len(), 3);
        assert_eq!(frame.overlays.len(), 4);

        // The panes stack top to bottom under the volume without overlapping, and every pane is the same height.
        let panes: Vec<_> = frame.panes().map(|p| p.rect).collect();
        assert_eq!(panes.len(), 5);
        for pair in panes.windows(2) {
            assert!(pair[0].bottom() <= pair[1].y + 1e-3);
        }
        let heights: Vec<f32> = frame
            .indicators
            .iter()
            .map(|p| p.pane.rect.height)
            .collect();
        assert!(heights.windows(2).all(|h| (h[0] - h[1]).abs() < 1e-3));

        // The readout carries every line of every pane, MACD's histogram included.
        let r = frame.readout(bars.len() - 1).expect("readout");
        assert_eq!(r.indicators.len(), 4 + 2 + 3 + 3);
    }

    #[test]
    fn rsi_kdj_subpanes_and_empty_inputs() {
        let bars = sample_bars();
        let vp = Viewport::fit_all(bars.len(), 500.0);
        let opts = LayoutOptions::default();

        // Multiple RSI lines share the single indicator pane with no histogram.
        let rsi_frame = layout(
            &bars,
            &vp,
            &Indicator::default_rsi(),
            &[],
            Size {
                width: 560.0,
                height: 340.0,
            },
            &opts,
            &fixed_measure,
        );
        let rsi_pane = rsi_frame.indicators.first().expect("RSI pane");
        assert_eq!(rsi_pane.lines.len(), 3);
        assert!(rsi_pane.histogram.is_empty());
        assert_eq!(rsi_pane.zero_y, None);

        // KDJ puts K, D, J lines in the indicator pane.
        let kdj_frame = layout(
            &bars,
            &vp,
            &[Indicator::default_kdj()],
            &[],
            Size {
                width: 560.0,
                height: 340.0,
            },
            &opts,
            &fixed_measure,
        );
        let kdj_pane = kdj_frame.indicators.first().expect("KDJ pane");
        assert_eq!(kdj_pane.lines.len(), 3);
        assert!(kdj_pane.histogram.is_empty());

        // Empty bars and zero size degrade cleanly without panics.
        let empty = layout(
            &[],
            &vp,
            &[],
            &[],
            Size {
                width: 0.0,
                height: 0.0,
            },
            &opts,
            &fixed_measure,
        );
        assert!(empty.candles.is_empty());
        assert_eq!(empty.last_price, None);
        assert_eq!(empty.readout(0), None);
    }

    fn frame_with(chart_type: ChartType, price_scale: PriceScale) -> (Vec<Bar>, Frame) {
        let bars = sample_bars();
        let vp = Viewport::fit_last(bars.len(), 20, 400.0);
        let opts = LayoutOptions {
            chart_type,
            price_scale,
            ..Default::default()
        };
        let frame = layout(
            &bars,
            &vp,
            &[Indicator::Ma(5)],
            &[],
            Size {
                width: 460.0,
                height: 320.0,
            },
            &opts,
            &fixed_measure,
        );
        (bars, frame)
    }

    #[test]
    fn heikin_ashi_candles_draw_the_smoothed_bars_and_keep_the_real_last_price() {
        let (bars, frame) = frame_with(ChartType::HeikinAshi, PriceScale::Linear);
        let ha = heikin_ashi(&bars);
        assert_eq!(frame.chart_type, ChartType::HeikinAshi);
        let candle = frame.candles.last().expect("a candle");
        let bar = &ha[candle.index];
        let scale = frame.main.scale;
        let top = scale.value_to_y(bar.open.unwrap().max(bar.close));
        assert!((candle.body.0 - top).abs() < 1e-3);
        assert_eq!(candle.direction, bar.direction());
        let last = frame.last_price.expect("last price");
        assert_eq!(last.value, bars.last().unwrap().close);
        assert!(frame.close_line.is_none());
    }

    #[test]
    fn line_and_area_charts_carry_the_close_line_and_keep_the_candles() {
        for chart_type in [ChartType::Line, ChartType::Area] {
            let (_, frame) = frame_with(chart_type, PriceScale::Linear);
            let line = frame.close_line.as_ref().expect("close line");
            assert_eq!(line.len(), frame.visible.len());
            assert_eq!(frame.candles.len(), frame.visible.len());
        }
    }

    #[test]
    fn log_and_percent_price_scales_reach_the_main_pane_only() {
        let (_, log) = frame_with(ChartType::Candle, PriceScale::Log);
        assert_eq!(log.main.scale.mode, ScaleMode::Log);
        for tick in &log.main.ticks {
            assert!((log.main.scale.value_to_y(tick.value) - tick.y).abs() < 1e-3);
        }

        let (bars, pct) = frame_with(ChartType::Candle, PriceScale::Percent);
        let base = bars[pct.visible.start].close;
        assert_eq!(pct.main.scale.mode, ScaleMode::Percent { base });
        assert!(pct.main.ticks.iter().all(|t| t.label.ends_with('%')));
        assert!(
            pct.main
                .ticks
                .iter()
                .filter(|t| t.value > base * 1.0001)
                .all(|t| t.label.starts_with('+'))
        );
        let (_, linear) = frame_with(ChartType::Candle, PriceScale::Linear);
        // Same heights as linear; only the labels change (and with them the axis width).
        for candle in &pct.candles {
            let twin = linear.candles.iter().find(|c| c.index == candle.index);
            assert_eq!(
                twin.map(|c| (c.body, c.wick)),
                Some((candle.body, candle.wick))
            );
        }
    }

    #[test]
    fn percent_labels_carry_their_sign() {
        assert_eq!(format_percent(12.5, 1), "+12.5%");
        assert_eq!(format_percent(-3.0, 0), "-3%");
        assert_eq!(format_percent(0.0, 2), "0.00%");
    }
}
