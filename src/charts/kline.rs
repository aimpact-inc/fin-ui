//! `<KLine data={bars} />`: paints [`crate::core::kline`]'s [`Frame`] on native canvases and turns pointer, wheel, pinch,
//! touch and key events into [`GestureRecognizer`] input. All per-frame work runs in Rust.
//!
//! Colors come from the app's classes: each canvas sits in a view with one of the class props, and paints with that
//! view's `fill-*` / `stroke-*` (`fill_style_from_view`). Text (axes, legend, crosshair tags) is ordinary NSH text, so it
//! takes the app's font, CJK fallback and text classes.

use std::{cell::RefCell, rc::Rc, time::Duration};

use nsh_core::{
    AccessibilityValue, PanActivation, SvgPaint, TouchEvent, TouchPhase,
    element::{RowText, Rows},
    prelude::*,
    time::{Instant, now},
};

use crate::base::Locale;
use crate::cards::data::{liquidation_bands, liquidation_size_text};
use crate::cards::spec::{KLineMarker, LiquidationLevels, SignalSide};
use crate::core::book::visible_bands;
use crate::core::kline::drawing::{
    self, Anchor, Drawing, DrawingGeometry, DrawingKind, LabelAlign, Placement, Shape,
};
use crate::core::kline::editor::{self, Editor, Outcome};
use crate::core::kline::{
    self, Action, Bar, Candle, ChartData, ChartType, DateTickKind, Direction, Fling, Frame,
    GestureRecognizer, Indicator, IndicatorName, InputEvent, Key, LayoutOptions, PaneRatios,
    PaneSeries, Point as CorePoint, Polyline, PriceScale, Readout, Rect, Scale, SeriesChange,
    SeriesStyle, Session, Sign, SubPaneFamily, UtcDateTime, Viewport, bars_from_columns,
    compare_closes, layout_data, marker_bar, readout, series_from_columns,
};

mod marks;
mod profile;
pub mod tape;
pub mod toolbar;
mod tools;
pub mod view;
pub mod watchlist;

/// The bars shown when the data first arrives (fewer when the chart is narrow).
const INITIAL_BARS: usize = 90;
/// The font the axis labels are measured with: `text_xs`'s size; the text views draw in the app's own font at it.
const LABEL_FONT: &str = "12px sans-serif";
/// The height of one legend line (`text_xs`), in points.
const LEGEND_LINE: f32 = 16.0;
/// Below this width a daily OHLC readout can run into the price axis.
const WIDE_CHART: f32 = 480.0;

fn session_height(width: f32, height: f32) -> f32 {
    if width < WIDE_CHART && height >= 300.0 {
        LEGEND_LINE * 2.0
    } else {
        LEGEND_LINE
    }
}
/// A tag's horizontal padding (`px-1` in the usual `tagClass`), in points, for placing it and clearing labels under it.
const TAG_PAD: f32 = 4.0;
/// A frame of the fling's animation.
const FRAME: Duration = Duration::from_millis(16);
/// The line slots a chart colors with `seriesClasses`.
const SERIES_SLOTS: usize = 6;
/// The compared instruments a chart draws.
const COMPARE_SLOTS: usize = 4;

/// The overlay drawn on the price pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KLineOverlay {
    /// Moving averages 5, 10, 20, 60.
    #[default]
    Ma,
    /// Exponential moving averages 6, 12, 20.
    Ema,
    /// Bollinger bands 20, 2.
    Boll,
    /// No overlay.
    None,
}

/// The indicator drawn in its own pane under the volume.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KLineIndicator {
    /// No indicator pane.
    #[default]
    None,
    /// MACD 12, 26, 9.
    Macd,
    /// RSI 6, 12, 24.
    Rsi,
    /// KDJ 9, 3, 3.
    Kdj,
}

/// An indicator by name, for [`KLineIndicatorSpec`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KLineStudy {
    /// Moving averages over the price; params are the periods (default 5, 10, 20, 60).
    #[default]
    Ma,
    /// Exponential moving averages over the price; params are the periods (default 6, 12, 20).
    Ema,
    /// KLineChart's weighted moving average over the price; params are the period and the weight (default 12, 2).
    Sma,
    /// Bollinger bands over the price; params are the period and the multiplier (default 20, 2).
    Boll,
    /// The bull and bear index over the price, the mean of four moving averages; params are the four periods
    /// (default 3, 6, 12, 24).
    Bbi,
    /// Parabolic SAR, a dot per bar over the price; params are the start, step and largest acceleration in percent
    /// (default 2, 2, 20).
    Sar,
    /// The average price since the first bar, weighted by volume, over the price; takes no params.
    Avp,
    /// MACD in its own pane; params are the short, long and signal periods (default 12, 26, 9).
    Macd,
    /// RSI in its own pane; params are the periods (default 6, 12, 24).
    Rsi,
    /// KDJ in its own pane; params are the period and the K and D smoothing (default 9, 3, 3).
    Kdj,
    /// Bias from the moving average in its own pane, one line per period; params are the periods (default 6, 12, 24).
    Bias,
    /// BR and AR in their own pane; param is the period (default 26).
    Brar,
    /// The commodity channel index in its own pane; param is the period (default 20).
    Cci,
    /// PDI, MDI, ADX and ADXR in their own pane; params are the period and the ADX period (default 14, 6).
    Dmi,
    /// The energy ratio CR and four shifted averages in their own pane; params are the period and the four average
    /// periods (default 26, 10, 20, 40, 60).
    Cr,
    /// The psychological line and its average in their own pane; params are the period and the average period
    /// (default 12, 6).
    Psy,
    /// The gap between two moving averages and its average in their own pane; params are the short, long and average
    /// periods (default 10, 50, 10).
    Dma,
    /// TRIX and its average in their own pane; params are the period and the average period (default 12, 9).
    Trix,
    /// On-balance volume and its average in their own pane; param is the average period (default 30).
    Obv,
    /// The volume ratio and its average in their own pane; params are the period and the average period (default 26, 6).
    Vr,
    /// Williams %R in its own pane, one line per period; params are the periods (default 6, 10, 14).
    Wr,
    /// Momentum and its average in their own pane; params are the period and the average period (default 12, 6).
    Mtm,
    /// Ease of movement and its average in their own pane; params are the period and the average period (default 14, 9).
    Emv,
    /// The awesome oscillator, a histogram in its own pane; params are the short and long periods (default 5, 34).
    Ao,
    /// The rate of change and its average in their own pane; params are the period and the average period (default 12, 6).
    Roc,
    /// The price and volume trend in its own pane; takes no params.
    Pvt,
    /// Volume averages on the volume pane; params are the periods (default 5, 10).
    Vol,
}

impl KLineStudy {
    /// The core indicator this names.
    pub(crate) fn name(self) -> IndicatorName {
        match self {
            Self::Ma => IndicatorName::Ma,
            Self::Ema => IndicatorName::Ema,
            Self::Sma => IndicatorName::Sma,
            Self::Boll => IndicatorName::Boll,
            Self::Bbi => IndicatorName::Bbi,
            Self::Sar => IndicatorName::Sar,
            Self::Avp => IndicatorName::Avp,
            Self::Macd => IndicatorName::Macd,
            Self::Rsi => IndicatorName::Rsi,
            Self::Kdj => IndicatorName::Kdj,
            Self::Bias => IndicatorName::Bias,
            Self::Brar => IndicatorName::Brar,
            Self::Cci => IndicatorName::Cci,
            Self::Dmi => IndicatorName::Dmi,
            Self::Cr => IndicatorName::Cr,
            Self::Psy => IndicatorName::Psy,
            Self::Dma => IndicatorName::Dma,
            Self::Trix => IndicatorName::Trix,
            Self::Obv => IndicatorName::Obv,
            Self::Vr => IndicatorName::Vr,
            Self::Wr => IndicatorName::Wr,
            Self::Mtm => IndicatorName::Mtm,
            Self::Emv => IndicatorName::Emv,
            Self::Ao => IndicatorName::Ao,
            Self::Roc => IndicatorName::Roc,
            Self::Pvt => IndicatorName::Pvt,
            Self::Vol => IndicatorName::VolMa,
        }
    }

    /// The prop value naming `name`.
    pub(crate) fn of(name: IndicatorName) -> Self {
        match name {
            IndicatorName::Ma => Self::Ma,
            IndicatorName::Ema => Self::Ema,
            IndicatorName::Sma => Self::Sma,
            IndicatorName::Boll => Self::Boll,
            IndicatorName::Bbi => Self::Bbi,
            IndicatorName::Sar => Self::Sar,
            IndicatorName::Avp => Self::Avp,
            IndicatorName::Macd => Self::Macd,
            IndicatorName::Rsi => Self::Rsi,
            IndicatorName::Kdj => Self::Kdj,
            IndicatorName::Bias => Self::Bias,
            IndicatorName::Brar => Self::Brar,
            IndicatorName::Cci => Self::Cci,
            IndicatorName::Dmi => Self::Dmi,
            IndicatorName::Cr => Self::Cr,
            IndicatorName::Psy => Self::Psy,
            IndicatorName::Dma => Self::Dma,
            IndicatorName::Trix => Self::Trix,
            IndicatorName::Obv => Self::Obv,
            IndicatorName::Vr => Self::Vr,
            IndicatorName::Wr => Self::Wr,
            IndicatorName::Mtm => Self::Mtm,
            IndicatorName::Emv => Self::Emv,
            IndicatorName::Ao => Self::Ao,
            IndicatorName::Roc => Self::Roc,
            IndicatorName::Pvt => Self::Pvt,
            IndicatorName::VolMa => Self::Vol,
        }
    }
}

/// One indicator the chart draws, with its parameters.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct KLineIndicatorSpec {
    /// Which indicator.
    pub name: KLineStudy,
    /// Its parameters, KLineChart's `calcParams`: periods, or the fixed list the name takes. Left out or empty, the
    /// defaults; a period that is not a whole number of at least 1, or a missing fixed parameter, takes its default.
    pub params: Option<Vec<f64>>,
}

/// How the bars are keyed in time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KLineSession {
    /// One bar per trading session, `date` as `YYYY-MM-DD`; closed days take no slot.
    #[default]
    Trading,
    /// A market that never closes, such as crypto: `date` is a UTC timestamp (`2026-12-04T08:00:00Z`) and the axis
    /// reads clock times, in UTC.
    Continuous,
}

/// How the price pane draws the sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KLineChartType {
    /// Filled candlesticks.
    #[default]
    Candle,
    /// Candlesticks with a rising session's body outlined and a falling one's filled.
    HollowCandle,
    /// OHLC bars: a high-low stem with the open ticked left and the close right.
    Ohlc,
    /// A line through the closes, in `lineClass`.
    Line,
    /// A line through the closes filled down to the pane's bottom, in `lineClass`.
    Area,
    /// Heikin-Ashi candlesticks, which smooth the sessions so a run reads as one color. The indicators, the last
    /// price, the legend and the crosshair keep the real prices.
    HeikinAshi,
}

impl KLineChartType {
    pub(crate) fn core(self) -> ChartType {
        match self {
            Self::Candle => ChartType::Candle,
            Self::HollowCandle => ChartType::HollowCandle,
            Self::Ohlc => ChartType::Ohlc,
            Self::Line => ChartType::Line,
            Self::Area => ChartType::Area,
            Self::HeikinAshi => ChartType::HeikinAshi,
        }
    }
}

/// How the price pane's value axis is spaced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KLinePriceScale {
    /// Equal price steps take equal heights.
    #[default]
    Linear,
    /// Equal ratios take equal heights, so a doubling looks the same at any price; a series with a price at or below
    /// zero stays linear.
    Log,
    /// Labelled as the change from the first visible close, in percent; the axis, the last price and the
    /// crosshair's tag read `+12.50%`.
    Percent,
}

impl KLinePriceScale {
    pub(crate) fn core(self) -> PriceScale {
        match self {
            Self::Linear => PriceScale::Linear,
            Self::Log => PriceScale::Log,
            Self::Percent => PriceScale::Percent,
        }
    }
}

/// What a drawing is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KLineDrawingKind {
    /// A segment between two points.
    #[default]
    TrendLine,
    /// A line from its first point through its second, on to the right edge.
    Ray,
    /// A line through two points, across the whole pane.
    ExtendedLine,
    /// A price level across the pane.
    HorizontalLine,
    /// A price level from one session on to the right edge.
    HorizontalRay,
    /// A line down the pane at one session.
    VerticalLine,
    /// Two parallel lines: points one and two draw one, the third sets the other's distance.
    ParallelChannel,
    /// A box between two corners.
    Rectangle,
    /// Fibonacci retracement levels between two points: 100% at the first, 0% at the second.
    FibRetracement,
    /// The change in price and the number of bars between two points.
    PriceRange,
    /// A planned trade: its entry, target and stop, with its reward-to-risk ratio. The gain's side is tinted in
    /// `upClass`, the loss's in `downClass`.
    RiskReward,
    /// A note at one point; `text` is what it says.
    Text,
}

impl KLineDrawingKind {
    pub(crate) fn core(self) -> DrawingKind {
        match self {
            Self::TrendLine => DrawingKind::TrendLine,
            Self::Ray => DrawingKind::Ray,
            Self::ExtendedLine => DrawingKind::ExtendedLine,
            Self::HorizontalLine => DrawingKind::HorizontalLine,
            Self::HorizontalRay => DrawingKind::HorizontalRay,
            Self::VerticalLine => DrawingKind::VerticalLine,
            Self::ParallelChannel => DrawingKind::ParallelChannel,
            Self::Rectangle => DrawingKind::Rectangle,
            Self::FibRetracement => DrawingKind::FibRetracement,
            Self::PriceRange => DrawingKind::PriceRange,
            Self::RiskReward => DrawingKind::RiskReward,
            Self::Text => DrawingKind::Text,
        }
    }

    pub(crate) fn of(kind: DrawingKind) -> Self {
        match kind {
            DrawingKind::TrendLine => Self::TrendLine,
            DrawingKind::Ray => Self::Ray,
            DrawingKind::ExtendedLine => Self::ExtendedLine,
            DrawingKind::HorizontalLine => Self::HorizontalLine,
            DrawingKind::HorizontalRay => Self::HorizontalRay,
            DrawingKind::VerticalLine => Self::VerticalLine,
            DrawingKind::ParallelChannel => Self::ParallelChannel,
            DrawingKind::Rectangle => Self::Rectangle,
            DrawingKind::FibRetracement => Self::FibRetracement,
            DrawingKind::PriceRange => Self::PriceRange,
            DrawingKind::RiskReward => Self::RiskReward,
            DrawingKind::Text => Self::Text,
        }
    }
}

