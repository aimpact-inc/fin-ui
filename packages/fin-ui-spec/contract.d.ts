// Generated from src/cards/spec by `FIN_UI_BLESS=1 cargo test --test spec_package`. Do not edit.

/** A price level of an order book. */
export interface BookLevel {
  /** Price in the quote asset. */
  price: number;
  /** Size resting at the price, in the base asset. */
  quantity: number;
}

/**
 * An order book at one moment: the snapshot a depth chart and an order book list both read.
 *
 * Prices are in the quote asset and sizes in the base asset. The Host bounds `price_digits` to `1..=17` and
 * `base_decimals` and `quote_decimals` to `0..=100`. The components reject a book whose levels are not finite and
 * positive, are out of order, or cross, and draw nothing for it.
 */
export interface OrderBookSnapshot {
  /** UTC timestamp of the book, `YYYY-MM-DDTHH:MM:SSZ`. */
  asOf: string;
  /** The instrument. */
  pair: Pair;
  /** Significant digits of every price (the venue's tick precision). */
  priceDigits: number;
  /** Decimal places of the base asset. */
  baseDecimals: number;
  /** Decimal places of the quote asset. */
  quoteDecimals: number;
  /** Buy orders, best (highest price) first, each price below the one before. */
  bids: BookLevel[];
  /** Sell orders, best (lowest price) first, each price above the one before. */
  asks: BookLevel[];
}

/** A price range where positions are estimated to be liquidated. */
export interface LiquidationLevel {
  /** Lower price bound, in the quote asset. */
  low: number;
  /** Upper price bound, above `low`. */
  high: number;
  /** Estimated size liquidated inside the range, in `sizeAsset`. */
  size: number;
}

/**
 * Estimated liquidation levels of one instrument, drawn as price bands over a chart.
 *
 * Sizes are estimates, written shortened in the locale's scales (`12.5M USDT`). A level with bounds not finite and
 * ascending, or a size not finite and non-negative, makes the components draw no band.
 */
export interface LiquidationLevels {
  /** UTC timestamp of the estimate, `YYYY-MM-DDTHH:MM:SSZ`. */
  asOf: string;
  /** Code of the asset the sizes count, such as `USDT` for notional or `BTC` for contracts in the base asset. */
  sizeAsset: string;
  /** The ranges, in tool order. */
  levels: LiquidationLevel[];
}

/** A cost price and the share of the holdings bought at it. */
export interface ChipLevel {
  /** The cost price, in the snapshot's currency. */
  price: number;
  /** The percent of the holdings at the price (`2.5` is 2.5%). */
  percent: number;
}

/**
 * A security's cost-basis (chip) distribution: how its holdings spread over the prices they were bought at.
 *
 * fin-ui weighs each level against the levels' total, so percents that sum to slightly more or less than 100 from
 * rounding read the same. It rejects levels not in strictly ascending price, a price not finite and positive, a
 * negative or non-finite percent, or levels that are all zero, and draws nothing for them. The Host bounds
 * `price_digits` to `1..=17`.
 */
export interface ChipDistributionSnapshot {
  /** ISO date of the distribution. */
  asOf: string;
  /** ISO 4217 code of the prices. */
  currency: string;
  /** Significant digits every price, the average cost included, is shown to (the market's tick precision). */
  priceDigits: number;
  /** The current price, which splits the holdings into those in profit and those at a loss. */
  price: number;
  /** The levels, lowest price first. */
  levels: ChipLevel[];
}

/**
 * Why a figure is missing. The figure itself stays null and shows blank.
 *
 * - `not_disclosed`: The company has not disclosed it.
 * - `pending`: It is due in an announcement not yet made.
 * - `under_review`: It is withheld while under review.
 */
export type MissingReason = "not_disclosed" | "pending" | "under_review";

/**
 * Why some null figures of a snapshot are missing, keyed by the RFC 6901 pointer from the snapshot to the null
 * figure (`/cells/revenue/0700.HK`, `/items/2/value`, `/values/1/3`). One map serves every snapshot shape, keyed or
 * positional. The Host requires each key to resolve to a null figure.
 */
export type MissingReasons = Record<string, MissingReason>;

/** A company in a metric table or comparison. */
export interface Company {
  /** Company code, used as a record key. */
  code: string;
  /** Display name. */
  name: string;
  /** Three-letter currency code when reported. */
  currency?: string;
}

/**
 * A peer comparison across one or more metrics.
 *
 * The Host requires unique metric IDs and company codes, exactly those IDs
 * in the values record, and exactly those codes in each row. The subject must
 * be a declared company. Amount metrics require a unit. Amount and per-share
 * metrics require every company to have the same currency.
 */
export interface PeerComparisonSnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** Unit of amount metrics, when supplied. */
  unit?: Unit;
  /** Code of the company being compared with its peers. */
  subject: string;
  /** Metrics, in display order. */
  metrics: Metric[];
  /** Companies, in display order. */
  companies: Company[];
  /** Figures or explicit nulls keyed by metric ID and company code. */
  values: Record<string, Record<string, number | null>>;
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/** A reported figure and its own date. */
export interface MetricTableCell {
  /** The reported figure. */
  value: number;
  /** ISO date of this figure. */
  asOf: string;
}

/**
 * A table of figures by metric and company.
 *
 * The Host requires unique metric IDs and company codes, exactly those IDs
 * in the cells record, and exactly those codes in each row. Amount metrics
 * require a unit. Amount and per-share metrics require a currency for each
 * company, which may differ between companies.
 */
export interface MetricTableSnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** Unit of amount metrics, when supplied. */
  unit?: Unit;
  /** Metrics, in row order. */
  metrics: Metric[];
  /** Companies, in column order. */
  companies: Company[];
  /** Dated figures or explicit nulls keyed by metric ID and company code. */
  cells: Record<string, Record<string, MetricTableCell | null>>;
  /** Why some null cells are missing, when the tool says. */
  missingReasons?: MissingReasons;
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/**
 * What a pair trades as.
 *
 * - `spot`: The asset itself.
 * - `perpetual`: A futures contract that never expires, held to the spot price by funding.
 * - `future`: A futures contract that settles on its expiry.
 */
export type ContractKind = "spot" | "perpetual" | "future";

/** A trading pair on a venue: BTC/USDT perpetual on one exchange is another instrument than BTC/USD spot on another. */
export interface Pair {
  /** Base asset code, such as `BTC`. */
  base: string;
  /** Quote asset code: any asset (`USDT`, `BTC`), not only an ISO 4217 currency. */
  quote: string;
  /** Exchange or venue name. */
  venue: string;
  /** What the pair trades as. */
  contract: ContractKind;
  /** ISO date a future settles, when the tool states it. The Host allows it only on a `future`. */
  expiry?: string;
}

/**
 * A pair's quote over the rolling 24-hour window a 24/7 market uses in place of a previous close.
 *
 * Prices are in the quote asset. The Host bounds `price_digits` to `1..=17` and `base_decimals` to `0..=100`, and
 * allows the derivative fields (`mark` to `open_interest`) only on a perpetual or a future.
 */
