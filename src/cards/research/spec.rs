//! The data of the research cards and charts, as a market-data tool returns it. Percentages are numbers of percent.

use nsh_core::prelude::*;

use crate::base::Tilt;
use crate::cards::spec::{MetricKind, Unit};

/// A quote's headline and key figures.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct QuoteSnapshot {
    /// ISO date-time or date of the quote.
    pub as_of: SharedString,
    /// Security name.
    pub name: SharedString,
    /// Ticker.
    pub symbol: SharedString,
    /// ISO 4217 code of the prices.
    pub currency: SharedString,
    /// Last price.
    pub price: f64,
    /// Change from the previous close.
    #[prop(skip_none)]
    pub change: Option<f64>,
    /// Change from the previous close, in percent.
    #[prop(skip_none)]
    pub change_percent: Option<f64>,
    /// Where the session stands ("Close", "Live"), shown after the currency.
    #[prop(skip_none)]
    pub session: Option<SharedString>,
    /// After-hours or pre-market price.
    #[prop(skip_none)]
    pub extended: Option<ExtendedQuote>,
    /// Session open.
    #[prop(skip_none)]
    pub open: Option<f64>,
    /// Session high.
    #[prop(skip_none)]
    pub high: Option<f64>,
    /// Session low.
    #[prop(skip_none)]
    pub low: Option<f64>,
    /// Previous close.
    #[prop(skip_none)]
    pub previous_close: Option<f64>,
    /// Turnover, in ones of the currency.
    #[prop(skip_none)]
    pub turnover: Option<f64>,
    /// Market capitalization, in ones of the currency.
    #[prop(skip_none)]
    pub market_cap: Option<f64>,
    /// Price to earnings.
    #[prop(skip_none)]
    pub pe: Option<f64>,
    /// Dividend yield, in percent.
    #[prop(skip_none)]
    pub dividend_yield_percent: Option<f64>,
    /// 52-week low.
    #[prop(skip_none)]
    pub week52_low: Option<f64>,
    /// 52-week high.
    #[prop(skip_none)]
    pub week52_high: Option<f64>,
}

/// An after-hours or pre-market price.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ExtendedQuote {
    /// Its session ("After hours").
    pub label: SharedString,
    /// Price.
    pub price: f64,
    /// Change from the regular close, in percent.
    #[prop(skip_none)]
    pub change_percent: Option<f64>,
}

/// A broker's rating.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum Rating {
    #[default]
    Buy,
    Hold,
    Sell,
}

/// A broker's rating and target change.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct TargetChange {
    /// ISO date.
    pub date: SharedString,
    /// The broker.
    pub firm: SharedString,
    /// Its rating now.
    pub rating: Rating,
    /// Its previous target, when it had one.
    #[prop(skip_none)]
    pub from: Option<f64>,
    /// Its target now.
    pub to: f64,
}

/// Analysts' price targets and ratings.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct AnalystSnapshot {
    /// ISO date of the consensus.
    pub as_of: SharedString,
    /// ISO 4217 code of the prices.
    pub currency: SharedString,
    /// The window the consensus covers ("90 days").
    #[prop(skip_none)]
    pub window: Option<SharedString>,
    /// Current price.
    pub price: f64,
    /// Lowest target.
    pub target_low: f64,
    /// Mean target.
    pub target_mean: f64,
    /// Highest target.
    pub target_high: f64,
    /// Brokers rating buy.
    pub buy: u32,
    /// Brokers rating hold.
    pub hold: u32,
    /// Brokers rating sell.
    pub sell: u32,
    /// Recent changes, newest first.
    pub changes: Vec<TargetChange>,
}

/// A security a headline concerns, with its move.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct NewsSymbol {
    /// Security name.
    pub name: SharedString,
    /// Today's move, in percent.
    #[prop(skip_none)]
    pub change_percent: Option<f64>,
}