/// Who made a drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KLineDrawingSource {
    /// The reader, with the drawing tools.
    #[default]
    User,
    /// An agent, through `applyKLineDrawingCommand`.
    Agent,
}

impl KLineDrawingSource {
    pub(crate) fn core(self) -> drawing::Source {
        match self {
            Self::User => drawing::Source::User,
            Self::Agent => drawing::Source::Agent,
        }
    }

    pub(crate) fn of(source: drawing::Source) -> Self {
        match source {
            drawing::Source::User => Self::User,
            drawing::Source::Agent => Self::Agent,
        }
    }
}

/// A stretch of sessions, `from` its oldest bar's date to `to` its newest's: what a chart's `onRangeChange` sends, for
/// another chart's `linkedRange`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct KLineRange {
    /// The oldest date.
    pub from: SharedString,
    /// The newest date.
    pub to: SharedString,
}

/// A drawing's point: a bar's `date` and a price.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct KLineDrawingPoint {
    /// The bar's date, exactly as `data` writes it.
    pub date: String,
    /// The price.
    pub price: f64,
}

/// A drawing on the price pane, anchored to its bars' dates so it stays on them as the chart pans, zooms and loads
/// more bars.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct KLineDrawing {
    /// Its id, unique among the chart's drawings.
    pub id: String,
    /// What it is.
    pub kind: KLineDrawingKind,
    /// Its points: one for a level, a vertical line or a note, three for a channel, two for the rest.
    pub points: Vec<KLineDrawingPoint>,
    /// A note's text, or a label by any other drawing's first point.
    #[prop(skip_none)]
    pub text: Option<String>,
    /// Its color: an index into `drawingClasses` (default 0).
    #[prop(skip_none)]
    pub color: Option<f64>,
    /// A locked drawing cannot be changed or removed until it is unlocked.
    #[prop(skip_none)]
    pub locked: Option<bool>,
    /// Who made it (default `user`).
    #[prop(skip_none)]
    pub source: Option<KLineDrawingSource>,
}

impl KLineDrawing {
    /// The core drawing; a color that is not a slot takes slot 0.
    pub(crate) fn core(&self) -> Drawing {
        Drawing {
            id: self.id.clone(),
            kind: self.kind.core(),
            points: self
                .points
                .iter()
                .map(|p| Anchor {
                    date: p.date.clone(),
                    price: p.price,
                })
                .collect(),
            text: self.text.clone(),
            color: self
                .color
                .filter(|c| c.fract() == 0.0 && *c >= 0.0 && *c < drawing::COLOR_SLOTS as f64)
                .map_or(0, |c| c as usize),
            locked: self.locked.unwrap_or(false),
            source: self.source.unwrap_or_default().core(),
        }
    }

    /// The prop value of `d`.
    pub(crate) fn of(d: &Drawing) -> Self {
        Self {
            id: d.id.clone(),
            kind: KLineDrawingKind::of(d.kind),
            points: d
                .points
                .iter()
                .map(|a| KLineDrawingPoint {
                    date: a.date.clone(),
                    price: a.price,
                })
                .collect(),
            text: d.text.clone(),
            color: Some(d.color as f64),
            locked: Some(d.locked),
            source: Some(KLineDrawingSource::of(d.source)),
        }
    }
}

/// How a sub-pane draws its field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KLinePaneKind {
    /// Bars up or down from zero in the rise and fall classes, such as a funding rate.
    #[default]
    Bars,
    /// A line, such as open interest.
    Line,
}

/// A sub-pane under the price for one more field of the rows.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct KLinePaneSpec {
    /// The rows' number field it draws; a row without it draws nothing at that bar.
    pub key: SharedString,
    /// Its name in the pane's legend.
    pub label: SharedString,
    /// Bars from zero by default.
    pub kind: Option<KLinePaneKind>,
}

/// One close of a compared instrument.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct KLineComparePoint {
    /// Its date, written as the chart's own bars write theirs.
    pub date: SharedString,
    /// Its close.
    pub close: f64,
}

/// Another instrument drawn over the price as a line.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct KLineCompare {
    /// Its name in the legend.
    pub name: SharedString,
    /// Its closes, oldest first.
    pub data: Vec<KLineComparePoint>,
}

/// The props of [`KLine`].
#[derive(Debug, Clone, PartialEq, Props)]
#[props(generic)]
pub struct KLineProps {
    /// The sessions, oldest first: `{ date, open, high, low, close, volume }` each, plus the fields `panes` draw.
    /// `open`, `high`, `low` and `volume` may be missing or `null`: a session without all of open, high and low draws
    /// its close only.
    pub data: Prop<Rows>,
    /// How `date` keys the bars: trading sessions (default) or a continuous 24/7 market in UTC.
    #[prop(default)]
    pub session: Prop<KLineSession>,
    /// Sub-panes under the price for more fields of the rows, top to bottom; they pan, zoom and follow the
    /// crosshair with the price.
    #[prop(default)]
    pub panes: Prop<Vec<KLinePaneSpec>>,
    /// The overlay on the price pane (moving averages by default).
    #[prop(default)]
    pub overlay: Prop<KLineOverlay>,
    /// The indicator pane under the volume (none by default).
    #[prop(default)]
    pub indicator: Prop<KLineIndicator>,
    /// Every indicator the chart draws, in place of `overlay`, `indicator` and the volume averages: any number of
    /// price overlays (MA, EMA, BOLL) and of sub-panes (MACD, RSI, KDJ, each family in its own pane, top to bottom
    /// in the order listed), with their parameters. An empty list draws none. Left out, `overlay` and `indicator`
    /// decide.
    pub indicators: Prop<Option<Vec<KLineIndicatorSpec>>>,
    /// Whether the volume pane shows (default true).
    #[prop(default = true)]
    pub volume: Prop<bool>,
    /// How the price pane draws the sessions: candlesticks (default), hollow candlesticks, OHLC bars, a line, an
    /// area or Heikin-Ashi candlesticks.
    #[prop(default)]
    pub chart_type: Prop<KLineChartType>,
    /// How the price axis is spaced: linear (default), logarithmic, or in percent from the first visible close.
    #[prop(default)]
    pub price_scale: Prop<KLinePriceScale>,
    /// Other instruments drawn over the price as lines, up to four. Each starts at the first visible close and moves
    /// as the instrument did since, so they compare over what is on screen; the legend gives each one's change. Their
    /// change reads off the axis with `priceScale` `percent`. A day the other market was shut keeps its last close.
    #[prop(default)]
    pub compares: Prop<Vec<KLineCompare>>,
    /// The classes of the compared lines and their legend names, in order: a stroke and a text color each, such as
    /// `stroke-chart-3 text-chart-3`.
    #[prop(default)]
    pub compare_classes: Prop<Vec<SharedString>>,
    /// Show crosshair, zoom and reset buttons when there is room. Defaults to on for iOS and Android.
    pub tools: Prop<Option<bool>>,
    /// The language of the chart tools.
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// The classes of a rising session (candle, volume bar, positive MACD bar, positive pane bar), such as the app's
    /// up color.
    pub up_class: Prop<Option<SharedString>>,
    /// The classes of a falling session.
    pub down_class: Prop<Option<SharedString>>,
    /// The classes of a session that closed at its open, and of a close-only session.
    pub flat_class: Prop<Option<SharedString>>,
    /// The classes of the line and area charts' line and fill, such as `stroke-chart-1 fill-chart-1`; the area's
    /// fill is drawn faint.
    pub line_class: Prop<Option<SharedString>>,
    /// The classes of the lines, in order: the overlay's (MA5, MA10, …), and again from the first for the
    /// indicator pane's (DIF, DEA; K, D, J), the volume averages and the line panes'.
    #[prop(default)]
    pub series_classes: Prop<Vec<SharedString>>,
    /// The classes of the grid lines.
    pub grid_class: Prop<Option<SharedString>>,
    /// The classes of the crosshair lines.
    pub crosshair_class: Prop<Option<SharedString>>,
    /// The classes of the axis labels, the legend and the crosshair tags.
    pub label_class: Prop<Option<SharedString>>,
    /// The classes of the boxes behind the crosshair's price and date tags (a background and padding).
    pub tag_class: Prop<Option<SharedString>>,
    /// Estimated liquidation levels, drawn as bands across the price pane behind the candles with their sizes at
    /// the left; none drawn without. A band outside the visible prices draws nothing and moves no axis.
    pub liquidations: Prop<Option<LiquidationLevels>>,
    /// The classes of the liquidation bands and their size labels: a fill and a text color, such as
    /// `fill-warning text-warning`. Each band's opacity grows with its share of the largest estimate.
    pub liquidation_class: Prop<Option<SharedString>>,
    /// Draw the volume profile of the bars on screen: how much traded at each price, as 24 rows of bars from the price
    /// pane's right edge behind the candles. The busiest price, the point of control, is the strongest and is named
    /// (`POC 43.55`); the rows around it that hold 70% of the volume, the value area, are stronger than the rest. Each
    /// bar's volume is spread evenly from its low to its high, since it does not say at which prices it traded. Off by
    /// default; nothing drawn for bars without volumes.
    #[prop(default)]
    pub volume_profile: Prop<bool>,
    /// The classes of the volume profile and its label: a fill and a text color, such as `fill-chart-3 text-chart-3`.
    pub volume_profile_class: Prop<Option<SharedString>>,
    /// Dated markers: corporate actions as dots over their bars, signals as arrows (a long's under the bar's low in
    /// the rise classes, a short's over its high in the fall classes), each with its label beside it, boxed in
    /// `tag_class`, when there is room. A marker whose date has no bar, or whose bar is off screen, draws nothing.
    #[prop(default)]
    pub markers: Prop<Vec<KLineMarker>>,
    /// Drawings on the price pane: trend lines, levels, channels, boxes, Fibonacci retracements, price ranges and
    /// notes. `applyKLineDrawingCommand` changes this list for an agent. A drawing whose dates match no bar draws
    /// nothing.
    #[prop(default)]
    pub drawings: Prop<Vec<KLineDrawing>>,
    /// The classes of the drawings' colors, by their `color`: a stroke, a fill and a text color each, such as
    /// `stroke-chart-2 fill-chart-2 text-chart-2`. Fills are drawn faint. Up to eight are used.
    #[prop(default)]
    pub drawing_classes: Prop<Vec<SharedString>>,
    /// The drawing the pointer makes. While it is set, a press or a tap places that drawing's next point instead of
    /// panning, and a press and drag places two at once; the tool stays on for the next drawing until the app turns
    /// it off. Without it, a press on a drawing selects it, a drag moves it or one of its points, and Delete removes
    /// it. Each change reaches the app as `onDrawingsChange`.
    pub drawing_tool: Prop<Option<KLineDrawingKind>>,
    /// The classes of the event markers and their labels: a fill and a text color, such as
    /// `fill-chart-3 text-chart-3`.
    pub marker_class: Prop<Option<SharedString>>,
    /// The classes of the risk notes (markers with `risk`) and their labels: a fill and a text color, such as a
    /// neutral `fill-muted-foreground text-muted-foreground`. The axis labels' classes without.
    pub risk_class: Prop<Option<SharedString>>,
    /// Label the highest high and the lowest low among the bars on screen beside their wicks, with their prices. A
    /// chart at least 480 points wide also draws a dashed level across the price pane at each; a narrow one keeps to
    /// the labels. Off by default.
    #[prop(default)]
    pub extremes: Prop<bool>,
    /// The date the price adjustment stops at: a dashed line across the price pane between the bar before it and
    /// the bar on or after it, labeled `Adj. cutoff`, so the reader sees which bars are adjusted. A `YYYY-MM-DD`
    /// date, or for a continuous session a UTC timestamp. Nothing drawn when all bars fall on one side of it.
    pub adjustment_cutoff: Prop<Option<SharedString>>,
    /// The classes of the extremes' and the cutoff's lines and labels: a stroke and a text color, such as
    /// `stroke-muted-foreground text-muted-foreground`. The axis labels' classes without.
    pub reference_class: Prop<Option<SharedString>>,
    /// The dates another chart shows, as its `onRangeChange` sent them: this chart shows the same stretch, from its
    /// first bar on or after `from` to its last on or before `to`, so a grid of charts pans and zooms together. Taking
    /// it sends no `onRangeChange`; the reader's own pan and zoom do. A range this chart sent itself changes nothing.
    pub linked_range: Prop<Option<KLineRange>>,
    /// The date under another chart's crosshair, as its `onCrosshairChange` sent it: this chart shows its crosshair on
    /// its last bar on or before that date while the reader's pointer is elsewhere. None, no linked crosshair.
    pub linked_crosshair: Prop<Option<SharedString>>,
    /// What screen readers say of the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// What the chart tells the app.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KLineEvent {
    /// The oldest bar came on screen: the app can load an older page and put it in front of `data`. The chart keeps
    /// the reader's place when it does. Sent once for each length of `data`, so an app that has no older bars can
    /// ignore it. Carries the oldest bar's `date`.
    #[args(date)]
    ReachStart(SharedString),
    /// The reader drew, moved or deleted a drawing: the whole new list, for the app to keep and pass back as
    /// `drawings`. Until `drawings` changes, the chart shows the reader's list.
    #[args(drawings)]
    DrawingsChange(Vec<KLineDrawing>),
    /// The reader selected a drawing, or none (`null`).
    #[args(id)]
    DrawingSelect(Option<SharedString>),
    /// The drawing tool finished a drawing: its id. The new drawing comes selected, in `onDrawingsChange` just before.
    #[args(id)]
    DrawingComplete(SharedString),
    /// The sessions on screen changed: the oldest and newest bars' dates, `from` first. Sent when the chart first
    /// lays out and each time a pan, a zoom or new data shows other bars. Hand them to `renderKLineSvg` to picture
    /// what the reader sees, or to another chart to show the same dates.
    #[args(from, to)]
    RangeChange(SharedString, SharedString),
    /// The reader's crosshair moved to another bar: its date, or none (`null`) once it leaves. Hand it to the other
    /// charts of a grid as `linkedCrosshair`. A linked crosshair sends nothing.
    #[args(date)]
    CrosshairChange(Option<SharedString>),
}