export interface CryptoQuoteSnapshot {
  /** UTC timestamp of the quote, `YYYY-MM-DDTHH:MM:SSZ`. */
  asOf: string;
  /** The instrument. */
  pair: Pair;
  /** Significant digits of every price (the venue's tick precision). */
  priceDigits: number;
  /** Decimal places of the base asset. */
  baseDecimals: number;
  /** Last traded price. */
  last: number;
  /** Price 24 hours before `as_of`, which the 24h change is measured from. */
  open24h: number;
  /** Highest price in the last 24 hours. */
  high24h: number;
  /** Lowest price in the last 24 hours. */
  low24h: number;
  /** Traded in the last 24 hours, in the base asset. */
  baseVolume24h: number;
  /** Traded in the last 24 hours, in the quote asset. */
  quoteVolume24h: number;
  /** Mark price of a derivative, when given. */
  mark?: number;
  /** Index price a derivative tracks, when given. */
  index?: number;
  /** Funding rate of the current interval in percent (0.01 is 0.01%), when given. */
  fundingRatePercent?: number;
  /** UTC timestamp of the next funding, `YYYY-MM-DDTHH:MM:SSZ`, when given. */
  nextFundingTime?: string;
  /** Open interest in the quote asset, when given. */
  openInterest?: number;
}

/**
 * Which way a position faces.
 *
 * - `long`: Gains when the price rises.
 * - `short`: Gains when the price falls.
 */
export type PositionSide = "long" | "short";

/**
 * An open derivatives position, as the venue reports it. Amounts (value, PNL, margin, funding) are in the
 * snapshot's settlement asset.
 */
export interface OpenPosition {
  /** Market label, such as `BTC-PERP`. */
  market: string;
  /** Long or short. The only carrier of direction: `size` is a magnitude. */
  side: PositionSide;
  /** Symbol of the asset the size counts, such as `BTC`. */
  baseAsset: string;
  /** Size in the base asset, a magnitude (>= 0). */
  size: number;
  /** Decimal places the size is shown to, 0 to 100. */
  sizeDecimals: number;
  /** Significant digits the prices are shown to, 1 to 17. */
  priceSigDigits: number;
  /** Notional value at the mark price. */
  positionValue: number;
  /** Average entry price. */
  entryPrice: number;
  /** Mark price. */
  markPrice: number;
  /** Unrealized profit or loss, signed. */
  unrealizedPnl: number;
  /** Return on the position's margin in percent (`5.2` is 5.2%), as the venue computes it, when reported. */
  roePercent?: number;
  /** Liquidation price, when the venue reports one. */
  liquidationPrice?: number;
  /** Margin held for the position, when reported. */
  margin?: number;
  /** Funding accrued since the position opened, signed: positive received, negative paid. When reported. */
  funding?: number;
}

/** Open positions of one account. */
export interface PositionSnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** Symbol of the asset amounts settle in, such as `USDC`. */
  settleAsset: string;
  /** Decimal places settlement amounts are shown to, 0 to 100. */
  settleDecimals: number;
  /** Positions, in tool order. */
  positions: OpenPosition[];
}

/** A derivatives account's margin state, in its settlement asset. */
export interface MarginSummarySnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** Symbol of the asset amounts settle in, such as `USDC`. */
  settleAsset: string;
  /** Decimal places settlement amounts are shown to, 0 to 100. */
  settleDecimals: number;
  /** Account equity, unrealized PNL included. */
  equity: number;
  /** Unrealized profit or loss across positions, signed. */
  unrealizedPnl: number;
  /** Maintenance margin required by open positions. */
  maintenanceMargin: number;
  /** Balance available to open positions or withdraw. */
  availableBalance: number;
  /** Margin usage in percent (`42.5` is 42.5%), as the venue defines it. */
  marginUsagePercent: number;
}

/** One day's close of a derivatives account. */
export interface PerformancePoint {
  /** ISO date (`YYYY-MM-DD`): one point per day. */
  date: string;
  /** Account value, positive. */
  accountValue: number;
  /** Cumulative profit or loss since the series start, signed. */
  pnl: number;
}

/** A derivatives account's daily value and PNL. The Host requires strictly ascending dates. */
export interface PerformanceSnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** Symbol of the asset amounts settle in, such as `USDC`. */
  settleAsset: string;
  /** Decimal places settlement amounts are shown to, 0 to 100. */
  settleDecimals: number;
  /** Daily points, oldest first. */
  points: PerformancePoint[];
}

/**
 * The curve a performance chart draws.
 *
 * - `account_value`: Account value.
 * - `pnl`: Cumulative profit or loss.
 */
export type PerformanceMetric = "account_value" | "pnl";

/**
 * The trailing window a performance chart shows.
 *
 * - `7d`: The last 7 days.
 * - `30d`: The last 30 days.
 * - `90d`: The last 90 days.
 * - `all`: Every point.
 */
export type PerformancePeriod = "7d" | "30d" | "90d" | "all";

/** A figure's change, as the data tool computed it. */
export interface FigureChange {
  /** The change. */
  value: number;
  /** How the change is measured. */
  kind: ChangeKind;
}

/**
 * One verified figure, written on a single line: what it is of, its value, its move and its time.
 *
 * The Host requires a unit for an amount and a currency for an amount or a per-share figure. Only a percent figure
 * can have a percentage-point change.
 */
export interface FigureChipSnapshot {
  /** ISO date or UTC timestamp of the figure. */
  asOf: string;
  /** What the figure is of, as the data tool wrote it. */
  label: string;
  /** The security the figure is about, when it is about one, as the data tool returned it. */
  subject?: Subject;
  /** The figure. */
  value: number;
  /** The kind of figure. */
  kind: MetricKind;
  /** Unit of an amount, when supplied. */
  unit?: Unit;
  /** Three-letter currency code when supplied. */
  currency?: string;
  /** How the figure changed, when reported. */
  change?: FigureChange;
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/**
 * The statement template a flow's lines come from.
 *
 * - `non_bank`: The income statement of a company that is not a bank.
 */
export type StatementTemplate = "non_bank";

/** A statement line in a flow. */
export interface StatementFlowNode {
  /** Unique among the lines; links name it. */
  id: string;
  /** The line's name, as the tool wrote it. */
  label: string;
  /** How the line stands out; neutral when absent. */
  tone?: FlowTone;
}

/** An amount running from one line into another. */
export interface StatementFlowLink {
  /** The line it leaves. */
  source: string;
  /** The line it enters. */
  target: string;
  /** The amount, in `unit`; zero or more. */
  value: number;
}

/** Statement sankey snapshot: one period's flows between the lines of a statement. */
export interface StatementSankeySnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** The security the snapshot is about, as the data tool returned it. */
  subject: Subject;
  /** Three-letter currency code. */
  currency: string;
  /** Unit of the amounts. */
  unit: Unit;
  /** The template the lines come from. */
  template: StatementTemplate;
  /** The period the amounts are for. */
  period: Period;
  /** The lines. */
  nodes: StatementFlowNode[];
  /**
   * The flows between them: no line flows into itself or back into a line it came from, and no line sends out
   * more than it takes in, except a line no link enters.
   */
  links: StatementFlowLink[];
  /** Who published the data, such as `HKEX filings`; drawn beside the as-of line. */
  source?: string;
}