/// A headline.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct NewsItem {
    /// Time as the tool writes it ("14:32").
    pub time: SharedString,
    /// The headline.
    pub title: SharedString,
    /// The publisher.
    pub source: SharedString,
    /// How it reads for the holder.
    pub sentiment: Tilt,
    /// The securities it concerns.
    pub symbols: Vec<NewsSymbol>,
}

/// Headlines, newest first.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct NewsSnapshot {
    /// ISO date-time of the list.
    pub as_of: SharedString,
    /// The headlines.
    pub items: Vec<NewsItem>,
}

/// How much an economic event usually moves markets, as the tool rates it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, PropEnum)]
pub enum EventImportance {
    #[default]
    Low,
    Medium,
    High,
}

/// A data release, a rate decision or a speech.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct EconomicEvent {
    /// ISO date, in the calendar's time zone.
    pub date: SharedString,
    /// Time of day, `HH:MM`; absent for an event without one, such as a market holiday.
    #[prop(skip_none)]
    pub time: Option<SharedString>,
    /// The economy it concerns, as the tool writes it ("US").
    pub region: SharedString,
    /// The event's name.
    pub title: SharedString,
    /// The period it reports ("Nov").
    #[prop(skip_none)]
    pub period: Option<SharedString>,
    /// How much it usually moves markets.
    pub importance: EventImportance,
    /// What the figures measure, which decides how they are written.
    #[prop(default)]
    pub kind: MetricKind,
    /// The scale of an amount.
    #[prop(default)]
    pub unit: Unit,
    /// The released figure; absent until it is out.
    #[prop(skip_none)]
    pub actual: Option<f64>,
    /// The consensus before the release.
    #[prop(skip_none)]
    pub forecast: Option<f64>,
    /// The period before's figure.
    #[prop(skip_none)]
    pub previous: Option<f64>,
}

/// Economic events, past and to come.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct EconomicCalendarSnapshot {
    /// ISO date-time of the list.
    pub as_of: SharedString,
    /// The time zone of the dates and times, as the reader knows it ("HKT").
    pub time_zone: SharedString,
    /// The events, in any order.
    pub events: Vec<EconomicEvent>,
}

/// A tile of a heat map.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct TreemapItem {
    /// Name.
    pub label: SharedString,
    /// Its area: market value, weight.
    pub weight: f64,
    /// Its move, in percent: the tile's color.
    pub change_percent: f64,
}

/// A heat map of securities or sectors.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct TreemapSnapshot {
    /// ISO date.
    pub as_of: SharedString,
    /// The tiles.
    pub items: Vec<TreemapItem>,
}

/// A company in a peer table.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PeerRow {
    /// Name.
    pub name: SharedString,
    /// Ticker.
    pub symbol: SharedString,
    /// Last price.
    pub price: f64,
    /// Today's move, in percent.
    #[prop(skip_none)]
    pub change_percent: Option<f64>,
    /// Market capitalization, in ones of the currency.
    #[prop(skip_none)]
    pub market_cap: Option<f64>,
    /// Price to earnings.
    #[prop(skip_none)]
    pub pe: Option<f64>,
    /// Revenue growth, in percent.
    #[prop(skip_none)]
    pub revenue_growth_percent: Option<f64>,
    /// Recent closes, oldest first.
    #[prop(skip_none)]
    pub trend: Option<Vec<f64>>,
}

/// A company and its peers.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct PeerTableSnapshot {
    /// ISO date.
    pub as_of: SharedString,
    /// The companies; the subject first.
    pub rows: Vec<PeerRow>,
    /// Whether the first row is the company the reader asked about (it is marked).
    #[prop(default)]
    pub first_is_subject: bool,
    /// How many days the trends cover.
    #[prop(skip_none)]
    pub trend_days: Option<u32>,
}

/// A step of a bridge from one total to another.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct WaterfallStep {
    /// What moved the total.
    pub label: SharedString,
    /// By how much, in the snapshot's unit.
    pub value: f64,
}