/// A tap fixes a point, while the toolbar follows the closing price at the cursor.
#[derive(Clone, Copy, PartialEq)]
struct Pin {
    x: f32,
    y: Option<f32>,
}

impl From<CorePoint> for Pin {
    fn from(at: CorePoint) -> Self {
        Self {
            x: at.x,
            y: Some(at.y),
        }
    }
}

/// The reactive state the handlers change.
#[derive(Clone, Copy)]
struct Ctx {
    viewport: Signal<Viewport>,
    /// Where the pointer or the finger shows the crosshair, in points.
    crosshair: Signal<Option<CorePoint>>,
    pinned: Signal<Option<Pin>>,
    /// The bar a linked chart's crosshair is on, shown when the reader's own pointer is not.
    linked: Signal<Option<usize>>,
    plot_width: Memo<f32>,
    len: Memo<usize>,
}

impl Ctx {
    fn cursor(self) -> Option<Pin> {
        self.own_cursor().or_else(|| {
            let x = self
                .viewport
                .get()
                .index_to_x(self.linked.get()?, self.plot_width.get());
            Some(Pin { x, y: None })
        })
    }

    /// The reader's own crosshair: the pointer's, or the one a tap pinned.
    fn own_cursor(self) -> Option<Pin> {
        self.crosshair
            .get()
            .map(Pin::from)
            .or_else(|| self.pinned.get())
    }

    fn reset(self, n: usize, width: f32) {
        self.crosshair.set(None);
        self.pinned.set(None);
        self.viewport
            .set(Viewport::fit_last(n, INITIAL_BARS, width));
    }

    /// Moves the viewport and the crosshair for new bars: keeps the reader's place when the old bars are still there
    /// (a tick, a new bar, an older page), and starts over for another series.
    /// `width` is the plot's; `fit_width` the chart's, which a new series is fitted to as on first layout.
    fn update(self, change: SeriesChange, lens: (usize, usize), width: f32, fit_width: f32) {
        let (old_len, new_len) = lens;
        let old = self.viewport.get_untracked();
        let mut next = old;
        if !next.follow(change, old_len, new_len, width) {
            self.reset(new_len, fit_width);
            return;
        }
        self.viewport.set(next);
        let prepended = match change {
            SeriesChange::Extended { prepended, .. } => prepended,
            _ => 0,
        };
        // The crosshair stays on its bar, wherever that bar now is.
        let x = |x| {
            old.bar_at(x, width, old_len)
                .map(|i| next.index_to_x(i + prepended, width))
        };
        self.crosshair
            .update(|cursor| *cursor = cursor.and_then(|p| Some(CorePoint::new(x(p.x)?, p.y))));
        self.pinned
            .update(|pin| *pin = pin.and_then(|p| Some(Pin { x: x(p.x)?, y: p.y })));
    }

    fn resize(self, size: Signal<Size<Points>>, next: Size<Points>) {
        let prev = size.get_untracked();
        if prev == next || next.width.0 <= 0.0 || next.height.0 <= 0.0 {
            return;
        }
        let n = self.len.get_untracked();
        let old = self.viewport.get_untracked();
        let plot = self.plot_width.get_untracked();
        size.set(next);
        if prev.width.0 <= 0.0 {
            self.reset(n, next.width.0);
            return;
        }

        // Keep the rightmost session and the user's zoom relative to the chart's width.
        let viewport = Viewport::new(old.spacing * (next.width.0 / prev.width.0), old.right);
        self.viewport.set(viewport);
        // Rotation can deliver another layout before effects run. Read each frame's own plot width.
        let width = self.plot_width.get_untracked();
        let x = |x| {
            old.bar_at(x, plot, n)
                .map(|i| viewport.index_to_x(i, width))
        };
        let y = |y: f32| y * next.height.0 / prev.height.0;
        self.crosshair.update(|cursor| {
            *cursor = cursor.and_then(|p| Some(CorePoint::new(x(p.x)?, y(p.y))));
        });
        self.pinned.update(|pin| {
            *pin = pin.and_then(|p| {
                Some(Pin {
                    x: x(p.x)?,
                    y: p.y.map(y),
                })
            });
        });
    }
}

/// What the handlers keep between events.
struct Input {
    recognizer: GestureRecognizer,
    /// The mouse button is down: moves are a drag.
    mouse_down: bool,
    /// The mouse button went down on a drawing or with a drawing tool: its moves are the drawing's.
    mouse_drawing: bool,
    /// The finger that went down on a drawing or with a drawing tool.
    touch_drawing: Option<u64>,
    fling: Option<Fling>,
    fling_task: Option<Spawned<()>>,
    deadline_task: Option<Spawned<()>>,
    /// The recognizer's clock starts here.
    epoch: Instant,
}

impl Input {
    fn ms(&self) -> f64 {
        now().duration_since(self.epoch).as_secs_f64() * 1000.0
    }

    fn stop_fling(&mut self) {
        self.fling = None;
        if let Some(task) = self.fling_task.take() {
            task.cancel();
        }
    }
}

type Shared = Rc<RefCell<Input>>;

/// What the chart tells its caller: each callback is optional.
#[derive(Clone, Default)]
pub(crate) struct Callbacks {
    /// The oldest bar's date, when it comes on screen.
    pub reach_start: Option<Rc<dyn Fn(SharedString)>>,
    /// The reader's new list of drawings.
    pub drawings_change: Option<Rc<dyn Fn(Vec<KLineDrawing>)>>,
    /// The selected drawing's id, or none.
    pub drawing_select: Option<Rc<dyn Fn(Option<SharedString>)>>,
    /// A drawing tool finished a drawing.
    pub drawing_complete: Option<Rc<dyn Fn(SharedString)>>,
    /// The oldest and newest dates on screen, when they change.
    pub range_change: Option<Rc<dyn Fn(SharedString, SharedString)>>,
    /// The date under the reader's crosshair, when it changes.
    pub crosshair_change: Option<Rc<dyn Fn(Option<SharedString>)>>,
}

/// The pointer's drawings: the editor and what it works on.
#[derive(Clone)]
struct Drawer {
    editor: Rc<RefCell<Editor>>,
    tool: Prop<Option<KLineDrawingKind>>,
    /// The drawings on screen: the reader's edits, or the app's list.
    shown: Memo<Vec<Drawing>>,
    edited: Signal<Option<Vec<Drawing>>>,
    /// The drawing being placed.
    preview: Signal<Option<Drawing>>,
    selected: Signal<Option<String>>,
    sketches: Memo<Vec<DrawingGeometry>>,
    bars: Memo<Vec<Bar>>,
    session: Prop<KLineSession>,
    frame: Memo<Frame>,
    viewport: Signal<Viewport>,
    callbacks: Rc<Callbacks>,
}

impl Drawer {
    fn tool(&self) -> Option<DrawingKind> {
        self.tool.get().map(KLineDrawingKind::core)
    }

    /// Whether a press at `at` is the editor's.
    fn claims(&self, at: CorePoint, reach: f32) -> bool {
        let tool = self.tool();
        self.sketches
            .with(|g| self.editor.borrow().claims(tool, g, at, reach))
    }