/** A settled funding. */
export interface FundingPoint {
  /** UTC timestamp of the settlement, `YYYY-MM-DDTHH:MM:SSZ`. */
  time: string;
  /** The settled rate in percent (0.01 is 0.01%). */
  ratePercent: number;
}

/**
 * A perpetual's funding: the settled history, the rate of the interval now accruing, and when it settles.
 *
 * Rates are in percent per interval, as [`super::CryptoQuoteSnapshot`]'s `funding_rate_percent`. The Host bounds
 * `interval_hours` to `1..=8` and requires `history` in strictly ascending time.
 */
export interface FundingSnapshot {
  /** UTC timestamp of the snapshot, `YYYY-MM-DDTHH:MM:SSZ`. */
  asOf: string;
  /** Hours between settlements on this venue. */
  intervalHours: number;
  /** The rate of the interval now accruing, which settles at `next_funding_time`. */
  currentRatePercent: number;
  /** The venue's estimate of the interval after it, when given. */
  predictedRatePercent?: number;
  /** UTC timestamp of the next settlement, `YYYY-MM-DDTHH:MM:SSZ`. */
  nextFundingTime: string;
  /** Settled rates, oldest first. */
  history: FundingPoint[];
}

/**
 * One venue's current funding of an asset.
 *
 * The Host bounds `interval_hours` to `1..=8`, as [`FundingSnapshot`]'s.
 */
export interface VenueRate {
  /** The rate of the interval now accruing, in percent per interval (0.01 is 0.01%). */
  ratePercent: number;
  /** Hours between settlements on this venue for this asset. */
  intervalHours: number;
}

/** One asset's current funding on each venue. */
export interface FundingMatrixRow {
  /** The asset, such as `BTC`. */
  asset: string;
  /**
   * One entry per venue, in the order of the snapshot's `venues`; null where the venue lists no perpetual of the
   * asset.
   */
  rates: (VenueRate | null)[];
}

/**
 * Current funding of several assets across venues, for comparing the carry of one asset between venues.
 *
 * Rates are per each venue's own settlement interval, as the venue quotes them. The Host requires every row to
 * have one entry per venue.
 */
export interface FundingMatrixSnapshot {
  /** UTC timestamp of the snapshot, `YYYY-MM-DDTHH:MM:SSZ`. */
  asOf: string;
  /** The venues, left to right. */
  venues: string[];
  /** The assets, top to bottom. */
  rows: FundingMatrixRow[];
}

/**
 * A dated note on a K-line chart: a corporate action (ex-dividend, split, lock-up expiry), a signal or a risk note.
 *
 * It sits on the bar its date falls on and draws nothing when no bar matches. With `signal` it is a signal: an
 * arrow under a long bar's low or over a short bar's high. With `risk` it is a risk note (a trading halt, a
 * warning flag, a delisting notice): a neutral square under the bar's low. Otherwise it is an event: a dot over
 * the bar.
 *
 * A token unlock maps to a lock-up expiry: the next one is the first entry of a `TokenSupplySnapshot`'s `unlocks`
 * dated after its `asOf`, as `{ date: unlock.date, event: "lockup", label }`; Rust callers get it from
 * `fin_ui::cards::data::unlock_marker`.
 */
export interface KLineMarker {
  /**
   * The bar's date: `YYYY-MM-DD`, or for a continuous session a UTC timestamp (`2026-12-04T08:00:00Z`) or a date,
   * which is the first bar of that UTC day.
   */
  date: string;
  /** The corporate action, for an event; `other` when missing. */
  event?: EventType;
  /** The side a signal points to; makes the marker a signal. */
  signal?: SignalSide;
  /** `true` makes the marker a risk note, drawn in the chart's `riskClass`; a `signal` wins over it. */
  risk?: boolean;
  /** Short text beside the marker, in the app's language (`Div 0.85`, `Split 4:1`). */
  label?: string;
}

/** The scale an amount is given in. */
export type Unit = "one" | "thousand" | "ten_thousand" | "million" | "hundred_million" | "trillion";

/**
 * What a figure measures, which decides how it is written.
 *
 * - `amount`: Money, in the snapshot's unit.
 * - `per_share`: Per share: a price, EPS.
 * - `percent`: A percentage: 1.23 is 1.23%.
 * - `ratio`: A ratio or multiple: P/E.
 * - `count`: A count: shares, holders.
 * - `days`: Days: DSO.
 */
export type MetricKind = "amount" | "per_share" | "percent" | "ratio" | "count" | "days";

/**
 * How a precomputed change is given.
 *
 * - `percent`: Percent change.
 * - `pp`: Percentage points (a percent metric only).
 * - `abs`: The difference, in the metric's own measure.
 */
export type ChangeKind = "percent" | "pp" | "abs";

/** A declared metric, with an ID used in snapshot records. */
export interface Metric {
  /** The metric identifier. */
  id: string;
  /** The data tool's display label. */
  label: string;
  /** The measure of the figures. */
  kind: MetricKind;
}

/**
 * The report that supplies a set of metrics.
 *
 * - `income_statement`: Income statement.
 * - `balance_sheet`: Balance sheet.
 * - `cash_flow`: Cash flow statement.
 * - `ratios`: Financial ratios.
 */
export type ReportKind = "income_statement" | "balance_sheet" | "cash_flow" | "ratios";

/**
 * The fiscal span covered by a reporting period.
 *
 * - `FY`: Full fiscal year.
 * - `H1`: First half of the fiscal year.
 * - `Q1`: First fiscal quarter.
 * - `Q2`: Second fiscal quarter.
 * - `Q3`: Third fiscal quarter.
 * - `Q4`: Fourth fiscal quarter.
 * - `9M`: First nine months of the fiscal year.
 * - `TTM`: Trailing twelve months.
 */
export type PeriodType = "FY" | "H1" | "Q1" | "Q2" | "Q3" | "Q4" | "9M" | "TTM";

/** A fiscal reporting period. */
export interface Period {
  /** ISO period-end date. */
  periodEnd: string;
  /** Fiscal span. */
  periodType: PeriodType;
}

/**
 * A requested widget size.
 *
 * - `sm`: Small.
 * - `md`: Medium.
 * - `lg`: Large.
 */
export type WidgetSize = "sm" | "md" | "lg";

/**
 * A requested widget layout.
 *
 * - `compact`: Compact.
 * - `full`: Full.
 */
export type WidgetLayout = "compact" | "full";

/** Display options shared by finance cards. */
export interface FinanceProps {
  /** Card title. */
  title?: string;
  /** Requested size. */
  size?: WidgetSize;
  /** Requested layout. */
  layout?: WidgetLayout;
}

/** Display options for a metric comparison. The Host requires unique metric IDs. */
export interface MetricCompareProps {
  /** Card title. */
  title?: string;
  /** Requested size. */
  size?: WidgetSize;
  /** Requested layout. */
  layout?: WidgetLayout;
  /** Selected metric IDs, in display order. */
  metrics: string[];
}

/**
 * The overlay drawn over the candles.
 *
 * - `ma`: Moving averages over 5, 10, 20, and 60 bars.
 * - `ema`: Exponential moving averages over 6, 12, and 20 bars.
 * - `boll`: Bollinger bands with parameters 20 and 2.
 * - `none`: No overlay.
 */