/// A bridge: a starting total, the steps that moved it, and the total they reach.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct WaterfallSnapshot {
    /// ISO date.
    pub as_of: SharedString,
    /// The unit the values are in, shown under the chart ("CNY 100M").
    #[prop(skip_none)]
    pub unit: Option<SharedString>,
    /// The starting total's label ("Last year").
    pub start_label: SharedString,
    /// The starting total.
    pub start: f64,
    /// The steps, in order.
    pub steps: Vec<WaterfallStep>,
    /// The final total's label ("This year"); the total is the start plus the steps.
    pub end_label: SharedString,
}

/// A valuation multiple over time.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ValuationHistorySnapshot {
    /// ISO date of the last value.
    pub as_of: SharedString,
    /// The multiple's name ("P/E").
    pub metric: SharedString,
    /// ISO dates, oldest first.
    pub dates: Vec<SharedString>,
    /// The multiple per date; missing is null.
    pub values: Vec<Option<f64>>,
}

/// A point of a scatter.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ScatterPoint {
    /// Name, written beside the point.
    pub label: SharedString,
    /// Its x value.
    pub x: f64,
    /// Its y value.
    pub y: f64,
    /// Its size (market value); the same for all when not given.
    #[prop(skip_none)]
    pub size: Option<f64>,
    /// Whether it is the subject (drawn in the accent).
    #[prop(default)]
    pub highlight: bool,
}

/// What a scatter axis measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AxisKind {
    /// Percent.
    #[default]
    Percent,
    /// A multiple (×).
    Ratio,
    /// A plain number.
    Number,
}

/// An axis of a scatter.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ScatterAxis {
    /// What it measures ("Revenue growth").
    pub label: SharedString,
    /// How its values are written.
    pub kind: AxisKind,
}

/// Securities placed by two figures.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct ScatterSnapshot {
    /// ISO date.
    pub as_of: SharedString,
    /// The x axis.
    pub x: ScatterAxis,
    /// The y axis.
    pub y: ScatterAxis,
    /// The points.
    pub points: Vec<ScatterPoint>,
}

/// Net money flow per day.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct MoneyFlowSnapshot {
    /// ISO date of the last day.
    pub as_of: SharedString,
    /// ISO 4217 code.
    pub currency: SharedString,
    /// ISO dates, oldest first.
    pub dates: Vec<SharedString>,
    /// Net inflow per date, in ones of the currency (an outflow is negative).
    pub net: Vec<f64>,
}

/// A session's prices minute by minute.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct IntradaySnapshot {
    /// ISO date-time of the last price.
    pub as_of: SharedString,
    /// ISO 4217 code.
    pub currency: SharedString,
    /// Times as the tool writes them ("09:30"), one per price.
    pub times: Vec<SharedString>,
    /// Price per time; the session's later minutes may be missing.
    pub prices: Vec<Option<f64>>,
    /// Volume-weighted average price per time.
    #[prop(skip_none)]
    pub averages: Option<Vec<Option<f64>>>,
    /// Volume per time.
    #[prop(skip_none)]
    pub volumes: Option<Vec<Option<f64>>>,
    /// The previous close, the dashed line the move is measured from.
    pub previous_close: f64,
    /// Times to label under the chart (open, midday, close), as written in `times`.
    #[prop(skip_none)]
    pub ticks: Option<Vec<SharedString>>,
}

/// A year's dividend.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct DividendYear {
    /// The year ("2026").
    pub label: SharedString,
    /// Dividend per share.
    pub value: f64,
}

/// Dividends per share by year.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct DividendHistorySnapshot {
    /// ISO date.
    pub as_of: SharedString,
    /// ISO 4217 code.
    pub currency: SharedString,
    /// The years, oldest first.
    pub years: Vec<DividendYear>,
    /// Dividend yield at the current price, in percent.
    #[prop(skip_none)]
    pub yield_percent: Option<f64>,
}