    /// Runs `f` on the editor with the drawings on screen and where they land, and applies what it did. True when
    /// the input was the editor's.
    fn act(
        &self,
        f: impl FnOnce(&mut Editor, &[Drawing], &Placement<'_>, &[DrawingGeometry]) -> Outcome,
    ) -> bool {
        let drawings = self.shown.get();
        let session = match self.session.get() {
            KLineSession::Trading => Session::TradingDay,
            KLineSession::Continuous => Session::Continuous,
        };
        let viewport = self.viewport.get();
        let outcome = self.bars.with(|bars| {
            let dates: Vec<&str> = bars.iter().map(|b| b.date.as_str()).collect();
            self.frame.with(|frame| {
                let place = Placement {
                    dates: &dates,
                    session,
                    viewport: &viewport,
                    pane: frame.main.rect,
                    scale: &frame.main.scale,
                };
                self.sketches
                    .with(|g| f(&mut self.editor.borrow_mut(), &drawings, &place, g))
            })
        });
        self.apply(outcome)
    }

    /// Shows what the editor did and tells the app.
    fn apply(&self, outcome: Outcome) -> bool {
        let preview = self.editor.borrow().preview();
        if self.preview.get_untracked() != preview {
            self.preview.set(preview);
        }
        if let Some(drawings) = outcome.drawings {
            if outcome.committed
                && let Some(change) = &self.callbacks.drawings_change
            {
                change(drawings.iter().map(KLineDrawing::of).collect());
            }
            self.edited.set(Some(drawings));
        }
        if let Some(selection) = outcome.selection {
            self.selected.set(selection.clone());
            if let Some(select) = &self.callbacks.drawing_select {
                select(selection.map(SharedString::from));
            }
        }
        if let (Some(id), Some(complete)) = (outcome.created, &self.callbacks.drawing_complete) {
            complete(SharedString::from(id));
        }
        outcome.consumed
    }
}

/// A candlestick chart of `data` with volume and indicator panes, zoom, pan and a crosshair.
///
/// `data` can change while it shows: a tick on the last bar, a new bar, or older bars in front keep the reader's
/// place and zoom, and the chart follows new bars while the newest is on screen. Other data starts over.
#[component]
pub fn KLine(props: KLineProps, cx: Scope<KLineEvent>) -> impl IntoElement {
    let (data, panes) = (props.data, props.panes);
    let series = computed(move || data.with(|rows| panes.with(|panes| series_of(rows, panes))));
    let callbacks = Callbacks {
        reach_start: Some(Rc::new(move |date| cx.emit(KLineEvent::ReachStart(date)))),
        drawings_change: Some(Rc::new(move |d| cx.emit(KLineEvent::DrawingsChange(d)))),
        drawing_select: Some(Rc::new(move |id| cx.emit(KLineEvent::DrawingSelect(id)))),
        drawing_complete: Some(Rc::new(move |id| {
            cx.emit(KLineEvent::DrawingComplete(id));
        })),
        range_change: Some(Rc::new(move |from, to| {
            cx.emit(KLineEvent::RangeChange(from, to));
        })),
        crosshair_change: Some(Rc::new(move |date| {
            cx.emit(KLineEvent::CrosshairChange(date));
        })),
    };
    kline_view(
        computed(move || bars_of(&data.get())),
        series,
        props,
        callbacks,
    )
}

/// The chart of `bars` and the sub-panes' `series`, with `props`' options (its `data` and `panes` unread): for Rust
/// callers that hold sessions, not rows. `callbacks` hear what the reader does.
/// The bars a linked range covers: the first on or after `from` to the last on or before `to`, when any.
fn linked_span(bars: &[Bar], from: &str, to: &str) -> Option<(usize, usize)> {
    let first = bars.partition_point(|b| b.date.as_str() < from);
    let last = bars
        .partition_point(|b| b.date.as_str() <= to)
        .checked_sub(1)?;
    (first <= last).then_some((first, last))
}

/// The bar a linked crosshair's date falls on: the last on or before it.
fn linked_bar(bars: &[Bar], date: &str) -> Option<usize> {
    bars.partition_point(|b| b.date.as_str() <= date)
        .checked_sub(1)
}

pub(crate) fn kline_view(
    bars: Memo<Vec<Bar>>,
    series: Memo<Vec<PaneSeries>>,
    props: KLineProps,
    callbacks: Callbacks,
) -> View {
    let size = signal(Size::<Points>::default());
    let indicators = computed(move || match props.indicators.get() {
        Some(specs) => indicators_from(&specs, props.volume.get()),
        None => indicators_of(
            props.overlay.get(),
            props.indicator.get(),
            props.volume.get(),
        ),
    });
    let compares = computed(move || {
        props.compares.with(|all| {
            bars.with(|bars| {
                all.iter()
                    .take(COMPARE_SLOTS)
                    .map(|c| {
                        let points: Vec<(&str, f64)> =
                            c.data.iter().map(|p| (p.date.as_ref(), p.close)).collect();
                        compare_closes(bars, &points)
                    })
                    .collect::<Vec<_>>()
            })
        })
    });
    // Apart from `frame`, so a pan or a zoom computes no indicator again.
    let chart_data = computed(move || {
        indicators
            .with(|indicators| ChartData::new(bars.get(), indicators, series.get(), compares.get()))
    });
    let viewport = signal(Viewport::default());
    let frame = computed(move || {
        let s = size.get();
        let options = LayoutOptions {
            show_volume: props.volume.get(),
            main_legend_height: session_height(s.width.0, s.height.0) + LEGEND_LINE + 4.0,
            sub_legend_height: LEGEND_LINE + 2.0,
            // The lower panes carry a legend line too, so they get more than KLineChart's 15% each.
            pane_ratios: PaneRatios {
                main: 0.6,
                volume: 0.2,
                indicator: 0.2,
                series: 0.2,
            },
            session: match props.session.get() {
                KLineSession::Trading => Session::TradingDay,
                KLineSession::Continuous => Session::Continuous,
            },
            chart_type: props.chart_type.get().core(),
            price_scale: props.price_scale.get().core(),
            ..LayoutOptions::default()
        };
        let measure = |text: &str| measure_text(LABEL_FONT, text).0;
        let viewport = viewport.get();
        chart_data.with(|data| {
            layout_data(
                data,
                &viewport,
                kline::Size {
                    width: s.width.0,
                    height: s.height.0,
                },
                &options,
                &measure,
            )
        })
    });
    let ctx = Ctx {
        viewport,
        crosshair: signal(None),
        pinned: signal(None),
        linked: signal(None),
        plot_width: computed(move || frame.with(|f| f.main.rect.width)),
        len: computed(move || bars.with(Vec::len)),
    };
    // The dates on screen, to tell a tick, a new bar or an older page from another series.
    let shown: Rc<RefCell<Vec<String>>> = Rc::default();
    effect(move || {
        let dates: Vec<String> = bars.with(|bars| bars.iter().map(|b| b.date.clone()).collect());
        let old = shown.replace(dates);
        let new = shown.borrow();
        let change = SeriesChange::between(&old, &new);
        untracked(|| {
            let (width, fit) = (ctx.plot_width.get(), size.get().width.0);
            ctx.update(change, (old.len(), new.len()), width, fit);
        });
    });
    if let Some(on_reach_start) = callbacks.reach_start.clone() {
        // Once for each length, so an app without older bars hears it once.
        let asked = Rc::new(RefCell::new(None::<usize>));
        effect(move || {
            let (n, width) = (ctx.len.get(), ctx.plot_width.get());
            if !ctx.viewport.get().shows_start(width, n) || *asked.borrow() == Some(n) {
                return;
            }
            asked.replace(Some(n));
            let date = bars.with(|b| b.first().map(|b| SharedString::from(b.date.clone())));
            if let Some(date) = date {
                untracked(|| on_reach_start(date));
            }
        });
    }
    // The last range told, or taken from a linked chart: what need not be told again.
    let told = Rc::new(RefCell::new(None::<(String, String)>));
    {
        let told = told.clone();
        let applied = Rc::new(RefCell::new(None::<(KLineRange, f32)>));
        effect(move || {
            let Some(range) = props.linked_range.get() else {
                return;
            };
            let width = ctx.plot_width.get();
            if width <= 0.0 || applied.borrow().as_ref() == Some(&(range.clone(), width)) {
                return;
            }
            applied.replace(Some((range.clone(), width)));
            let wanted = (range.from.to_string(), range.to.to_string());
            if told.borrow().as_ref() == Some(&wanted) {
                return;
            }
            let fitted = untracked(|| {
                bars.with(|bars| {
                    let (from, to) = linked_span(bars, &range.from, &range.to)?;
                    let viewport = Viewport::new(width / (to - from + 1) as f32, to as f64 + 0.5);
                    let shown = viewport.visible(width, bars.len());
                    let first = bars.get(shown.start)?;
                    let last = bars.get(shown.end.checked_sub(1)?)?;
                    Some((viewport, (first.date.clone(), last.date.clone())))
                })
            });
            if let Some((viewport, shown)) = fitted {
                told.replace(Some(shown));
                ctx.viewport.set(viewport);
            }
        });
    }
    effect(move || {
        let date = props.linked_crosshair.get();
        let index = bars.with(|bars| linked_bar(bars, date.as_deref()?));
        ctx.linked.set(index);
    });
    if let Some(on_crosshair_change) = callbacks.crosshair_change.clone() {
        let own = computed(move || {
            let point = ctx.own_cursor()?;
            ctx.viewport
                .get()
                .bar_at(point.x, ctx.plot_width.get(), ctx.len.get())
        });
        let said = Rc::new(RefCell::new(None::<Option<String>>));
        effect(move || {
            let date = own
                .get()
                .and_then(|i| bars.with(|b| b.get(i).map(|b| b.date.clone())));
            if said.borrow().as_ref() == Some(&date) {
                return;
            }
            let first = said.replace(Some(date.clone())).is_none();
            if first && date.is_none() {
                return;
            }
            let on_crosshair_change = on_crosshair_change.clone();
            spawn(async move { on_crosshair_change(date.map(SharedString::from)) });
        });
    }
    if let Some(on_range_change) = callbacks.range_change.clone() {
        effect(move || {
            let visible = frame.with(|f| f.visible.clone());
            let range = bars.with(|b| {
                let first = b.get(visible.start)?;
                let last = b.get(visible.end.checked_sub(1)?)?;
                Some((first.date.clone(), last.date.clone()))
            });
            let Some(range) = range else {
                return;
            };
            if told.borrow().as_ref() == Some(&range) {
                return;
            }
            told.replace(Some(range.clone()));
            // Told from a task, not from inside the effect, so the app can write its signals as it hears it.
            let on_range_change = on_range_change.clone();
            spawn(async move { on_range_change(range.0.into(), range.1.into()) });
        });
    }

    let hovered = computed(move || {
        let point = ctx.cursor()?;
        ctx.viewport
            .get()
            .bar_at(point.x, ctx.plot_width.get(), ctx.len.get())
    });
    let current = computed(move || hovered.get().and_then(|i| frame.with(|f| readout(f, i))));
    let position = computed(move || {
        let x = ctx
            .viewport
            .get()
            .index_to_x(hovered.get()?, ctx.plot_width.get());
        let y = match ctx.cursor()?.y {
            Some(y) => y,
            None => {
                let close = current.with(|r| r.as_ref().map(|r| r.close))?;
                frame.with(|f| f.main.scale.value_to_y(close))
            }
        };
        Some(CorePoint::new(x, y))
    });
    // The legend shows the last session's values until the crosshair picks another.
    let legend_row = computed(move || {
        let index = hovered.get().or_else(|| ctx.len.get().checked_sub(1))?;
        frame.with(|f| readout(f, index))
    });

    let input: Shared = Rc::new(RefCell::new(Input {
        recognizer: GestureRecognizer::new(),
        mouse_down: false,
        mouse_drawing: false,
        touch_drawing: None,
        fling: None,
        fling_task: None,
        deadline_task: None,
        epoch: now(),
    }));

    let classes = props.series_classes;
    let session = props.session;
    let (markers, marker_class) = (props.markers, props.marker_class);
    let on_bars = computed(move || {
        let session = match session.get() {
            KLineSession::Trading => Session::TradingDay,
            KLineSession::Continuous => Session::Continuous,
        };
        bars.with(|bars| {
            let dates: Vec<&str> = bars.iter().map(|b| b.date.as_str()).collect();
            markers.with(|markers| {
                markers
                    .iter()
                    .filter_map(|m| Some((marker_bar(&dates, &m.date, session)?, m.clone())))
                    .collect::<Vec<_>>()
            })
        })
    });
    let placed = place_markers(frame, on_bars, ctx);
    let volumes = profile::visible_profile(props.volume_profile, bars, frame);
    let extremes = marks::place_extremes(props.extremes, bars, frame, ctx, props.locale);
    let cutoff = marks::place_cutoff(
        props.adjustment_cutoff,
        session,
        bars,
        frame,
        ctx,
        props.locale,
    );
    let risk_class = move || props.risk_class.get().or_else(|| props.label_class.get());
    let reference_class = move || {
        props
            .reference_class
            .get()
            .or_else(|| props.label_class.get())
    };
    // The reader's edits show until the app passes a new list.
    let edited = signal(None::<Vec<Drawing>>);
    let shown = computed(move || {
        edited.get().unwrap_or_else(|| {
            props
                .drawings
                .with(|d| d.iter().map(KLineDrawing::core).collect())
        })
    });
    let preview = signal(None::<Drawing>);
    let selected = signal(None::<String>);
    let sketches = computed(move || {
        let mut drawings = shown.get();
        drawings.extend(preview.get());
        if drawings.is_empty() {
            return Vec::new();
        }
        let session = match session.get() {
            KLineSession::Trading => Session::TradingDay,
            KLineSession::Continuous => Session::Continuous,
        };
        let viewport = ctx.viewport.get();
        bars.with(|bars| {
            let dates: Vec<&str> = bars.iter().map(|b| b.date.as_str()).collect();
            frame.with(|f| {
                drawing::geometry(
                    &drawings,
                    &Placement {
                        dates: &dates,
                        session,
                        viewport: &viewport,
                        pane: f.main.rect,
                        scale: &f.main.scale,
                    },
                )
            })
        })
    });
    let drawer = Drawer {
        editor: Rc::default(),
        tool: props.drawing_tool,
        shown,
        edited,
        preview,
        selected,
        sketches,
        bars,
        session,
        frame,
        viewport: ctx.viewport,
        callbacks: Rc::new(callbacks),
    };
    {
        let drawer = drawer.clone();
        effect(move || {
            let list: Vec<Drawing> = props
                .drawings
                .with(|d| d.iter().map(KLineDrawing::core).collect());
            untracked(|| {
                if drawer.edited.get_untracked().is_some() {
                    drawer.edited.set(None);
                }
                let forgot = drawer.editor.borrow_mut().forget_missing(&list);
                drawer.apply(Outcome {
                    selection: forgot,
                    ..Outcome::default()
                });
            });
        });
    }
    {
        let drawer = drawer.clone();
        effect(move || {
            let _ = drawer.tool.get();
            untracked(|| {
                drawer.editor.borrow_mut().tool_changed();
                if drawer.preview.get_untracked().is_some() {
                    drawer.preview.set(None);
                }
            });
        });
    }
    let spots = tag_spots(frame, position, hovered, session);
    let series_class = move |i: usize| move || classes.with(|c| c.get(i).cloned());

    let plot = view()
        .flex_1()
        .relative()
        .overflow_hidden()
        .accessible(true)
        .label(move || props.accessibility_label.get().unwrap_or_default())
        .accessibility_value(move || {
            current.with(|r| {
                r.as_ref().map(|r| AccessibilityValue {
                    text: Some(volumes.with(|v| {
                        let read = on_bars.with(|m| {
                            let compared = compared_items(frame, props.compares, r.index);
                            describe(r, session.get(), m, &compared)
                        });
                        match v {
                            Some(v) => format!("{read}, {}", profile::control_text(v)).into(),
                            None => read,
                        }
                    })),
                    ..Default::default()
                })
            })
        })
        .on_layout(move |b: &Bounds<Points>| ctx.resize(size, b.size))
        .child(layer(props.grid_class, frame, |_| true, paint_grid))
        .child(liquidation_layer(
            props.liquidations,
            props.liquidation_class,
            frame,
        ))
        .child(profile::profile_layer(
            volumes,
            props.volume_profile_class,
            frame,
        ))
        .child(layer(
            props.up_class,
            frame,
            |_| true,
            |p, f| paint_direction(p, f, Some(Direction::Up)),
        ))
        .child(layer(
            props.down_class,
            frame,
            |_| true,
            |p, f| paint_direction(p, f, Some(Direction::Down)),
        ))
        .child(layer(props.flat_class, frame, has_flat, |p, f| {
            paint_direction(p, f, None)
        }))
        .child(layer(
            props.line_class,
            frame,
            |f| f.chart_type.is_line(),
            paint_price_line,
        ))
        .children(
            (0..SERIES_SLOTS)
                .map(|i| {
                    layer(
                        series_class(i),
                        frame,
                        move |f| has_series(f, i),
                        move |p, f| paint_series(p, f, i),
                    )
                })
                .collect::<Vec<_>>(),
        )
        .children(
            (0..COMPARE_SLOTS)
                .map(|i| {
                    let class = move || props.compare_classes.with(|c| c.get(i).cloned());
                    layer(
                        class,
                        frame,
                        move |f| i < f.compares.len(),
                        move |p, f| match f.compares.get(i) {
                            Some(line) => stroke_segments(
                                p.line_width(px(1.5)),
                                line.segments.iter().map(Vec::as_slice),
                            ),
                            None => p,
                        },
                    )
                })
                .collect::<Vec<_>>(),
        )
        .child(liquidation_labels(
            props.liquidations,
            props.liquidation_class,
            frame,
        ))
        .child(marker_layer(marker_class, placed, Glyph::Event))
        .child(marker_layer(props.up_class, placed, Glyph::Long))
        .child(marker_layer(props.down_class, placed, Glyph::Short))
        .child(marker_layer(risk_class, placed, Glyph::Risk))
        .child(marker_labels(
            placed,
            marker_class,
            props.risk_class,
            props.label_class,
            props.tag_class,
        ))
        .child(profile::profile_label(
            volumes,
            props.volume_profile_class,
            props.tag_class,
            frame,
        ))
        .child(marks::cutoff_layer(reference_class, cutoff, frame))
        .child(marks::extreme_layer(reference_class, extremes, frame))
        .child(marks::mark_labels(
            extremes,
            cutoff,
            reference_class,
            props.tag_class,
        ))
        .child(zone_layer(props.up_class, sketches, frame, true))
        .child(zone_layer(props.down_class, sketches, frame, false))
        .children(
            (0..drawing::COLOR_SLOTS)
                .map(|slot| {
                    let class = move || props.drawing_classes.with(|c| c.get(slot).cloned());
                    drawing_layer(class, sketches, frame, selected, slot)
                })
                .collect::<Vec<_>>(),
        )
        .child(drawing_labels(sketches, props.drawing_classes))
        .child(crosshair_layer(props.crosshair_class, frame, position))
        .child(labels(frame, spots, props.label_class, session))
        .child(legend(
            frame,
            legend_row,
            props.panes,
            session,
            props.label_class,
            (props.compares, props.compare_classes),
        ))
        .child(tags(spots, props.tag_class, props.label_class))
        .child(surface(input.clone(), ctx, drawer));
    tools::with_tools(plot, input, ctx, frame, props.tools, props.locale)
}

/// The transparent view on top that hears every event, so every position is in the chart's own points. Presses on a
/// drawing, and all presses while a drawing tool is on, go to the drawings; the rest pan, zoom and move the crosshair.
fn surface(input: Shared, ctx: Ctx, drawer: Drawer) -> impl IntoElement {
    let focused = signal(false);
    // A press on a drawing takes the keyboard, so Escape and Delete act on it next.
    let me = element_ref();
    let keys: &'static [(&str, Key)] = &[
        ("left", Key::Left),
        ("right", Key::Right),
        ("home", Key::Home),
        ("end", Key::End),
        ("=", Key::ZoomIn),
        ("shift+=", Key::ZoomIn),
        ("-", Key::ZoomOut),
        ("escape", Key::Escape),
    ];
    {
        let (input, drawer) = (input.clone(), drawer.clone());
        effect(move || {
            if !focused.get() {
                return;
            }
            for &(keystroke, key) in keys {
                let (input, drawer) = (input.clone(), drawer.clone());
                on_key_with(
                    keystroke,
                    KeyOptions {
                        repeat: key != Key::Escape,
                        for_focus: true,
                        ..Default::default()
                    },
                    move |_| {
                        if key == Key::Escape {
                            // Escape first lets go of a drawing, then of the pinned crosshair.
                            if drawer.act(|e, d, _, _| e.cancel(d)) {
                                return;
                            }
                            ctx.pinned.set(None);
                        }
                        feed(&input, ctx, &[InputEvent::KeyDown(key)]);
                    },
                );
            }
            for keystroke in ["delete", "backspace"] {
                let drawer = drawer.clone();
                on_key_with(
                    keystroke,
                    KeyOptions {
                        for_focus: true,
                        ..Default::default()
                    },
                    move |_| {
                        drawer.act(|e, d, _, _| e.delete(d));
                    },
                );
            }
        });
    }
    let (i_move, i_leave, i_up, i_wheel, i_pinch, i_touch) = (
        input.clone(),
        input.clone(),
        input.clone(),
        input.clone(),
        input.clone(),
        input,
    );
    let (d_move, d_leave, d_up, d_touch, d_claim) = (
        drawer.clone(),
        drawer.clone(),
        drawer.clone(),
        drawer.clone(),
        drawer,
    );
    view()
        .absolute()
        .inset_0()
        .test_id("finance-kline-surface")
        .element_ref(&me)
        .focusable(true)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_mouse_move(move |e: &MouseEvent| {
            if is_touch(e.pointer_type) {
                return;
            }
            let pos = point(e.position);
            let down = e.pressed_button.is_some();
            let (started, drawing) = {
                let mut state = i_move.borrow_mut();
                let started = down && !state.mouse_down;
                state.mouse_down = down;
                (started, state.mouse_drawing)
            };
            let d = &d_move;
            if started {
                let tool = d.tool();
                if d.act(|e, ds, pl, g| e.press(tool, ds, pl, g, pos, editor::MOUSE_REACH)) {
                    i_move.borrow_mut().mouse_drawing = true;
                    me.focus();
                    return;
                }
                feed(
                    &i_move,
                    ctx,
                    &[InputEvent::MouseDown { pos }, InputEvent::MouseMove { pos }],
                );
            } else if drawing {
                d.act(|e, ds, pl, _| e.moved(ds, pl, pos));
            } else {
                // A drawing tool's preview follows the pointer.
                if d.editor.borrow().placing() {
                    d.act(|e, ds, pl, _| e.moved(ds, pl, pos));
                }
                feed(&i_move, ctx, &[InputEvent::MouseMove { pos }]);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            let drawing = {
                let mut state = i_leave.borrow_mut();
                state.mouse_down = false;
                std::mem::replace(&mut state.mouse_drawing, false)
            };
            // A drag that leaves the chart is undone.
            if drawing && d_leave.editor.borrow().pressed() {
                d_leave.act(|e, ds, _, _| e.cancel(ds));
            }
            feed(&i_leave, ctx, &[InputEvent::MouseLeave]);
        })
        .on_mouse_up(move |e: &MouseEvent| {
            if is_touch(e.pointer_type) {
                return;
            }
            let (was_down, drawing) = {
                let mut state = i_up.borrow_mut();
                (
                    std::mem::replace(&mut state.mouse_down, false),
                    std::mem::replace(&mut state.mouse_drawing, false),
                )
            };
            let pos = point(e.position);
            let d = &d_up;
            if drawing {
                d.act(|e, ds, pl, _| e.release(ds, pl, pos));
                return;
            }
            if !was_down {
                // A click without a move: the press comes first.
                let tool = d.tool();
                if d.act(|e, ds, pl, g| e.press(tool, ds, pl, g, pos, editor::MOUSE_REACH)) {
                    d.act(|e, ds, pl, _| e.release(ds, pl, pos));
                    me.focus();
                    return;
                }
            }
            let events: &[InputEvent] = if was_down {
                &[InputEvent::MouseUp { pos }]
            } else {
                &[InputEvent::MouseDown { pos }, InputEvent::MouseUp { pos }]
            };
            feed(&i_up, ctx, events);
        })
        .on_wheel(move |e: &WheelEvent| {
            let d = e.delta.points(px(16.0));
            let ctrl = e.modifiers.ctrl || e.modifiers.cmd;
            feed(
                &i_wheel,
                ctx,
                &[InputEvent::Wheel {
                    dx: d.x.0,
                    dy: d.y.0,
                    ctrl,
                    at: point(e.position),
                }],
            );
        })
        .on_pinch(move |e: &PinchEvent| {
            feed(
                &i_pinch,
                ctx,
                &[InputEvent::Pinch {
                    delta: e.delta.0,
                    at: point(e.position),
                }],
            );
        })
        .on_touch(move |e: &TouchEvent| {
            let d = &d_touch;
            // The finger on a drawing has it until it lifts; other fingers wait.
            let drawing = i_touch.borrow().touch_drawing;
            if let Some(id) = drawing {
                let Some(p) = e.points.iter().find(|p| p.changed && u64::from(p.id) == id) else {
                    return;
                };
                let pos = point(p.location);
                match e.phase {
                    TouchPhase::Start => {}
                    TouchPhase::Move => {
                        d.act(|e, ds, pl, _| e.moved(ds, pl, pos));
                    }
                    TouchPhase::End => {
                        i_touch.borrow_mut().touch_drawing = None;
                        d.act(|e, ds, pl, _| e.release(ds, pl, pos));
                    }
                    TouchPhase::Cancel => {
                        i_touch.borrow_mut().touch_drawing = None;
                        d.act(|e, ds, _, _| e.cancel(ds));
                    }
                }
                return;
            }
            let fingers: Vec<_> = e
                .points
                .iter()
                .filter(|p| is_touch(p.pointer_type))
                .collect();
            if e.phase == TouchPhase::Start
                && let [only] = fingers.as_slice()
                && only.changed
            {
                let (id, pos) = (u64::from(only.id), point(only.location));
                let tool = d.tool();
                if d.act(|e, ds, pl, g| e.press(tool, ds, pl, g, pos, editor::TOUCH_REACH)) {
                    i_touch.borrow_mut().touch_drawing = Some(id);
                    me.focus();
                    return;
                }
            }
            let events: Vec<InputEvent> = fingers
                .iter()
                .filter(|p| p.changed)
                .map(|p| {
                    let (id, pos) = (u64::from(p.id), point(p.location));
                    match e.phase {
                        TouchPhase::Start => InputEvent::TouchStart { id, pos },
                        TouchPhase::Move => InputEvent::TouchMove { id, pos },
                        TouchPhase::End => InputEvent::TouchEnd { id, pos },
                        TouchPhase::Cancel => InputEvent::TouchCancel { id, pos },
                    }
                })
                .collect();
            if !events.is_empty() {
                feed(&i_touch, ctx, &events);
            }
        })
        // A finger on a drawing, or any finger while a drawing tool is on, is the chart's from the start.
        .claim_touches(TouchClaim::on_start().ask(move |r: &ClaimRequest| {
            if d_claim.claims(point(r.event.location), editor::TOUCH_REACH) {
                r.claim();
            }
        }))
        // A horizontal drag is the chart's; a vertical one stays with the list around it, decided natively.
        .claim_touches(TouchClaim::on_pan(PanActivation::horizontal(
            px(8.0),
            px(10.0),
        )))
}

/// The bars of the rows: a `date` text column and number columns.
pub(crate) fn bars_of(rows: &Rows) -> Vec<Bar> {
    let column = |key: &str| rows.column(key).map(<[f64]>::to_vec).unwrap_or_default();
    let dates: Vec<String> = RowText::key("date")
        .texts_now(rows)
        .map(|texts| texts.iter().map(ToString::to_string).collect())
        .unwrap_or_default();
    bars_from_columns(
        &dates,
        &column("open"),
        &column("high"),
        &column("low"),
        &column("close"),
        &column("volume"),
    )
}

/// The sub-panes' series: each spec's field, aligned with [`bars_of`]'s bars.
fn series_of(rows: &Rows, panes: &[KLinePaneSpec]) -> Vec<PaneSeries> {
    let close = rows.column("close").unwrap_or_default();
    panes
        .iter()
        .map(|spec| PaneSeries {
            style: match spec.kind.unwrap_or_default() {
                KLinePaneKind::Bars => SeriesStyle::Diverging,
                KLinePaneKind::Line => SeriesStyle::Line,
            },
            values: series_from_columns(close, rows.column(&spec.key).unwrap_or_default()),
        })
        .collect()
}

/// The indicators `specs` lists, in order. Volume averages draw only with the volume pane.
pub(crate) fn indicators_from(specs: &[KLineIndicatorSpec], volume: bool) -> Vec<Indicator> {
    specs
        .iter()
        .filter(|spec| volume || spec.name != KLineStudy::Vol)
        .flat_map(|spec| {
            spec.name
                .name()
                .expand(spec.params.as_deref().unwrap_or_default())
        })
        .collect()
}

pub(crate) fn indicators_of(
    overlay: KLineOverlay,
    indicator: KLineIndicator,
    volume: bool,
) -> Vec<Indicator> {
    let mut all: Vec<Indicator> = match overlay {
        KLineOverlay::Ma => Indicator::default_ma().to_vec(),
        KLineOverlay::Ema => Indicator::default_ema().to_vec(),
        KLineOverlay::Boll => vec![Indicator::default_boll()],
        KLineOverlay::None => Vec::new(),
    };
    match indicator {
        KLineIndicator::Macd => all.push(Indicator::default_macd()),
        KLineIndicator::Rsi => all.extend(Indicator::default_rsi()),
        KLineIndicator::Kdj => all.push(Indicator::default_kdj()),
        KLineIndicator::None => {}
    }
    // The volume averages only with the volume pane: a VOL MA would turn the pane back on.
    if volume {
        all.extend(Indicator::default_vol_ma());
    }
    all
}

fn is_touch(pointer: PointerType) -> bool {
    matches!(pointer, PointerType::Touch | PointerType::Pen)
}

fn point(p: Point<Points>) -> CorePoint {
    CorePoint::new(p.x.0, p.y.0)
}

/// Runs events through the recognizer and applies what it decided, then waits for its next deadline.
fn feed(input: &Shared, ctx: Ctx, events: &[InputEvent]) {
    let actions = {
        let mut state = input.borrow_mut();
        if events.iter().any(|e| {
            matches!(
                e,
                InputEvent::TouchStart { .. } | InputEvent::MouseDown { .. }
            )
        }) {
            state.stop_fling();
        }
        let t = state.ms();
        let mut actions = Vec::new();
        for &event in events {
            actions.extend(state.recognizer.handle(t, event).actions);
        }
        actions
    };
    apply(input, ctx, &actions);
    schedule_deadline(input, ctx);
}

fn apply(input: &Shared, ctx: Ctx, actions: &[Action]) {
    let (width, n) = (ctx.plot_width.get_untracked(), ctx.len.get_untracked());
    for action in actions {
        match *action {
            Action::Pan(dx) => ctx.viewport.update(|v| {
                v.pan(dx);
                v.clamp(n, width);
            }),
            Action::Zoom { at, factor } => ctx.viewport.update(|v| {
                v.zoom_at(at.x, factor, width);
                v.clamp(n, width);
            }),
            Action::Fling(velocity) => start_fling(input, ctx, velocity),
            Action::Crosshair(at) => ctx.crosshair.set(at),
            Action::StepCrosshair(delta) => {
                let v = ctx.viewport.get_untracked();
                let from = ctx
                    .crosshair
                    .get_untracked()
                    .and_then(|p| v.bar_at(p.x, width, n));
                let to = match from {
                    Some(from) => (from as i64 + i64::from(delta)).clamp(0, n as i64 - 1) as usize,
                    None if delta < 0 => n.saturating_sub(1),
                    None => v.visible(width, n).start,
                };
                show_bar(ctx, to);
            }
            Action::JumpStart => show_bar(ctx, 0),
            Action::JumpEnd => show_bar(ctx, n.saturating_sub(1)),
            // A tap pins the crosshair where it landed; a second tap lets it go.
            Action::Tap(at) => ctx
                .pinned
                .update(|p| *p = if p.is_some() { None } else { Some(at.into()) }),
        }
    }
}

/// Moves the crosshair to bar `index`, scrolling it into view.
fn show_bar(ctx: Ctx, index: usize) {
    let (width, n) = (ctx.plot_width.get_untracked(), ctx.len.get_untracked());
    if n == 0 {
        return;
    }
    ctx.viewport.update(|v| {
        let visible = v.visible(width, n);
        let bars = if index < visible.start {
            (visible.start - index) as f32
        } else if index >= visible.end {
            -((index + 1 - visible.end) as f32)
        } else {
            0.0
        };
        if bars != 0.0 {
            v.pan(bars * v.spacing);
            v.clamp(n, width);
        }
    });
    let x = ctx.viewport.get_untracked().index_to_x(index, width);
    let y = ctx.crosshair.get_untracked().map_or(0.0, |p| p.y);
    ctx.crosshair.set(Some(CorePoint::new(x, y)));
}

fn start_fling(input: &Shared, ctx: Ctx, velocity: f32) {
    if reduce_motion() {
        return;
    }
    let mut state = input.borrow_mut();
    state.stop_fling();
    state.fling = Some(Fling::new(velocity));
    let weak = Rc::downgrade(input);
    state.fling_task = Some(set_interval(FRAME, move || {
        let Some(input) = weak.upgrade() else { return };
        let mut state = input.borrow_mut();
        let Some(fling) = state.fling.as_mut() else {
            return;
        };
        let dx = fling.step(FRAME.as_secs_f32());
        let active = fling.is_active();
        let (width, n) = (ctx.plot_width.get_untracked(), ctx.len.get_untracked());
        ctx.viewport.update(|v| {
            v.pan(dx);
            v.clamp(n, width);
        });
        if !active {
            state.stop_fling();
        }
    }));
}

/// Wakes the recognizer at its next deadline (a long press), once.
fn schedule_deadline(input: &Shared, ctx: Ctx) {
    let mut state = input.borrow_mut();
    if let Some(task) = state.deadline_task.take() {
        task.cancel();
    }
    let Some(deadline) = state.recognizer.next_deadline_ms() else {
        return;
    };
    let wait = Duration::from_secs_f64(((deadline - state.ms()).max(0.0) + 1.0) / 1000.0);
    let weak = Rc::downgrade(input);
    state.deadline_task = Some(set_timeout(wait, move || {
        let Some(input) = weak.upgrade() else { return };
        let actions = {
            let mut state = input.borrow_mut();
            let t = state.ms();
            state.recognizer.tick(t).actions
        };
        apply(&input, ctx, &actions);
    }));
}

/// A canvas over the chart in a view with `class`, there only while `shown`: each is a bitmap of the chart's size that the
/// platform keeps and composites on every frame, blank or not, and a chart has many more layers than it uses.
fn sheet<C>(
    class: C,
    shown: impl Fn() -> bool + 'static,
    draw: impl Fn() -> Painter + 'static,
) -> impl IntoElement
where
    C: IntoReactive<Option<SharedString>> + 'static,
{
    let draw = Rc::new(draw);
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .app_class(class)
        .child(when(computed(shown), move || {
            let draw = draw.clone();
            canvas(move || draw()).absolute().inset_0()
        }))
}

/// A [`sheet`] drawing `draw` of the frame, clipped to the plot, while the frame has what it draws (`shown`).
fn layer<C>(
    class: C,
    frame: Memo<Frame>,
    shown: impl Fn(&Frame) -> bool + 'static,
    draw: impl Fn(Painter, &Frame) -> Painter + 'static,
) -> impl IntoElement
where
    C: IntoReactive<Option<SharedString>> + 'static,
{
    sheet(
        class,
        move || frame.with(&shown),
        move || {
            let p = Painter::new()
                .fill_style_from_view(SvgPaint::CurrentColor)
                .stroke_style_from_view(SvgPaint::CurrentColor)
                .line_width(px(1.0));
            frame.with(|f| {
                // A partially visible bar can have its center beyond the plot after a pan or zoom.
                let plot = Bounds::new(
                    Point::default(),
                    Size {
                        width: px(f.main.rect.width),
                        height: px(f.date_axis_rect.y),
                    },
                );
                draw(p.begin_path().rect(plot).clip(), f)
            })
        },
    )
}

/// The radius of a selected drawing's handles.
const HANDLE: f32 = 4.0;

/// The dash of a drawing's guide lines.
const DASH: [Points; 2] = [Points(4.0), Points(3.0)];

/// `p` kept inside the price pane: a drawing's points can lie past its edges after a pan or a zoom.
fn in_price_pane(p: Painter, frame: Memo<Frame>) -> Painter {
    let pane = frame.with(|f| f.main.rect);
    p.begin_path()
        .rect(Bounds::new(
            nsh_core::Point {
                x: px(pane.x),
                y: px(pane.y),
            },
            Size {
                width: px(pane.width),
                height: px(pane.height),
            },
        ))
        .clip()
}

/// `points` filled faintly, in the painter's fill.
fn faint_fill(p: Painter, points: &[CorePoint]) -> Painter {
    let Some((first, rest)) = points.split_first() else {
        return p;
    };
    rest.iter()
        .fold(
            p.global_alpha(0.12)
                .begin_path()
                .move_to(px(first.x), px(first.y)),
            |p, q| p.line_to(px(q.x), px(q.y)),
        )
        .close_path()
        .fill()
        .global_alpha(1.0)
}

/// The planned trades' gains, or else their losses, under the drawings' lines.
fn zone_layer(
    class: Prop<Option<SharedString>>,
    sketches: Memo<Vec<DrawingGeometry>>,
    frame: Memo<Frame>,
    gains: bool,
) -> impl IntoElement {
    sheet(
        class,
        move || {
            sketches.with(|all| {
                all.iter()
                    .flat_map(|g| &g.shapes)
                    .any(|shape| matches!(shape, Shape::Zone { gain, .. } if *gain == gains))
            })
        },
        move || {
            let p = Painter::new().fill_style_from_view(SvgPaint::CurrentColor);
            let p = in_price_pane(p, frame);
            sketches.with(|all| {
                all.iter()
                    .flat_map(|g| &g.shapes)
                    .fold(p, |p, shape| match shape {
                        Shape::Zone { points, gain } if *gain == gains => faint_fill(p, points),
                        _ => p,
                    })
            })
        },
    )
}

/// The drawings of color `slot`: their lines, and their fills drawn faint, clipped to the price pane.
fn drawing_layer<C>(
    class: C,
    sketches: Memo<Vec<DrawingGeometry>>,
    frame: Memo<Frame>,
    selected: Signal<Option<String>>,
    slot: usize,
) -> impl IntoElement
where
    C: IntoReactive<Option<SharedString>> + 'static,
{
    sheet(
        class,
        move || sketches.with(|all| all.iter().any(|g| g.color == slot)),
        move || {
            let p = Painter::new()
                .fill_style_from_view(SvgPaint::CurrentColor)
                .stroke_style_from_view(SvgPaint::CurrentColor)
                .line_width(px(1.25));
            let p = in_price_pane(p, frame);
            let selected = selected.get();
            sketches.with(|all| {
                let mine = || all.iter().filter(|g| g.color == slot);
                let p = mine()
                    .flat_map(|g| &g.shapes)
                    .fold(p, |p, shape| match shape {
                        Shape::Fill { points } => faint_fill(p, points),
                        Shape::Line { from, to, dashed } => p
                            .line_dash(if *dashed { &DASH[..] } else { &[] })
                            .begin_path()
                            .move_to(px(from.x), px(from.y))
                            .line_to(px(to.x), px(to.y))
                            .stroke(),
                        Shape::Label { .. } | Shape::Zone { .. } => p,
                    });
                // The selected drawing's points, where a drag moves them.
                mine()
                    .filter(|g| selected.as_deref() == Some(g.id.as_str()))
                    .flat_map(|g| &g.handles)
                    .fold(p.line_dash(&[]), |p, h| {
                        p.begin_path()
                            .arc(
                                px(h.x),
                                px(h.y),
                                px(HANDLE),
                                Radians(0.0),
                                Radians(std::f32::consts::TAU),
                            )
                            .fill()
                    })
            })
        },
    )
}

/// The drawings' labels: notes, levels and ranges, in their colors' classes.
fn drawing_labels(
    sketches: Memo<Vec<DrawingGeometry>>,
    classes: Prop<Vec<SharedString>>,
) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .child(dynamic(move || {
            sketches.with(|all| {
                all.iter()
                    .flat_map(|g| g.shapes.iter().map(move |s| (g.color, s)))
                    .filter_map(|(slot, shape)| {
                        let Shape::Label {
                            at,
                            text: words,
                            align,
                        } = shape
                        else {
                            return None;
                        };
                        let width = text_width(words);
                        let left = match align {
                            LabelAlign::Left => at.x + 2.0,
                            LabelAlign::Right => at.x - width - 2.0,
                            LabelAlign::Center => at.x - width / 2.0,
                        };
                        let class = classes.with(|c| c.get(slot).cloned());
                        Some(
                            text(SharedString::from(words.clone()))
                                .absolute()
                                .left(px(left))
                                .top(px(at.y - 16.0))
                                .text_xs()
                                .tabular_nums()
                                .whitespace_nowrap()
                                .app_class(class),
                        )
                    })
                    .collect::<Vec<_>>()
            })
        }))
}