export type PriceOverlay = "ma" | "ema" | "boll" | "none";

/**
 * The lower indicator pane under the volume.
 *
 * - `none`: No lower indicator pane.
 * - `macd`: MACD with parameters 12, 26, and 9.
 * - `rsi`: RSI over 6, 12, and 24 bars.
 * - `kdj`: KDJ with parameters 9, 3, and 3.
 */
export type PriceIndicator = "none" | "macd" | "rsi" | "kdj";

/** Display options for a price trend. */
export interface PriceTrendProps {
  /** Card title. */
  title?: string;
  /** Requested size. */
  size?: WidgetSize;
  /** Requested layout. */
  layout?: WidgetLayout;
  /** Candle overlay. The renderer defaults to moving averages. */
  overlay?: PriceOverlay;
  /** Lower indicator. The renderer defaults to no lower indicator. */
  indicator?: PriceIndicator;
}

/** Display options for a frameless view: none, since it has no title or frame of its own. */
export interface FramelessProps {
}

/** Display options for a statement chart. */
export type StatementChartProps = FinanceProps;

/** Display options for a price chart. */
export type PriceChartProps = FinanceProps;

/** Display options for a relative trend. */
export type RelativeTrendProps = FinanceProps;

/** Display options for a financial trend. */
export type FinancialTrendProps = FinanceProps;

/** Display options for a shareholding card. */
export type ShareholdingProps = FinanceProps;

/** Display options for a peer comparison. */
export type PeerComparisonProps = FinanceProps;

/** Display options for a metric table. */
export type MetricTableProps = FinanceProps;

/** Display options for an event timeline. */
export type EventTimelineProps = FinanceProps;

/** Display options for a change list. */
export type ChangeListProps = FinanceProps;

/** Display options for a KPI strip. */
export type KpiStripProps = FinanceProps;

/** Display options for a valuation sensitivity grid. */
export type ValuationSensitivityProps = FinanceProps;

/** Display options for a security summary. */
export type SecuritySummaryProps = FinanceProps;

/** Display options for a statement sankey. */
export type StatementSankeyProps = FinanceProps;

/** Display options for a sector map. */
export type SectorMapProps = FinanceProps;

/** Display options for a figure chip. */
export type FigureChipProps = FramelessProps;

/** A sector's move and its money flow. */
export interface Sector {
  /** The sector's name, unique in the map. */
  name: string;
  /** Its price change, in percent (`1.23` is 1.23%); null when the tool has none. */
  changePercent: number | null;
  /** Its net money inflow in `unit` of `currency`, negative for an outflow; null when the tool has none. */
  netInflow: number | null;
}

/** Sector map snapshot: sectors in the tool's rank order, each with its move and net inflow. */
export interface SectorMapSnapshot {
  /** ISO date, or UTC date-time for an intraday map. */
  asOf: string;
  /** Three-letter currency code of the inflows. */
  currency: string;
  /** Unit of the inflows. */
  unit: Unit;
  /** The sectors, in the tool's rank order. */
  sectors: Sector[];
  /** Why some null figures are missing, keyed by pointer (`/sectors/2/netInflow`). */
  missingReasons?: MissingReasons;
  /** Who published the data, such as `HKEX filings`; drawn beside the as-of line. */
  source?: string;
}

/** A security's display name in each language fin-ui writes: zh-HK reads the Traditional Chinese name. */
export interface SecurityNames {
  /** English name. */
  en: string;
  /** Simplified Chinese name. */
  zhHans: string;
  /** Traditional Chinese name. */
  zhHant: string;
}