/// A liquidation band across the price pane: its top and bottom in points, its weight and its estimated size.
struct PaneBand {
    top: f32,
    bottom: f32,
    weight: f64,
    size: f64,
}

/// The bands of `levels` inside the price pane's visible prices; none for bands the core rejects.
fn pane_bands(f: &Frame, levels: &LiquidationLevels) -> Vec<PaneBand> {
    let scale = f.main.scale;
    visible_bands(&liquidation_bands(levels), scale.min, scale.max)
        .unwrap_or_default()
        .into_iter()
        .map(|b| PaneBand {
            top: scale.value_to_y(b.high),
            bottom: scale.value_to_y(b.low),
            weight: b.weight,
            size: b.size,
        })
        .collect()
}

/// The liquidation bands behind the candles, in `class`.
fn liquidation_layer(
    levels: Prop<Option<LiquidationLevels>>,
    class: Prop<Option<SharedString>>,
    frame: Memo<Frame>,
) -> impl IntoElement {
    sheet(
        class,
        move || levels.with(Option::is_some),
        move || {
            let p = Painter::new().fill_style_from_view(SvgPaint::CurrentColor);
            levels.with(|levels| {
                let Some(levels) = levels else { return p };
                frame.with(|f| {
                    let (left, right) = (f.main.rect.x, f.size.width - f.right_axis_width);
                    pane_bands(f, levels).into_iter().fold(p, |p, b| {
                        // 10% to 35% opacity by the band's share of the largest estimate.
                        p.global_alpha(0.1 + 0.25 * b.weight as f32).fill_rect(
                            px(left),
                            px(b.top),
                            px(right - left),
                            px((b.bottom - b.top).max(1.0)),
                        )
                    })
                })
            })
        },
    )
}

/// The bands' estimated sizes at the price pane's left, over the candles, in `class`.
fn liquidation_labels(
    levels: Prop<Option<LiquidationLevels>>,
    class: Prop<Option<SharedString>>,
    frame: Memo<Frame>,
) -> impl IntoElement {
    let placed = computed(move || {
        levels.with(|levels| {
            let Some(levels) = levels else {
                return Vec::new();
            };
            frame.with(|f| {
                let x = f.main.rect.x + 4.0;
                // Under the price pane's two-line legend, inside the pane, and clear of the label kept before.
                let floor = f.main.rect.y + LEGEND_LINE * 2.0 + 4.0;
                let ceiling = f.main.rect.y + f.main.rect.height - LEGEND_LINE;
                let mut kept: Option<f32> = None;
                pane_bands(f, levels)
                    .into_iter()
                    .filter_map(|b| {
                        let y = (b.top + b.bottom) / 2.0 - LEGEND_LINE / 2.0;
                        let clear = (floor..=ceiling).contains(&y)
                            && kept.is_none_or(|k| (y - k).abs() >= LEGEND_LINE);
                        clear.then(|| {
                            kept = Some(y);
                            Label {
                                x,
                                y,
                                // KLine takes no locale: the size reads in English digits.
                                text: liquidation_size_text(levels, b.size, Locale::En).into(),
                            }
                        })
                    })
                    .collect::<Vec<_>>()
            })
        })
    });
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .child(dynamic(move || {
            placed.with(|labels| {
                labels
                    .iter()
                    .map(|l| {
                        text(l.text.clone())
                            .absolute()
                            .left(px(l.x))
                            .top(px(l.y))
                            .text_xs()
                            .tabular_nums()
                            .whitespace_nowrap()
                            .app_class(class)
                    })
                    .collect::<Vec<_>>()
            })
        }))
}

fn paint_grid(p: Painter, f: &Frame) -> Painter {
    let right = f.size.width - f.right_axis_width;
    f.panes().fold(p, |p, pane| {
        pane.ticks.iter().fold(p, |p, t| {
            let y = t.y.round() + 0.5;
            p.begin_path()
                .move_to(px(pane.rect.x), px(y))
                .line_to(px(right), px(y))
                .stroke()
        })
    })
}

/// Candles, volume bars, MACD bars and pane bars of one direction; `None`: flat and close-only sessions.
fn paint_direction(p: Painter, f: &Frame, which: Option<Direction>) -> Painter {
    let mine = |d: Option<Direction>| d.filter(|d| *d != Direction::Flat) == which;
    let candles = f.candles.iter().filter(|c| mine(c.direction));
    let p = match f.chart_type {
        ChartType::Line | ChartType::Area => p,
        ChartType::Ohlc => candles.fold(p, paint_ohlc),
        ChartType::HollowCandle if which == Some(Direction::Up) => candles.fold(p, paint_hollow),
        _ => candles.fold(p, paint_candle),
    };
    let p =
        match &f.volume {
            Some(volume) => volume.bars.iter().filter(|b| mine(b.direction)).fold(
                p.global_alpha(0.5),
                |p, b| {
                    p.fill_rect(
                        px(b.x - b.width / 2.0),
                        px(b.top),
                        px(b.width),
                        px((b.bottom - b.top).max(1.0)),
                    )
                },
            ),
            None => p,
        };
    let sign = match which {
        Some(Direction::Up) => Some(Sign::Positive),
        Some(Direction::Down) => Some(Sign::Negative),
        _ => None,
    };
    let Some(sign) = sign else {
        return p;
    };
    let histograms = f
        .indicators
        .iter()
        .map(|pane| &pane.histogram)
        .chain(f.series.iter().map(|pane| &pane.bars));
    histograms
        .flatten()
        .filter(|b| b.sign == sign)
        .fold(p.global_alpha(0.8), |p, b| {
            let (top, bottom) = (b.top.min(b.bottom), b.top.max(b.bottom));
            p.fill_rect(
                px(b.x - b.width / 2.0),
                px(top),
                px(b.width),
                px((bottom - top).max(1.0)),
            )
        })
}

/// Whether [`paint_direction`] may draw a flat or close-only session.
fn has_flat(f: &Frame) -> bool {
    let flat = |d: Option<Direction>| d.is_none_or(|d| d == Direction::Flat);
    f.candles.iter().any(|c| flat(c.direction))
        || (f.volume.iter()).any(|v| v.bars.iter().any(|b| flat(b.direction)))
}

fn paint_candle(p: Painter, c: &Candle) -> Painter {
    let p = match c.wick {
        Some((top, bottom)) => p
            .begin_path()
            .move_to(px(c.x), px(top))
            .line_to(px(c.x), px(bottom))
            .stroke(),
        None => p,
    };
    // A flat body or a close tick is 1 pt tall, centred on its value.
    let height = c.body.1 - c.body.0;
    let (top, height) = if height < 1.0 {
        (c.body.0 - 0.5, 1.0)
    } else {
        (c.body.0, height)
    };
    p.fill_rect(px(c.x - c.width / 2.0), px(top), px(c.width), px(height))
}

/// A rising session's body outlined, its wick from the body's edges, for hollow candlesticks.
fn paint_hollow(p: Painter, c: &Candle) -> Painter {
    let (top, bottom) = c.body;
    let p = match c.wick {
        Some((high, low)) => p
            .begin_path()
            .move_to(px(c.x), px(high))
            .line_to(px(c.x), px(top))
            .move_to(px(c.x), px(bottom))
            .line_to(px(c.x), px(low))
            .stroke(),
        None => p,
    };
    if bottom - top < 1.0 {
        return paint_candle(p, &Candle { wick: None, ..*c });
    }
    // Inset half a stroke so the outline keeps the filled body's width.
    let (left, width) = (c.x - c.width / 2.0 + 0.5, (c.width - 1.0).max(0.0));
    p.stroke_rect(Bounds::new(
        Point {
            x: px(left),
            y: px(top + 0.5),
        },
        Size {
            width: px(width),
            height: px(bottom - top - 1.0),
        },
    ))
}

/// An OHLC bar: the high-low stem, the open ticked left, the close right. A close-only session is its close tick.
fn paint_ohlc(p: Painter, c: &Candle) -> Painter {
    let half = c.width / 2.0;
    let Some((high, low)) = c.wick else {
        let y = c.body.0;
        return p
            .begin_path()
            .move_to(px(c.x - half), px(y))
            .line_to(px(c.x + half), px(y))
            .stroke();
    };
    // The body's top is the higher of open and close: the close for a rise.
    let (open, close) = match c.direction {
        Some(Direction::Up) => (c.body.1, c.body.0),
        _ => (c.body.0, c.body.1),
    };
    p.begin_path()
        .move_to(px(c.x), px(high))
        .line_to(px(c.x), px(low))
        .move_to(px(c.x - half), px(open))
        .line_to(px(c.x), px(open))
        .move_to(px(c.x), px(close))
        .line_to(px(c.x + half), px(close))
        .stroke()
}