/** A security's profile as the data tool returned it: its names, symbol and listing. It carries no price. */
export interface SecuritySummarySnapshot {
  /** ISO date or UTC timestamp of the profile. */
  asOf: string;
  /** Security code, such as `0700.HK`. */
  symbol: string;
  /** Display names, one per language. */
  names: SecurityNames;
  /** The exchange it lists on, as the data tool names it. */
  exchange: string;
  /** The market or board it trades in, as the data tool names it. */
  market: string;
  /** Three-letter code of its trading currency. */
  currency: string;
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/**
 * Which side a signal points to.
 *
 * - `long`: Toward a rise.
 * - `short`: Toward a fall.
 */
export type SignalSide = "long" | "short";

/**
 * What a signal reads.
 *
 * - `funding`: Perpetual funding rates.
 * - `open_interest`: Open interest.
 * - `liquidation`: Liquidations.
 * - `technical`: A technical indicator.
 */
export type SignalCategory = "funding" | "open_interest" | "liquidation" | "technical";

/** A fired signal, as the app defines it. */
export interface SignalEntry {
  /** The side it points to. */
  direction: SignalSide;
  /** What it reads. */
  category: SignalCategory;
  /** The app's name for it. */
  name: string;
  /** The timeframe it is computed on, as the app writes it (`1h`, `4h`). */
  timeframe: string;
  /** The reading that fired it, or null. */
  value: number | null;
  /** The measure of `value`. */
  kind: MetricKind;
  /** The scale of an amount `value`; `one` for every other kind. */
  unit: Unit;
  /** Strength step, `1..=5`. */
  strength: number;
  /** The app's weight in the composite bias, at least 0. */
  weight: number;
  /** UTC timestamp it fired at (`YYYY-MM-DDTHH:MM:SSZ`). */
  firedAt: string;
}

/** Fired signals. Read by both the signal list and the bias gauge, so the score is always that of the listed signals. */
export interface SignalSnapshot {
  /** UTC timestamp of the snapshot (`YYYY-MM-DDTHH:MM:SSZ`), which ages are measured from. */
  asOf: string;
  /** Signals, in app order. */
  signals: SignalEntry[];
}

/** One asset's move and positioning. */
export interface RegimeAsset {
  /** Display code (`BTC`). */
  code: string;
  /** Price change in percent. */
  priceChangePercent: number;
  /** Open-interest change in percent. */
  openInterestChangePercent: number;
  /** Open interest, at least 0, in one unit across the assets. */
  openInterest: number;
}

/** Assets by price change and open-interest change over one window. */
export interface RegimeSnapshot {
  /** ISO date or UTC timestamp of the snapshot. */
  asOf: string;
  /** Assets, in app order. */
  assets: RegimeAsset[];
}

/**
 * A comparison of two reporting periods.
 *
 * The Host requires unique metric IDs and exactly those keys in `values`.
 * If there is no previous period, every previous value must be null.
 * Otherwise, the current and previous date/type pairs must differ.
 */
export interface MetricCompareSnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** The security the snapshot is about, as the data tool returned it. */
  subject: Subject;
  /** Three-letter currency code. */
  currency: string;
  /** Unit of amount metrics. */
  unit: Unit;
  /** Report supplying the metrics. */
  reportKind: ReportKind;
  /** Current reporting period. */
  current: Period;
  /** Previous reporting period, or null. */
  previous: Period | null;
  /** Metrics declared by the data tool. */
  metrics: Metric[];
  /** Comparison values keyed by metric ID. */
  values: Record<string, MetricCompareValues>;
  /** Why some null figures are missing, when the tool says. */
  missingReasons?: MissingReasons;
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/** The pair of figures compared for a metric. */
export interface MetricCompareValues {
  /** Current figure, or null. */
  current: number | null;
  /** Previous figure, or null. */
  previous: number | null;
}

/**
 * The financial statements supported by the statement chart.
 *
 * - `income_statement`: Income statement.
 * - `balance_sheet`: Balance sheet.
 * - `cash_flow`: Cash flow statement.
 */
export type StatementReportKind = "income_statement" | "balance_sheet" | "cash_flow";

/**
 * The only metric kind accepted by a statement chart.
 *
 * - `amount`: An amount in the snapshot's currency and unit.
 */
export type AmountMetricKind = "amount";

/** A statement line which always measures an amount. */
export interface AmountMetric {
  /** The metric identifier. */
  id: string;
  /** The data tool's display label. */
  label: string;
  /** The amount kind. */
  kind: AmountMetricKind;
}

/** The amount metrics for one fiscal period. */
export interface StatementPeriod {
  /** ISO period-end date. */
  periodEnd: string;
  /** Fiscal span. */
  periodType: PeriodType;
  /** Amounts or explicit nulls keyed by metric ID. */
  metrics: Record<string, number | null>;
}

/**
 * Statement lines for one or more reporting periods.
 *
 * The Host requires unique metric IDs and date/type pairs, and every period's
 * metric record must have exactly the declared IDs.
 */
export interface StatementChartSnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** The security the snapshot is about, as the data tool returned it. */
  subject: Subject;
  /** Three-letter currency code. */
  currency: string;
  /** Unit of the figures. */
  unit: Unit;
  /** Financial statement supplying the figures. */
  reportKind: StatementReportKind;
  /** Declared statement lines. */
  metrics: AmountMetric[];
  /** Periods and their figures. */
  periods: StatementPeriod[];
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/** A shareholder and their disclosed holding. */
export interface Shareholder {
  /** Holder name. */
  name: string;
  /** Percentage held. */
  heldPercent: number;
  /** Number of shares held. */
  heldShares: number;
  /** ISO date of the holder's latest filing, when it differs by holder. */
  asOf?: string;
}

/** Disclosed holdings and shareholder totals. */
export interface ShareholdingSnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** The security the snapshot is about, as the data tool returned it. */
  subject: Subject;
  /** Holders included in the snapshot. */
  holders: Shareholder[];
  /** Total number of holders. */
  totalHolders: number;
  /** Percentage of shares in free float, when reported. */
  freeFloatPercent?: number;
  /** Total issued shares, when reported. */
  issuedShares?: number;
  /** Percentage held by everyone outside `holders` ("Other / Public"), when the data tool reports it. */
  otherPercent?: number;
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/**
 * A category of corporate action or announcement.
 *
 * - `dividend`: Dividend.
 * - `buyback`: Share buyback.
 * - `split`: Share split.
 * - `consolidation`: Share consolidation.
 * - `bonus`: Bonus issue.
 * - `rights`: Rights issue.
 * - `placing`: Placing.
 * - `earnings`: Results announcement.
 * - `insider`: Disclosure of interests by a director, chief executive or substantial shareholder.
 * - `ipo`: Initial public offering milestone.
 * - `lockup`: Lock-up expiry.
 * - `announcement`: Company announcement.
 * - `other`: Other event.
 */
export type EventType = "dividend" | "buyback" | "split" | "consolidation" | "bonus" | "rights" | "placing" | "earnings" | "insider" | "ipo" | "lockup" | "announcement" | "other";

/** Tool-supplied link text and address. The Host controls whether it can open. */
export interface EventLink {
  /** Display text. */
  label: string;
  /** Link address. */
  url: string;
}

/** A single dated corporate event. */
export interface FinanceEvent {
  /** ISO date of the event. */
  date: string;
  /** Event category. */
  type: EventType;
  /** Event title from the data tool. */
  title: string;
  /** Event terms, when provided. */
  terms?: string;
  /** A related link, when provided. */
  link?: EventLink;
}

/** Dated corporate events. The Host requires dates in nonincreasing order. */
export interface EventTimelineSnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** The security the snapshot is about, as the data tool returned it. */
  subject: Subject;
  /** Events from newest to oldest. */
  events: FinanceEvent[];
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/** One watchlist entry with a precomputed change. */
export interface ChangeListEntry {
  /** Security code. */
  code: string;
  /** Security name. */
  name: string;
  /** Change in percent, or null. */
  changePercent: number | null;
  /** Sparkline values. The Host allows an empty series or at least two points. */
  series: number[];
  /** Note from the data tool. */
  note: string;
}

/** Changes for a watchlist. */
export interface ChangeListSnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** Watchlist entries, in tool order. */
  items: ChangeListEntry[];
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/**
 * The security a single-subject snapshot is about. Cards show it, and the Host exempts its code from the number
 * check, only from the bound snapshot: never from model-written props.
 */
export interface Subject {
  /** Security code, such as `0700.HK`. */
  code: string;
  /** Display name. */
  name: string;
}

/**
 * A scheduled release of locked tokens to one recipient group: a supply event, the token counterpart of a lock-up
 * expiry ([`EventType::Lockup`](super::EventType::Lockup)).
 */
export interface TokenUnlockEntry {
  /** ISO date (`YYYY-MM-DD`) the tokens unlock. */
  date: string;
  /** Who receives them, as the data tool names the group: `Team`, `Investors`, `Ecosystem`. */
  recipient: string;
  /** Tokens unlocked, not negative. */
  amount: number;
}

/**
 * A token's supply tiers, price and unlock schedule. Every figure is optional: a missing tier draws nothing.
 *
 * fin-ui rejects inconsistent tiers (circulating above total, total above max, a negative amount, more unlocking
 * within the window than is locked) and draws nothing for them. The Host bounds `decimals` to `0..=100` and
 * requires `unlocks` in ascending date order.
 */
export interface TokenSupplySnapshot {
  /** ISO date of the snapshot; the unlock window starts the day after. */
  asOf: string;
  /** Token symbol, such as `ARB`. */
  symbol: string;
  /** Asset the price and values are in, such as `USD` or `USDT`. */
  quote: string;
  /** Decimal places token amounts are shown to. */
  decimals: number;
  /** Price per token in `quote`, when given. */
  price?: number;
  /** Tokens in circulation, when given. */
  circulating?: number;
  /** Tokens issued so far, circulating and locked, when given. */
  total?: number;
  /** Tokens that can ever exist, when supply is capped and the tool gives it. */
  max?: number;
  /** Scheduled unlocks, oldest first, when given. */
  unlocks?: TokenUnlockEntry[];
}

/** A dated closing price, encoded as the JS tuple `[date, price]`. */
export type PricePoint = [string, number];

/**
 * How prices are adjusted for corporate actions (splits, dividends).
 *
 * - `unadjusted`: Prices as traded.
 * - `forward`: Earlier prices adjusted to the latest share basis.
 * - `backward`: Later prices adjusted to the earliest share basis.
 */
export type AdjustmentBasis = "unadjusted" | "forward" | "backward";

/** A series of closing prices. The Host requires strictly ascending dates. */
export interface PriceChartSnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** The security the snapshot is about, as the data tool returned it. */
  subject: Subject;
  /** Three-letter currency code. */
  currency: string;
  /** How the prices are adjusted for corporate actions, when the tool states it. */
  adjustmentBasis?: AdjustmentBasis;
  /** Dated closing prices. */
  points: PricePoint[];
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/** One daily bar and its traded volume. */
export interface PriceBar {
  /** ISO trading date. */
  date: string;
  /** Opening price, or null. */
  open: number | null;
  /** High price, or null. */
  high: number | null;
  /** Low price, or null. */
  low: number | null;
  /** Closing price. */
  close: number;
  /** Number of shares traded, or null. */
  volume: number | null;
}

/** OHLCV data. The Host requires strictly ascending bar dates. */
export interface PriceTrendSnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** The security the snapshot is about, as the data tool returned it. */
  subject: Subject;
  /** Three-letter currency code. */
  currency: string;
  /** How the prices are adjusted for corporate actions, when the tool states it. */
  adjustmentBasis?: AdjustmentBasis;
  /** Dated bars. Indicators derive from these bars. */
  bars: PriceBar[];
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/**
 * How a series participates in a relative comparison.
 *
 * - `subject`: A security being compared.
 * - `benchmark`: A benchmark used for comparison.
 */
export type RelativeSeriesRole = "subject" | "benchmark";

/** One series of levels in a relative comparison. */
export interface RelativeSeries {
  /** Display name. */
  name: string;
  /** Role in the comparison. */
  role: RelativeSeriesRole;
  /** A level or null for each date. */
  values: (number | null)[];
}

/**
 * Series compared from a common start date.
 *
 * The Host requires strictly ascending dates, one value per date in each
 * series, and a positive first value in each series.
 */
export interface RelativeTrendSnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** Common dates of the series. */
  dates: string[];
  /** Series to compare. */
  series: RelativeSeries[];
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/** Financial figures for a reporting period, in ones of the currency. */
export interface FinancialPeriod {
  /** ISO period-end date. */
  periodEnd: string;
  /** Revenue, or null. */
  revenue: number | null;
  /** Net income attributable to the parent, or null. */
  parentNetIncome: number | null;
}

/** A set of dated financial figures. The Host requires nondecreasing period-end dates. */
export interface FinancialTrendSnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** The security the snapshot is about, as the data tool returned it. */
  subject: Subject;
  /** Three-letter currency code. */
  currency: string;
  /** Financial reporting periods. */
  periods: FinancialPeriod[];
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/** A KPI's change, as the data tool computed it. */
export interface KpiChange {
  /** The change, or null. */
  value: number | null;
  /** How the change is measured. */
  unit: ChangeKind;
  /** What the change compares with, such as "Q3 2026" or "consensus". */
  vs?: string;
}

/** One headline figure. */
export interface Kpi {
  /** Identifier unique in the snapshot. */
  id: string;
  /** The label as the data tool wrote it. */
  label: string;
  /** The kind of figure. */
  kind: MetricKind;
  /** The figure, or null. */
  value: number | null;
  /** How the figure changed, when reported. */
  change?: KpiChange;
}

/**
 * Headline figures of one subject.
 *
 * The Host requires unique IDs, a unit for amounts, and a currency for amounts
 * and per-share figures. Only percent KPIs can have a percentage-point change.
 */
export interface KpiSnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** The security the snapshot is about, as the data tool returned it. */
  subject: Subject;
  /** Three-letter currency code when supplied. */
  currency?: string;
  /** Unit of amount figures, when supplied. */
  unit?: Unit;
  /** Headline figures, in the tool's order. */
  items: Kpi[];
  /** Why some null figures are missing, when the tool says. */
  missingReasons?: MissingReasons;
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/** A sensitivity result's label and measure. */
export interface SensitivityMetric {
  /** Result label. */
  label: string;
  /** Result measure. */
  kind: MetricKind;
}

/**
 * The measures an assumption axis can use without a currency scale.
 *
 * - `per_share`: Per-share figure.
 * - `percent`: Percentage.
 * - `ratio`: Multiple.
 * - `count`: Count.
 * - `days`: Days.
 */
export type SensitivityAxisKind = "per_share" | "percent" | "ratio" | "count" | "days";

/** The assumptions on one sensitivity axis. The Host requires unique values. */
export interface SensitivityAxis {
  /** Name of the assumption. */
  label: string;
  /** Measure of its values. */
  kind: SensitivityAxisKind;
  /** Values in display order. */
  values: number[];
}

/** Coordinates of the base case. */
export interface SensitivityBase {
  /** Zero-based row. */
  row: number;
  /** Zero-based column. */
  column: number;
}

/** A reference figure to compare with the grid's values. */
export interface SensitivityReference {
  /** Reference label, such as "Last close". */
  label: string;
  /** Reference figure in the grid's measure. */
  value: number;
}

/**
 * A two-way valuation sensitivity grid.
 *
 * The Host requires a unit for amounts and a currency for amounts and per-share
 * figures. The grid must have one row per row assumption and one cell per
 * column assumption in each row. Base coordinates must be in bounds.
 */
export interface ValuationSensitivitySnapshot {
  /** ISO date of the snapshot. */
  asOf: string;
  /** The security the snapshot is about, as the data tool returned it. */
  subject: Subject;
  /** Three-letter currency code when supplied. */
  currency?: string;
  /** Unit of an amount result, when supplied. */
  unit?: Unit;
  /** Label and measure of the grid's results. */
  metric: SensitivityMetric;
  /** Row assumption axis. */
  rows: SensitivityAxis;
  /** Column assumption axis. */
  columns: SensitivityAxis;
  /** Row-major results, with nulls for missing figures. */
  values: (number | null)[][];
  /** Highlighted base coordinates, when supplied. */
  base?: SensitivityBase;
  /** Reference to compare with, when supplied. */
  reference?: SensitivityReference;
  /** Why some null results are missing, when the tool says. */
  missingReasons?: MissingReasons;
  /** The data source's display name, as the data tool gave it ("HKEX filings"), when it names one. */
  source?: string;
}

/** Whether the page gives a figure as positive or negative. A loss in brackets is negative. */
export type WebSign = "positive" | "negative";

/**
 * The scale a page prints a figure in. Wider than [`super::Unit`]: a page also prints cents and billions.
 *
 * - `hundredth`: A hundredth of the currency: cents, 分.
 */
export type WebScale = "hundredth" | "one" | "thousand" | "ten_thousand" | "million" | "hundred_million" | "billion" | "trillion";

/** A figure's scale and the quote that states it. */
export interface WebFigureScale {
  /** The scale the page prints. */
  value: WebScale;
  /** ID of the quote that states the scale. */
  cite: string;
}

/** How a page prints one figure of the view. */
export interface WebFigure {
  /** The name of the row or figure as the page prints it. */
  row: string;
  /** The digits as the page prints them, without sign or scale: `1,234.5`. */
  digits: string;
  /** The figure's sign. */
  sign: WebSign;
  /** The scale the digits are in. */
  scale: WebFigureScale;
  /** ID of the quote the digits are in. */
  cite: string;
}

/** Words of a page that the Host found in the text it read. */
export interface WebQuote {
  /** Identifier unique in the snapshot. */
  id: string;
  /** ID of the source the words are from. */
  sourceId: string;
  /** The words, as the page has them. */
  text: string;
}

/** A page the Host read. */
export interface WebSource {
  /** Identifier unique in the snapshot. */
  id: string;
  /** The page's final address, as the Host recorded it. */
  url: string;
  /** The site's name. */
  site: string;
  /** The page's title. */
  title: string;
  /** When the page says it was published, or null. */
  publishedAt: string | null;
  /** When the Host read the page. It never stands in for a data or publish date. */
  capturedAt: string;
  /** SHA-256 of the text the Host read, in lowercase hexadecimal. */
  textHash: string;
}

/**
 * Figures a model read on public web pages, each with the words that state it: never verified data.
 *
 * It wraps exactly one fin-ui snapshot. The keys of `figures` and `citations` are RFC 6901 pointers from this object
 * (`/statementChart/periods/0/metrics/revenue`). The Host checks each quote against the page and computes each
 * figure from its digits and scale before it accepts the snapshot.
 */
export interface WebSourcedSnapshot {
  /** The view, when it is a KPI strip. */
  kpiStrip?: KpiSnapshot;
  /** The view, when it is a metric table. */
  metricTable?: MetricTableSnapshot;
  /** The view, when it is a statement chart. */
  statementChart?: StatementChartSnapshot;
  /** The view, when it is a peer comparison. */
  peerComparison?: PeerComparisonSnapshot;
  /** How the page prints each figure of the view: one entry for every figure that is not null. */
  figures: Record<string, WebFigure>;
  /** IDs of the quotes that state each data date, currency and period of the view. */
  citations: Record<string, string[]>;
  /** The quotes the figures and citations name. */
  quotes: WebQuote[];
  /** The pages the quotes are from. */
  sources: WebSource[];
}

/**
 * The language of a card's figures and words. `en`, `zh-Hans` and `zh-Hant` match `RoleLocale` in byok-sdk.
 *
 * - `en`: English: K / M / B scales.
 * - `zh-Hans`: Simplified Chinese: 万 / 亿 scales, and a rise is red by default.
 * - `zh-Hant`: Traditional Chinese: 萬 / 億 / 萬億 scales.
 * - `zh-HK`: Traditional Chinese in Hong Kong market terms (開市, 股東應佔溢利): the zh-Hant scales.
 */
export type Locale = "en" | "zh-Hans" | "zh-Hant" | "zh-HK";

/**
 * How a node stands out.
 *
 * - `neutral`: Gray: costs, the ordinary stages.
 * - `accent`: The app's accent: what the reader should follow, such as profit.
 */
export type FlowTone = "neutral" | "accent";

/** The finance widget component identifiers. */
export type FinanceComponent = "metric_compare" | "statement_chart" | "price_chart" | "price_trend" | "relative_trend" | "financial_trend" | "shareholding" | "peer_comparison" | "metric_table" | "event_timeline" | "change_list" | "kpi_strip" | "valuation_sensitivity" | "figure_chip" | "security_summary" | "statement_sankey" | "sector_map";

/** The snapshot each finance widget component renders. */
export interface FinanceSnapshotMap {
  metric_compare: MetricCompareSnapshot;
  statement_chart: StatementChartSnapshot;
  price_chart: PriceChartSnapshot;
  price_trend: PriceTrendSnapshot;
  relative_trend: RelativeTrendSnapshot;
  financial_trend: FinancialTrendSnapshot;
  shareholding: ShareholdingSnapshot;
  peer_comparison: PeerComparisonSnapshot;
  metric_table: MetricTableSnapshot;
  event_timeline: EventTimelineSnapshot;
  change_list: ChangeListSnapshot;
  kpi_strip: KpiSnapshot;
  valuation_sensitivity: ValuationSensitivitySnapshot;
  figure_chip: FigureChipSnapshot;
  security_summary: SecuritySummarySnapshot;
  statement_sankey: StatementSankeySnapshot;
  sector_map: SectorMapSnapshot;
}

/** The display props of each finance widget component. */
export interface FinancePropsMap {
  metric_compare: MetricCompareProps;
  statement_chart: StatementChartProps;
  price_chart: PriceChartProps;
  price_trend: PriceTrendProps;
  relative_trend: RelativeTrendProps;
  financial_trend: FinancialTrendProps;
  shareholding: ShareholdingProps;
  peer_comparison: PeerComparisonProps;
  metric_table: MetricTableProps;
  event_timeline: EventTimelineProps;
  change_list: ChangeListProps;
  kpi_strip: KpiStripProps;
  valuation_sensitivity: ValuationSensitivityProps;
  figure_chip: FigureChipProps;
  security_summary: SecuritySummaryProps;
  statement_sankey: StatementSankeyProps;
  sector_map: SectorMapProps;
}

/** Every contract type by name: what `validate` takes. */
export interface FinanceTypeMap {
  AdjustmentBasis: AdjustmentBasis;
  AmountMetric: AmountMetric;
  AmountMetricKind: AmountMetricKind;
  BookLevel: BookLevel;
  ChangeKind: ChangeKind;
  ChangeListEntry: ChangeListEntry;
  ChangeListProps: ChangeListProps;
  ChangeListSnapshot: ChangeListSnapshot;
  ChipDistributionSnapshot: ChipDistributionSnapshot;
  ChipLevel: ChipLevel;
  Company: Company;
  ContractKind: ContractKind;
  CryptoQuoteSnapshot: CryptoQuoteSnapshot;
  EventLink: EventLink;
  EventTimelineProps: EventTimelineProps;
  EventTimelineSnapshot: EventTimelineSnapshot;
  EventType: EventType;
  FigureChange: FigureChange;
  FigureChipProps: FigureChipProps;
  FigureChipSnapshot: FigureChipSnapshot;
  FinanceComponent: FinanceComponent;
  FinanceEvent: FinanceEvent;
  FinanceProps: FinanceProps;
  FinancialPeriod: FinancialPeriod;
  FinancialTrendProps: FinancialTrendProps;
  FinancialTrendSnapshot: FinancialTrendSnapshot;
  FlowTone: FlowTone;
  FramelessProps: FramelessProps;
  FundingMatrixRow: FundingMatrixRow;
  FundingMatrixSnapshot: FundingMatrixSnapshot;
  FundingPoint: FundingPoint;
  FundingSnapshot: FundingSnapshot;
  KLineMarker: KLineMarker;
  Kpi: Kpi;
  KpiChange: KpiChange;
  KpiSnapshot: KpiSnapshot;
  KpiStripProps: KpiStripProps;
  LiquidationLevel: LiquidationLevel;
  LiquidationLevels: LiquidationLevels;
  Locale: Locale;
  MarginSummarySnapshot: MarginSummarySnapshot;
  Metric: Metric;
  MetricCompareProps: MetricCompareProps;
  MetricCompareSnapshot: MetricCompareSnapshot;
  MetricCompareValues: MetricCompareValues;
  MetricKind: MetricKind;
  MetricTableCell: MetricTableCell;
  MetricTableProps: MetricTableProps;
  MetricTableSnapshot: MetricTableSnapshot;
  MissingReason: MissingReason;
  MissingReasons: MissingReasons;
  OpenPosition: OpenPosition;
  OrderBookSnapshot: OrderBookSnapshot;
  Pair: Pair;
  PeerComparisonProps: PeerComparisonProps;
  PeerComparisonSnapshot: PeerComparisonSnapshot;
  PerformanceMetric: PerformanceMetric;
  PerformancePeriod: PerformancePeriod;
  PerformancePoint: PerformancePoint;
  PerformanceSnapshot: PerformanceSnapshot;
  Period: Period;
  PeriodType: PeriodType;
  PositionSide: PositionSide;
  PositionSnapshot: PositionSnapshot;
  PriceBar: PriceBar;
  PriceChartProps: PriceChartProps;
  PriceChartSnapshot: PriceChartSnapshot;
  PriceIndicator: PriceIndicator;
  PriceOverlay: PriceOverlay;
  PricePoint: PricePoint;
  PriceTrendProps: PriceTrendProps;
  PriceTrendSnapshot: PriceTrendSnapshot;
  RegimeAsset: RegimeAsset;
  RegimeSnapshot: RegimeSnapshot;
  RelativeSeries: RelativeSeries;
  RelativeSeriesRole: RelativeSeriesRole;
  RelativeTrendProps: RelativeTrendProps;
  RelativeTrendSnapshot: RelativeTrendSnapshot;
  ReportKind: ReportKind;
  Sector: Sector;
  SectorMapProps: SectorMapProps;
  SectorMapSnapshot: SectorMapSnapshot;
  SecurityNames: SecurityNames;
  SecuritySummaryProps: SecuritySummaryProps;
  SecuritySummarySnapshot: SecuritySummarySnapshot;
  SensitivityAxis: SensitivityAxis;
  SensitivityAxisKind: SensitivityAxisKind;
  SensitivityBase: SensitivityBase;
  SensitivityMetric: SensitivityMetric;
  SensitivityReference: SensitivityReference;
  Shareholder: Shareholder;
  ShareholdingProps: ShareholdingProps;
  ShareholdingSnapshot: ShareholdingSnapshot;
  SignalCategory: SignalCategory;
  SignalEntry: SignalEntry;
  SignalSide: SignalSide;
  SignalSnapshot: SignalSnapshot;
  StatementChartProps: StatementChartProps;
  StatementChartSnapshot: StatementChartSnapshot;
  StatementFlowLink: StatementFlowLink;
  StatementFlowNode: StatementFlowNode;
  StatementPeriod: StatementPeriod;
  StatementReportKind: StatementReportKind;
  StatementSankeyProps: StatementSankeyProps;
  StatementSankeySnapshot: StatementSankeySnapshot;
  StatementTemplate: StatementTemplate;
  Subject: Subject;
  TokenSupplySnapshot: TokenSupplySnapshot;
  TokenUnlockEntry: TokenUnlockEntry;
  Unit: Unit;
  ValuationSensitivityProps: ValuationSensitivityProps;
  ValuationSensitivitySnapshot: ValuationSensitivitySnapshot;
  VenueRate: VenueRate;
  WebFigure: WebFigure;
  WebFigureScale: WebFigureScale;
  WebQuote: WebQuote;
  WebScale: WebScale;
  WebSign: WebSign;
  WebSource: WebSource;
  WebSourcedSnapshot: WebSourcedSnapshot;
  WidgetLayout: WidgetLayout;
  WidgetSize: WidgetSize;
}

/** JSON Schema (2020-12) of every contract type, with fin-ui's cross-field rules as `x-fin-ui-rules`. */
export declare const schema: {
  readonly $defs: { readonly [Name in keyof FinanceTypeMap]: object };
  readonly "x-fin-ui-components": { readonly [C in FinanceComponent]: { readonly props: keyof FinanceTypeMap; readonly snapshot: keyof FinanceTypeMap } };
  readonly [keyword: string]: unknown;
};

/** The finance widget components, in fin-ui's order. */
export declare const FINANCE_COMPONENTS: readonly FinanceComponent[];

/** fin-ui's finance data and rendering bounds. */
export declare const FIN_UI_LIMITS: {
  /** Maximum series points. */
  readonly SERIES_POINTS: 250;
  /** Maximum series per chart. */
  readonly SERIES_PER_CHART: 5;
  /** Maximum relative trend series. */
  readonly RELATIVE_TREND_SERIES: 6;
  /** Minimum number of requested metrics in a metric comparison. */
  readonly COMPARE_METRICS_MIN: 2;
  /** Maximum number of requested metrics in a metric comparison. */
  readonly COMPARE_METRICS_MAX: 3;
  /** Maximum statement metrics. */
  readonly STATEMENT_METRICS: 30;
  /** Maximum statement periods. */
  readonly STATEMENT_PERIODS: 2;
  /** Maximum peer metrics. */
  readonly PEER_METRICS: 3;
  /** Maximum metric table rows. */
  readonly TABLE_ROWS: 50;
  /** Maximum metric table columns, the metric name column included. */
  readonly TABLE_COLUMNS: 8;
  /** Maximum snapshot rows. */
  readonly SNAPSHOT_ROWS: 50;
  /** Minimum number of KPIs. */
  readonly KPIS_MIN: 2;
  /** Maximum number of KPIs. */
  readonly KPIS_MAX: 6;
  /** Minimum number of values on a sensitivity axis. */
  readonly SENSITIVITY_AXIS_MIN: 2;
  /** Maximum number of values on a sensitivity axis. */
  readonly SENSITIVITY_AXIS_MAX: 9;
  /** Maximum web pages one web-sourced view cites. */
  readonly WEB_SOURCES: 20;
  /** Maximum quotes of one web-sourced view. */
  readonly WEB_QUOTES: 200;
  /** Maximum length of a quote from a web page. */
  readonly WEB_QUOTE_CHARS: 200;
  /** Maximum label length. */
  readonly LABEL_CHARS: 120;
  /** Maximum length of finance notes and terms. */
  readonly FINANCE_DETAIL_CHARS: 240;
  /** Maximum identifier length. */
  readonly IDENTIFIER_CHARS: 64;
  /** Maximum URL length. */
  readonly URL_CHARS: 2048;
  /** Minimum significant digits of a price (a venue's tick precision). */
  readonly PRICE_DIGITS_MIN: 1;
  /** Maximum significant digits of a price: what binary64 carries. */
  readonly PRICE_DIGITS_MAX: 17;
  /** Maximum decimal places of an asset amount. */
  readonly DECIMALS_MAX: 100;
  /** Minimum hours between funding settlements. */
  readonly FUNDING_INTERVAL_HOURS_MIN: 1;
  /** Maximum hours between funding settlements. */
  readonly FUNDING_INTERVAL_HOURS_MAX: 8;
  /** Minimum strength step of a signal. */
  readonly SIGNAL_STRENGTH_MIN: 1;
  /** Maximum strength step of a signal. */
  readonly SIGNAL_STRENGTH_MAX: 5;
};