/// The line chart's close line, and for an area its faint fill down to the price pane's bottom.
fn paint_price_line(p: Painter, f: &Frame) -> Painter {
    let (true, Some(points)) = (f.chart_type.is_line(), &f.close_line) else {
        return p;
    };
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return p;
    };
    let p = if f.chart_type == ChartType::Area {
        let bottom = f.main.rect.bottom();
        points
            .iter()
            .fold(
                p.global_alpha(0.15)
                    .begin_path()
                    .move_to(px(first.x), px(bottom)),
                |p, q| p.line_to(px(q.x), px(q.y)),
            )
            .line_to(px(last.x), px(bottom))
            .close_path()
            .fill()
            .global_alpha(1.0)
    } else {
        p
    };
    stroke_segments(p.line_width(px(1.5)), std::iter::once(points.as_slice()))
}

/// The studies' lines of slot `i`: the overlay's line `i`, each indicator pane's line `i` and the volume's average `i`.
fn study_lines(f: &Frame, i: usize) -> impl Iterator<Item = &Polyline> {
    f.overlays
        .get(i)
        .into_iter()
        .chain(
            f.indicators
                .iter()
                .filter_map(move |pane| pane.lines.get(i)),
        )
        .chain(f.volume.iter().filter_map(move |v| v.overlays.get(i)))
}

/// The line panes' lines of slot `i`: the `i`th one's, then every [`SERIES_SLOTS`]th after it.
fn pane_lines(f: &Frame, i: usize) -> impl Iterator<Item = &Vec<Vec<CorePoint>>> {
    f.series
        .iter()
        .filter(|pane| pane.style == SeriesStyle::Line)
        .skip(i)
        .step_by(SERIES_SLOTS)
        .map(|pane| &pane.line)
}

/// Whether [`paint_series`] draws anything in slot `i`.
fn has_series(f: &Frame, i: usize) -> bool {
    study_lines(f, i).next().is_some()
        || pane_lines(f, i).next().is_some()
        || (i == 0 && f.close_line.is_some())
}

/// The lines of slot `i`: the studies' and the line panes'. The close line, when shown, is slot 0's.
fn paint_series(p: Painter, f: &Frame, i: usize) -> Painter {
    let (dots, lines): (Vec<_>, Vec<_>) = study_lines(f, i).partition(|line| line.kind.is_dots());
    let lines = lines.into_iter().map(|line| &line.segments);
    let p = lines
        .chain(pane_lines(f, i))
        .fold(p.line_width(px(1.25)), |p, segments| {
            stroke_segments(p, segments.iter().map(Vec::as_slice))
        });
    let p = dots
        .iter()
        .flat_map(|line| line.segments.iter().flatten())
        .fold(p.line_width(px(1.0)), |p, q| {
            p.begin_path()
                .arc(px(q.x), px(q.y), px(DOT_RADIUS), 0.0, std::f32::consts::TAU)
                .stroke()
        });
    match (&f.close_line, i) {
        // A line or area chart draws its close line in its own class.
        (Some(points), 0) if !f.chart_type.is_line() => {
            stroke_segments(p, std::iter::once(points.as_slice()))
        }
        _ => p,
    }
}

/// The radius of a dot series' dots (`SAR`), in points.
const DOT_RADIUS: f32 = 1.75;

fn stroke_segments<'a>(p: Painter, segments: impl Iterator<Item = &'a [CorePoint]>) -> Painter {
    segments.fold(p, |p, points| {
        let Some((first, rest)) = points.split_first() else {
            return p;
        };
        rest.iter()
            .fold(p.begin_path().move_to(px(first.x), px(first.y)), |p, q| {
                p.line_to(px(q.x), px(q.y))
            })
            .stroke()
    })
}

fn crosshair_layer(
    class: Prop<Option<SharedString>>,
    frame: Memo<Frame>,
    position: Memo<Option<CorePoint>>,
) -> impl IntoElement {
    sheet(
        class,
        move || position.with(Option::is_some),
        move || {
            let p = Painter::new()
                .stroke_style_from_view(SvgPaint::CurrentColor)
                .line_width(px(1.0))
                .line_dash(&[px(4.0), px(3.0)]);
            let Some(at) = position.get() else {
                return p;
            };
            let x = at.x.round() + 0.5;
            frame.with(|f| {
                let bottom = f.date_axis_rect.y;
                let right = f.size.width - f.right_axis_width;
                let y = at.y.clamp(0.0, bottom).round() + 0.5;
                p.begin_path()
                    .move_to(px(x), px(0.0))
                    .line_to(px(x), px(bottom))
                    .stroke()
                    .begin_path()
                    .move_to(px(0.0), px(y))
                    .line_to(px(right), px(y))
                    .stroke()
            })
        },
    )
}

/// One text label placed at `x`, `y` in points.
#[derive(Clone, PartialEq)]
struct Label {
    x: f32,
    y: f32,
    text: SharedString,
}

impl Label {
    /// The box the label's text takes, grown by `pad` on each side (a tag's padding).
    fn boxed(&self, pad: f32) -> Rect {
        Rect {
            x: self.x,
            y: self.y,
            width: text_width(&self.text) + pad * 2.0,
            height: LEGEND_LINE + 2.0,
        }
    }
}

fn overlaps(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
}

fn text_width(text: &str) -> f32 {
    measure_text(LABEL_FONT, text).0
}

/// The value labels at the right of each pane, the dates under the panes, and the last price.
fn labels(
    frame: Memo<Frame>,
    tags: Memo<Vec<Label>>,
    class: Prop<Option<SharedString>>,
    session: Prop<KLineSession>,
) -> impl IntoElement {
    let placed = computed(move || {
        let session = session.get();
        let mut out = frame.with(|f| {
            let x = f.size.width - f.right_axis_width + 4.0;
            let panes = f.panes();
            // A label that would cross its pane's edge would run into the next pane's labels.
            let inside = |rect: &Rect, y: f32| y - 7.0 >= rect.y && y + 7.0 <= rect.y + rect.height;
            // The last price is labelled only while it lies within the price pane's range.
            let last = f.last_price.as_ref().filter(|l| inside(&f.main.rect, l.y));
            let mut out: Vec<Label> = panes
                .flat_map(|pane| {
                    let rect = pane.rect;
                    let is_main = std::ptr::eq(pane, &f.main);
                    // A price label that the last price's label would cover gives way to it.
                    let covered =
                        move |y: f32| is_main && last.is_some_and(|l| (y - l.y).abs() < 14.0);
                    // A label too close to the one kept before it in a short pane gives way.
                    let mut kept: Option<f32> = None;
                    pane.ticks
                        .iter()
                        .filter(move |t| inside(&rect, t.y) && !covered(t.y))
                        .filter(move |t| {
                            let clear = kept.is_none_or(|y| (t.y - y).abs() >= 14.0);
                            if clear {
                                kept = Some(t.y);
                            }
                            clear
                        })
                        .map(move |t| Label {
                            x,
                            y: t.y - 7.0,
                            text: t.label.clone().into(),
                        })
                })
                .collect();
            if let Some(last) = last {
                out.push(Label {
                    x,
                    y: last.y - 7.0,
                    text: price(&f.main.scale, last.value).into(),
                });
            }
            let y = f.date_axis_rect.y + 3.0;
            out.extend(f.date_ticks.iter().map(|t| {
                let date = f.date(t.index).unwrap_or("");
                Label {
                    x: t.x + 3.0,
                    y,
                    text: date_label(date, t.kind, session).into(),
                }
            }));
            out
        });
        // A label under a crosshair tag gives way, so none of it shows around the tag's edges.
        tags.with(|tags| {
            out.retain(|l| {
                !tags
                    .iter()
                    .any(|t| overlaps(&l.boxed(0.0), &t.boxed(TAG_PAD)))
            })
        });
        out
    });
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .child(dynamic(move || {
            placed.with(|labels| {
                labels
                    .iter()
                    .map(|l| {
                        text(l.text.clone())
                            .absolute()
                            .left(px(l.x))
                            .top(px(l.y))
                            .text_xs()
                            .tabular_nums()
                            .whitespace_nowrap()
                            .app_class(class)
                    })
                    .collect::<Vec<_>>()
            })
        }))
}

pub(crate) fn date_label(date: &str, kind: DateTickKind, session: KLineSession) -> String {
    if session == KLineSession::Continuous {
        // The core ticks only the timestamps it parses.
        let Some(t) = UtcDateTime::parse(date) else {
            return String::new();
        };
        return match kind {
            DateTickKind::Year => format!("{:04}", t.year),
            DateTickKind::Month => format!("{:04}-{:02}", t.year, t.month),
            DateTickKind::Day => format!("{:02}-{:02}", t.month, t.day),
            DateTickKind::Time => format!("{:02}:{:02}", t.hour, t.minute),
        };
    }
    let (year, rest) = date.split_once('-').unwrap_or((date, ""));
    match kind {
        DateTickKind::Year => year.to_owned(),
        DateTickKind::Month => format!("{year}-{}", rest.split('-').next().unwrap_or("")),
        DateTickKind::Day | DateTickKind::Time => rest.to_owned(),
    }
}

/// A bar's date as the reader sees it: as written for a trading session, `2026-12-04 08:00 UTC` for a continuous one.
fn bar_date(date: &str, session: KLineSession) -> String {
    match (session, UtcDateTime::parse(date)) {
        (KLineSession::Continuous, Some(t)) => t.minute_text(),
        _ => date.to_owned(),
    }
}

/// The legends, one at the top of each pane, in the space the layout keeps clear for them: the session and the
/// overlay's values on the price pane, the volume and its averages on the volume pane, the indicator's values on its
/// pane, each sub-pane's name and value on it. They read the session under the crosshair, else the last one, so their
/// size never changes on hover. Each line stays on one line; what does not fit is clipped.
fn legend(
    frame: Memo<Frame>,
    row: Memo<Option<Readout>>,
    panes: Prop<Vec<KLinePaneSpec>>,
    session: Prop<KLineSession>,
    class: Prop<Option<SharedString>>,
    (compares, compare_classes): (Prop<Vec<KLineCompare>>, Prop<Vec<SharedString>>),
) -> impl IntoElement {
    let item = |s: String| {
        text(s)
            .text_xs()
            .tabular_nums()
            .whitespace_nowrap()
            .flex_shrink_0()
    };
    let row_of = move |x: f32, y: f32, width: f32, items: Vec<Text>| {
        view()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(width.max(0.0)))
            .h(px(LEGEND_LINE))
            .overflow_hidden()
            .flex_row()
            // Wrap whole fields out of the clipped line instead of showing a partial price.
            .flex_wrap()
            .content_start()
            .gap_y(px(LEGEND_LINE))
            .gap_x(px(8.0))
            .children(items)
    };
    let line = move |x: f32, y: f32, width: f32, items: Vec<String>| {
        let items = items.into_iter().map(|s| item(s).app_class(class));
        row_of(x, y, width, items.collect())
    };
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .child(dynamic(move || {
            frame.with(|f| {
                row.with(|r| {
                    let Some(r) = r else {
                        return Vec::new();
                    };
                    let x = f.main.rect.x + 6.0;
                    let width = f.main.rect.width - 12.0;
                    let values = |pane: PaneOf| {
                        r.indicators
                            .iter()
                            .filter(|v| pane_of(v.kind) == pane)
                            .filter_map(|v| {
                                let value = v.value?;
                                // Volume averages read like the volume axis (9.46M), prices like prices.
                                let text = match pane {
                                    PaneOf::Volume => volume(value),
                                    _ => number(value),
                                };
                                Some(format!("{} {text}", series_name(v.kind)))
                            })
                            .collect::<Vec<_>>()
                    };
                    let top = f.main.rect.y + 2.0;
                    let height = session_height(f.size.width, f.size.height);
                    let mut items = session_items(r, session.get());
                    let ohl = (height > LEGEND_LINE).then(|| items.split_off(2));
                    let mut lines = vec![line(x, top, width, items)];
                    if let Some(ohl) = ohl {
                        lines.push(line(x, top + LEGEND_LINE, width, ohl));
                    }
                    // The compared instruments come first: a narrow legend drops the averages before them.
                    let compared = compared_items(frame, compares, r.index)
                        .into_iter()
                        .enumerate()
                        .map(|(i, s)| {
                            item(s).app_class(
                                compare_classes
                                    .with(|c| c.get(i).cloned())
                                    .or_else(|| class.get()),
                            )
                        });
                    let averages = values(PaneOf::Main)
                        .into_iter()
                        .map(|s| item(s).app_class(class));
                    lines.push(row_of(
                        x,
                        top + height,
                        width,
                        compared.chain(averages).collect(),
                    ));
                    if let Some(v) = &f.volume {
                        let mut items = r
                            .volume
                            .map(|v| vec![format!("VOL {}", volume(v))])
                            .unwrap_or_default();
                        items.extend(values(PaneOf::Volume));
                        lines.push(line(x, v.pane.rect.y + 1.0, width, items));
                    }
                    for i in &f.indicators {
                        lines.push(line(
                            x,
                            i.pane.rect.y + 1.0,
                            width,
                            values(PaneOf::Indicator(i.family)),
                        ));
                    }
                    panes.with(|specs| {
                        for ((pane, spec), value) in f.series.iter().zip(specs).zip(&r.series) {
                            let item = match value {
                                Some(v) => format!("{} {}", spec.label, figure(*v)),
                                None => spec.label.to_string(),
                            };
                            lines.push(line(x, pane.pane.rect.y + 1.0, width, vec![item]));
                        }
                    });
                    lines
                })
            })
        }))
}

/// Each compared instrument's name and its change at bar `index` since the first bar on screen. The latest bar, which
/// the legend reads without a crosshair, can be past the right edge: the change is then the last bar on screen's.
fn compared_items(
    frame: Memo<Frame>,
    compares: Prop<Vec<KLineCompare>>,
    index: usize,
) -> Vec<String> {
    frame.with(|f| {
        let index = index.min(f.visible.end.saturating_sub(1));
        compares.with(|all| {
            all.iter()
                .zip(&f.compares)
                .map(|(c, line)| match line.change(index) {
                    Some(change) => format!("{} {change:+.2}%", c.name),
                    None => c.name.to_string(),
                })
                .collect()
        })
    })
}

/// Which pane's legend a line's value belongs to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PaneOf {
    Main,
    Volume,
    Indicator(SubPaneFamily),
}

fn pane_of(kind: kline::SeriesKind) -> PaneOf {
    use kline::SeriesKind as K;
    match kind {
        K::Ma(_) | K::Ema(_) | K::BollUpper | K::BollMid | K::BollLower => PaneOf::Main,
        K::VolMa(_) => PaneOf::Volume,
        K::MacdDif | K::MacdDea | K::MacdHistogram => PaneOf::Indicator(SubPaneFamily::Macd),
        K::Rsi(_) => PaneOf::Indicator(SubPaneFamily::Rsi),
        K::KdjK | K::KdjD | K::KdjJ => PaneOf::Indicator(SubPaneFamily::Kdj),
        K::Study { name, .. } if name.is_main_overlay() => PaneOf::Main,
        K::Study { name, .. } => PaneOf::Indicator(SubPaneFamily::Study(name)),
    }
}

/// A session's date and prices, for the price pane's legend (its volume is on the volume pane's).
fn session_items(r: &Readout, session: KLineSession) -> Vec<String> {
    // The date and close stay together when the OHLC readout takes a second line.
    let change = r
        .change_pct
        .map(|c| format!(" {c:+.2}%"))
        .unwrap_or_default();
    let mut items = vec![
        bar_date(&r.date, session),
        format!("C {}{change}", number(r.close)),
    ];
    if let (Some(o), Some(h), Some(l)) = (r.open, r.high, r.low) {
        items.extend([
            format!("O {}", number(o)),
            format!("H {}", number(h)),
            format!("L {}", number(l)),
        ]);
    }
    items
}

pub(crate) fn series_name(kind: kline::SeriesKind) -> String {
    kind.label()
}

/// A value on `scale`'s axis as its label reads: the change in percent on a percent scale, else the number.
fn price(scale: &Scale, v: f64) -> String {
    match scale.percent(v) {
        Some(pct) => kline::layout::format_percent(pct, 2),
        None => number(v),
    }
}

fn number(v: f64) -> String {
    let digits = if v.abs() >= 1000.0 {
        0
    } else if v.abs() >= 1.0 {
        2
    } else {
        4
    };
    format!("{v:.digits$}")
}

/// A sub-pane's value in its legend: compact from ten thousand up, like the volume, else four significant digits, so
/// a funding rate of 0.000125 keeps its figures.
fn figure(v: f64) -> String {
    if v.abs() >= 1e4 {
        return volume(v);
    }
    if v == 0.0 {
        return "0".to_owned();
    }
    let digits = (3 - v.abs().log10().floor() as i32).clamp(0, 8) as usize;
    format!("{v:.digits$}")
}

/// The crosshair's tags: its value on the right axis of the pane under it, and its session's date under the panes,
/// centred on the session and kept inside the plot.
fn tag_spots(
    frame: Memo<Frame>,
    position: Memo<Option<CorePoint>>,
    hovered: Memo<Option<usize>>,
    session: Prop<KLineSession>,
) -> Memo<Vec<Label>> {
    computed(move || {
        let (Some(at), Some(index)) = (position.get(), hovered.get()) else {
            return Vec::new();
        };
        let session = session.get();
        frame.with(|f| {
            let mut out = Vec::new();
            if let Some(pane) = f
                .panes()
                .find(|p| at.y >= p.rect.y && at.y <= p.rect.bottom())
            {
                let value = pane.scale.y_to_value(at.y);
                out.push(Label {
                    x: f.size.width - f.right_axis_width + 1.0,
                    y: at.y - 9.0,
                    text: price(&pane.scale, value).into(),
                });
            }
            if let Some(date) = f.date(index) {
                let date = bar_date(date, session);
                let width = text_width(&date) + TAG_PAD * 2.0;
                out.push(Label {
                    x: (at.x - width / 2.0).clamp(0.0, (f.main.rect.width - width).max(0.0)),
                    y: f.date_axis_rect.y + 1.0,
                    text: SharedString::from(date),
                });
            }
            out
        })
    })
}

fn tags(
    placed: Memo<Vec<Label>>,
    class: Prop<Option<SharedString>>,
    label: Prop<Option<SharedString>>,
) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .child(dynamic(move || {
            placed.with(|tags| {
                tags.iter()
                    .map(|t| {
                        view()
                            .absolute()
                            .left(px(t.x))
                            .top(px(t.y))
                            .app_class(class)
                            .child(
                                text(t.text.clone())
                                    .text_xs()
                                    .tabular_nums()
                                    .whitespace_nowrap()
                                    .app_class(label),
                            )
                    })
                    .collect::<Vec<_>>()
            })
        }))
}

fn volume(v: f64) -> String {
    match v.abs() {
        a if a >= 1e9 => format!("{:.2}B", v / 1e9),
        a if a >= 1e6 => format!("{:.2}M", v / 1e6),
        a if a >= 1e3 => format!("{:.2}K", v / 1e3),
        _ => format!("{v:.0}"),
    }
}

/// What screen readers hear as the chart's value: the session under the crosshair, with its markers' labels.
fn describe(
    r: &Readout,
    session: KLineSession,
    markers: &[(usize, KLineMarker)],
    compared: &[String],
) -> std::sync::Arc<str> {
    let mut s = format!("{}, close {}", bar_date(&r.date, session), number(r.close));
    if let (Some(o), Some(h), Some(l)) = (r.open, r.high, r.low) {
        s.push_str(&format!(
            ", open {}, high {}, low {}",
            number(o),
            number(h),
            number(l)
        ));
    }
    if let Some(c) = r.change_pct {
        s.push_str(&format!(", {c:+.2}%"));
    }
    if let Some(v) = r.volume {
        s.push_str(&format!(", volume {}", volume(v)));
    }
    for item in compared {
        s.push_str(&format!(", {item}"));
    }
    for (_, marker) in markers.iter().filter(|(i, _)| *i == r.index) {
        if let Some(label) = &marker.label {
            s.push_str(&format!(", {label}"));
        }
    }
    s.into()
}

/// How a marker is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Glyph {
    /// A corporate action: a dot.
    Event,
    /// A long signal: an arrow up.
    Long,
    /// A short signal: an arrow down.
    Short,
    /// A risk note: a square under the bar.
    Risk,
}

/// A marker placed on its bar: its glyph's center and its label, if it has one with room for it.
#[derive(Clone, PartialEq)]
struct PlacedMarker {
    glyph: Glyph,
    x: f32,
    y: f32,
    label: Option<Label>,
}

/// The distance from a bar's end to the first marker's center, and between stacked markers, in points.
const MARKER_GAP: f32 = 8.0;
/// A marker glyph's half size, in points.
const MARKER_RADIUS: f32 = 3.5;

/// Each marker on a visible bar, its glyph off the bar's high (an event, a short) or low (a long, a risk note), further out for
/// each marker on that side of the bar before it. A glyph with no room on its side inside the price pane, under its
/// legend, goes to the other side; a label that would cross the plot's edge or another label is left out.
fn place_markers(
    frame: Memo<Frame>,
    on_bars: Memo<Vec<(usize, KLineMarker)>>,
    ctx: Ctx,
) -> Memo<Vec<PlacedMarker>> {
    computed(move || {
        let plot = ctx.plot_width.get();
        frame.with(|f| {
            on_bars.with(|markers| {
                let floor = f.main.rect.y + LEGEND_LINE * 2.0 + 4.0 + MARKER_RADIUS;
                let ceiling = f.main.rect.bottom() - MARKER_RADIUS;
                let mut stacked: Vec<(usize, bool)> = Vec::new();
                let mut kept: Vec<Rect> = Vec::new();
                markers
                    .iter()
                    .filter_map(|(index, marker)| {
                        let c = f
                            .candles
                            .binary_search_by_key(index, |c| c.index)
                            .ok()
                            .map(|i| &f.candles[i])?;
                        let (top, bottom) = c.wick.unwrap_or(c.body);
                        let glyph = match marker.signal {
                            Some(SignalSide::Long) => Glyph::Long,
                            Some(SignalSide::Short) => Glyph::Short,
                            None if marker.risk == Some(true) => Glyph::Risk,
                            None => Glyph::Event,
                        };
                        let at = |above: bool, stacked: &[(usize, bool)]| {
                            let n = stacked.iter().filter(|s| **s == (*index, above)).count();
                            let out = MARKER_GAP + n as f32 * (MARKER_RADIUS * 2.0 + 3.0);
                            if above { top - out } else { bottom + out }
                        };
                        let mut above = !matches!(glyph, Glyph::Long | Glyph::Risk);
                        let mut y = at(above, &stacked);
                        if !(floor..=ceiling).contains(&y) {
                            above = !above;
                            y = at(above, &stacked);
                        }
                        if !(floor..=ceiling).contains(&y) {
                            return None;
                        }
                        stacked.push((*index, above));
                        // Right of the glyph, else left of it near the plot's right edge.
                        let label = marker.label.as_ref().and_then(|text| {
                            let width = text_width(text) + TAG_PAD * 2.0;
                            let right = c.x + MARKER_RADIUS + 2.0;
                            let x = if right + width <= plot {
                                right
                            } else {
                                c.x - MARKER_RADIUS - 2.0 - width
                            };
                            let label = Label {
                                x,
                                y: y - (LEGEND_LINE + 2.0) / 2.0,
                                text: text.clone(),
                            };
                            let rect = label.boxed(TAG_PAD);
                            let clear = x >= 0.0
                                && rect.right() <= plot
                                && !kept.iter().any(|k| overlaps(k, &rect));
                            clear.then(|| {
                                kept.push(rect);
                                label
                            })
                        });
                        Some(PlacedMarker {
                            glyph,
                            x: c.x,
                            y,
                            label,
                        })
                    })
                    .collect()
            })
        })
    })
}

/// The glyphs of the markers drawn as `glyph`, in `class`'s fill.
fn marker_layer<C>(class: C, placed: Memo<Vec<PlacedMarker>>, glyph: Glyph) -> impl IntoElement
where
    C: IntoReactive<Option<SharedString>> + 'static,
{
    let r = MARKER_RADIUS;
    sheet(
        class,
        move || placed.with(|all| all.iter().any(|m| m.glyph == glyph)),
        move || {
            let p = Painter::new().fill_style_from_view(SvgPaint::CurrentColor);
            placed.with(|placed| {
                placed
                    .iter()
                    .filter(|m| m.glyph == glyph)
                    .fold(p, |p, m| match glyph {
                        Glyph::Event => p
                            .begin_path()
                            .arc(px(m.x), px(m.y), px(r), 0.0, std::f32::consts::TAU)
                            .fill(),
                        Glyph::Long => p
                            .begin_path()
                            .move_to(px(m.x), px(m.y - r - 0.5))
                            .line_to(px(m.x + r + 0.5), px(m.y + r))
                            .line_to(px(m.x - r - 0.5), px(m.y + r))
                            .close_path()
                            .fill(),
                        Glyph::Short => p
                            .begin_path()
                            .move_to(px(m.x), px(m.y + r + 0.5))
                            .line_to(px(m.x + r + 0.5), px(m.y - r))
                            .line_to(px(m.x - r - 0.5), px(m.y - r))
                            .close_path()
                            .fill(),
                        Glyph::Risk => {
                            p.fill_rect(px(m.x - r), px(m.y - r), px(r * 2.0), px(r * 2.0))
                        }
                    })
            })
        },
    )
}

/// The markers' labels, boxed in `tag_class` like the crosshair's tags: an event's in `event_class`'s text color, a
/// risk note's in `risk_class`'s, a signal's in the axis labels' classes.
fn marker_labels(
    placed: Memo<Vec<PlacedMarker>>,
    event_class: Prop<Option<SharedString>>,
    risk_class: Prop<Option<SharedString>>,
    label_class: Prop<Option<SharedString>>,
    tag_class: Prop<Option<SharedString>>,
) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .child(dynamic(move || {
            placed.with(|placed| {
                placed
                    .iter()
                    .filter_map(|m| {
                        let l = m.label.as_ref()?;
                        let class = match m.glyph {
                            Glyph::Event => event_class.get(),
                            Glyph::Risk => risk_class.get().or_else(|| label_class.get()),
                            Glyph::Long | Glyph::Short => label_class.get(),
                        };
                        Some(
                            view()
                                .absolute()
                                .left(px(l.x))
                                .top(px(l.y))
                                .app_class(tag_class)
                                .child(
                                    text(l.text.clone())
                                        .text_xs()
                                        .whitespace_nowrap()
                                        .app_class(class),
                                ),
                        )
                    })
                    .collect::<Vec<_>>()
            })
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bars(dates: &[&str]) -> Vec<Bar> {
        dates
            .iter()
            .map(|d| Bar {
                date: (*d).to_owned(),
                open: None,
                high: None,
                low: None,
                close: 1.0,
                volume: None,
            })
            .collect()
    }

    #[test]
    fn a_linked_range_covers_the_bars_inside_it() {
        // A weekly chart takes a daily chart's dates.
        let weeks = bars(&["2026-11-02", "2026-11-09", "2026-11-16", "2026-11-23"]);
        assert_eq!(
            linked_span(&weeks, "2026-11-05", "2026-11-20"),
            Some((1, 2))
        );
        assert_eq!(
            linked_span(&weeks, "2026-11-02", "2026-11-23"),
            Some((0, 3))
        );
        assert_eq!(linked_span(&weeks, "2026-11-10", "2026-11-12"), None);
        assert_eq!(linked_span(&weeks, "2026-10-01", "2026-10-30"), None);
    }

    #[test]
    fn a_linked_crosshair_falls_on_the_last_bar_on_or_before_its_date() {
        let weeks = bars(&["2026-11-02", "2026-11-09", "2026-11-16"]);
        assert_eq!(linked_bar(&weeks, "2026-11-11"), Some(1));
        assert_eq!(linked_bar(&weeks, "2026-11-16"), Some(2));
        assert_eq!(linked_bar(&weeks, "2026-12-31"), Some(2));
        assert_eq!(linked_bar(&weeks, "2026-10-31"), None);
    }
}
