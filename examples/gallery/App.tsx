import { mount, Scroll, signal, Text, View, type JSX } from "nsh";
import type {
  CryptoQuoteSnapshot, KLinePaneSpec, MarginSummarySnapshot, PerformanceSnapshot, PositionSnapshot, RegimeSnapshot,
  SankeyLinkSpec, SankeyNodeSpec, SignalSnapshot,
} from "fin-ui";
import {
  AsOf, FinancialTrendChart, PeerComparisonChart, PriceChart, PriceTrendChart, RelativeTrendChart, StatementChart, StatementSankeyChart,
  SectorMapChart,
  ChangeListCard, CryptoQuote, EventTimelineCard, FigureChip, Heatmap, KLine, KpiStrip, MetricCompareCard, MetricTableCard, Sankey, ShareholdingCard,
  SecuritySummaryCard, SourceLine, ValuationSensitivityCard,
} from "fin-ui";
import { BiasGauge, RadarChart, RegimeQuadrant, SignalList } from "fin-ui";
import type { RadarAxis, RadarSeries } from "fin-ui";
import { MarginSummary, PerformanceChart, PositionTable } from "fin-ui";
import type { TokenSupplySnapshot } from "fin-ui";
import { TokenSupply, TokenUnlock } from "fin-ui";
import { FundingDistribution, FundingMatrix, FundingRate } from "fin-ui";
import type { LiquidationLevels, OrderBookSnapshot } from "fin-ui";
import { DepthChart } from "fin-ui";
import type { ChipDistributionSnapshot, KLineMarker } from "fin-ui";
import { ChipDistribution, OrderBook, countText } from "fin-ui";
import { FIXTURES } from "./fixtures";
import { locale, t } from "./language";
import { PalettePicker } from "./palette";
import { BTC_FUNDING, CROSS_VENUE_FUNDING } from "./funding-fixtures";


/** The frame an app puts around a widget body: its title, the data's date and, when the snapshot names one, its source. */
function Frame(props: { title: string; asOf?: string; source?: string; children?: JSX.Element }) {
  return (
    <View class="gap-3 rounded-xl border border-border bg-card p-4">
      <Text class="text-sm font-semibold text-card-foreground">{props.title}</Text>
      {props.children}
      {props.asOf ? <AsOf date={props.asOf} locale={locale} /> : null}
      {props.source ? <SourceLine source={props.source} locale={locale} /> : null}
    </View>
  );
}

const fx = (name: string) => FIXTURES[name]!;

const FACTOR_AXES: RadarAxis[] = [
  { label: t("Value", "价值"), max: 2 },
  { label: t("Growth", "成长"), max: 2 },
  { label: t("Momentum", "动量"), max: 2 },
  { label: t("Quality", "质量"), max: 2 },
  { label: t("Low vol", "低波"), max: 2 },
  { label: t("Size", "规模"), max: 2 },
];

const FACTOR_SERIES: RadarSeries[] = [
  { name: t("Portfolio", "组合"), values: [1.4, 0.6, 1.1, 1.7, 0.9, 0.4] },
  { name: t("CSI 300", "沪深300"), values: [1.0, 1.0, 1.0, 1.0, 1.0, 1.0] },
];

const FLOW_NODES: SankeyNodeSpec[] = [
  { id: "rev", label: t("Revenue", "营业收入") },
  { id: "cogs", label: t("Cost of sales", "营业成本") },
  { id: "gross", label: t("Gross profit", "毛利"), tone: "accent" },
  { id: "sell", label: t("Selling expenses", "销售费用") },
  { id: "admin", label: t("Admin expenses", "管理费用") },
  { id: "rd", label: t("R&D", "研发费用") },
  { id: "op", label: t("Operating profit", "营业利润"), tone: "accent" },
  { id: "tax", label: t("Income tax", "所得税") },
  { id: "net", label: t("Net profit", "净利润"), tone: "accent" },
];

const FLOW_LINKS: SankeyLinkSpec[] = [
  { source: "rev", target: "cogs", value: 895.7 },
  { source: "rev", target: "gross", value: 627.7 },
  { source: "gross", target: "sell", value: 121.3 },
  { source: "gross", target: "admin", value: 64.8 },
  { source: "gross", target: "rd", value: 98.2 },
  { source: "gross", target: "op", value: 343.4 },
  { source: "op", target: "tax", value: 57.3 },
  { source: "op", target: "net", value: 286.1 },
];

/** Eight days of hourly BTC-USDT perpetual bars from Friday 2026-11-27 00:00 UTC, through a weekend and a month end. */
const PERP_BARS = Array.from({ length: 192 }, (_, h) => {
  const price = (k: number) => 97_000 + 2_400 * Math.sin(k / 17) + 900 * Math.sin(k / 5);
  const open = price(h - 1);
  const close = price(h);
  return {
    date: new Date(Date.UTC(2026, 10, 27) + h * 3_600_000).toISOString(),
    open,
    high: Math.max(open, close) + 180,
    low: Math.min(open, close) - 180,
    close,
    volume: 900 + 400 * Math.abs(Math.sin(h / 7)),
    funding: 0.0001 * Math.sin(h / 30) + 0.00002,
    openInterest: 5.2e9 + 3e8 * Math.sin(h / 40),
  };
});

/** A perpetual with every field, and a spot pair whose tiny price writes its zeros as a subscript. */
const BTC_PERP: CryptoQuoteSnapshot = {
  asOf: "2026-12-04T00:00:48Z",
  pair: { base: "BTC", quote: "USDT", venue: "Binance", contract: "perpetual" },
  priceDigits: 6,
  baseDecimals: 2,
  last: 97_412.3,
  open24h: 96_180.1,
  high24h: 98_020,
  low24h: 95_744.5,
  baseVolume24h: 182_345.678,
  quoteVolume24h: 17_612_000_000,
  mark: 97_410.87,
  index: 97_405.12,
  fundingRatePercent: 0.01,
  nextFundingTime: "2026-12-04T08:00:00Z",
  openInterest: 8_420_000_000,
};

const PEPE_SPOT: CryptoQuoteSnapshot = {
  asOf: "2026-12-04T00:00:48Z",
  pair: { base: "PEPE", quote: "USDT", venue: "OKX", contract: "spot" },
  priceDigits: 4,
  baseDecimals: 0,
  last: 0.00001834,
  open24h: 0.00001912,
  high24h: 0.00001951,
  low24h: 0.00001802,
  baseVolume24h: 4_812_330_000_000,
  quoteVolume24h: 89_120_000,
};

const PERP_PANES: KLinePaneSpec[] = [
  { key: "funding", label: t("Funding rate", "资金费率") },
  { key: "openInterest", label: t("Open interest", "持仓量"), kind: "line" },
];

const ASSETS = ["BTC", "ETH", "SOL", "BNB", "XRP", "DOGE"];

/** Daily return correlation, as `core::stats::correlation_matrix` and `correlation_grid` give it. */
const CORRELATION = [
  [1, 0.86, 0.78, 0.71, 0.58, 0.66],
  [0.86, 1, 0.81, 0.74, 0.55, 0.62],
  [0.78, 0.81, 1, 0.64, 0.49, 0.6],
  [0.71, 0.74, 0.64, 1, 0.46, 0.52],
  [0.58, 0.55, 0.49, 0.46, 1, 0.41],
  [0.66, 0.62, 0.6, 0.52, 0.41, 1],
];

const SECTORS = [t("Electronics", "电子"), t("Pharma & biotech", "医药生物"), t("Banks", "银行"), t("Food & beverage", "食品饮料"), t("Nonferrous metals", "有色金属")];
const PERIODS = [t("1M", "1月"), t("3M", "3月"), t("6M", "6月"), t("YTD", "今年"), t("1Y", "1年")];
const SECTOR_RETURNS = [
  [3.42, 8.15, 12.6, 18.3, 24.7],
  [-1.25, -4.8, -2.1, 1.35, -6.4],
  [0.8, 2.45, 5.9, 9.2, 14.1],
  [-2.6, -5.35, -8.7, null, -12.3],
  [5.1, 11.8, 19.4, 26.5, 31.2],
];
/** Signals an app computed for BTC-USDT perpetuals; the list and the gauge read the same snapshot. */
const SIGNALS: SignalSnapshot = {
  asOf: "2026-12-04T08:00:00Z",
  signals: [
    { direction: "long", category: "open_interest", name: t("Open interest rising", "持仓量放大"), timeframe: "4h", value: 6.8, kind: "percent", unit: "one", strength: 4, weight: 2, firedAt: "2026-12-04T06:00:00Z" },
    { direction: "short", category: "funding", name: t("High funding rate", "资金费率偏高"), timeframe: "8h", value: 0.045, kind: "percent", unit: "one", strength: 3, weight: 1.5, firedAt: "2026-12-04T00:00:00Z" },
    { direction: "long", category: "liquidation", name: t("Short liquidations", "空头强平"), timeframe: "1h", value: 3.2, kind: "amount", unit: "hundred_million", strength: 2, weight: 1, firedAt: "2026-12-04T07:42:00Z" },
    { direction: "long", category: "technical", name: "RSI", timeframe: "1d", value: 61.4, kind: "per_share", unit: "one", strength: 1, weight: 0.5, firedAt: "2026-12-02T00:00:00Z" },
  ],
};

/** 24-hour price and open-interest changes of perpetuals, open interest in USD. */
const REGIMES: RegimeSnapshot = {
  asOf: "2026-12-04",
  assets: [
    { code: "BTC", priceChangePercent: 2.4, openInterestChangePercent: 5.1, openInterest: 5.2e10 },
    { code: "ETH", priceChangePercent: 1.1, openInterestChangePercent: -3.8, openInterest: 2.1e10 },
    { code: "SOL", priceChangePercent: -4.6, openInterestChangePercent: 7.9, openInterest: 6.4e9 },
    { code: "DOGE", priceChangePercent: -2.2, openInterestChangePercent: -6.3, openInterest: 1.9e9 },
    { code: "XRP", priceChangePercent: 0.1, openInterestChangePercent: 1.4, openInterest: 3.3e9 },
  ],
};

/** A derivatives account on 2026-12-08: two open perpetual positions, its margin and 120 days of value. */
const POSITIONS: PositionSnapshot = {
  asOf: "2026-12-08",
  settleAsset: "USDC",
  settleDecimals: 2,
  positions: [
    {
      market: "BTC-PERP", side: "long", baseAsset: "BTC", size: 0.5, sizeDecimals: 4, priceSigDigits: 5,
      positionValue: 48_250.5, entryPrice: 95_000, markPrice: 96_501, unrealizedPnl: 750.5, roePercent: 15.55,
      liquidationPrice: 61_234.5, margin: 4_825.05, funding: -12.34,
    },
    {
      market: "PEPE-PERP", side: "short", baseAsset: "PEPE", size: 12_000_000, sizeDecimals: 0, priceSigDigits: 3,
      positionValue: 21.96, entryPrice: 0.00000175, markPrice: 0.00000183, unrealizedPnl: -0.96,
    },
  ],
};

const MARGIN: MarginSummarySnapshot = {
  asOf: "2026-12-08",
  settleAsset: "USDC",
  settleDecimals: 2,
  equity: 12_500.25,
  unrealizedPnl: 749.54,
  maintenanceMargin: 6_800,
  availableBalance: 2_100,
  marginUsagePercent: 54.4,
};

const PERFORMANCE: PerformanceSnapshot = {
  asOf: "2026-12-08",
  settleAsset: "USDC",
  settleDecimals: 2,
  points: Array.from({ length: 120 }, (_, d) => {
    const accountValue = 10_000 + 25 * d + 1_400 * Math.sin(d / 11) - 900 * Math.max(0, Math.sin((d - 60) / 9));
    return {
      date: new Date(Date.UTC(2026, 7, 11) + d * 86_400_000).toISOString().slice(0, 10),
      accountValue,
      pnl: accountValue - 10_000,
    };
  }),
};

/** A capped token on 2026-12-08: monthly unlocks to its team and investors, the first two within 30 days. */
const TOKEN_SUPPLY: TokenSupplySnapshot = {
  asOf: "2026-12-08",
  symbol: "ARB",
  quote: "USD",
  decimals: 0,
  price: 0.2934,
  circulating: 4_350_000_000,
  total: 10_000_000_000,
  max: 10_000_000_000,
  unlocks: [
    { date: "2026-12-16", recipient: "Team", amount: 56_130_000 },
    { date: "2026-12-16", recipient: "Investors", amount: 36_520_000 },
    { date: "2027-01-16", recipient: "Team", amount: 56_130_000 },
    { date: "2027-01-16", recipient: "Investors", amount: 36_520_000 },
    { date: "2027-03-16", recipient: "Ecosystem", amount: 120_000_000 },
  ],
};

/** A BTC-USDT perpetual book: 40 levels a side 2 USDT apart, with a bid wall 34 USDT under the mid. */
const BOOK: OrderBookSnapshot = {
  asOf: "2026-12-04T08:00:00Z",
  pair: { base: "BTC", quote: "USDT", venue: "Binance", contract: "perpetual" },
  priceDigits: 6,
  baseDecimals: 3,
  quoteDecimals: 0,
  bids: Array.from({ length: 40 }, (_, i) => ({
    price: 95_100 - 2 * i,
    quantity: Math.round((0.4 + 0.35 * Math.abs(Math.sin(i / 3)) + 0.08 * i + (i === 17 ? 4 : 0)) * 1000) / 1000,
  })),
  asks: Array.from({ length: 40 }, (_, i) => ({
    price: 95_100.5 + 2 * i,
    quantity: Math.round((0.3 + 0.4 * Math.abs(Math.cos(i / 4)) + 0.06 * i) * 1000) / 1000,
  })),
};

/** Estimated liquidations near the book's mid, in USDT notional. */
const BOOK_LIQUIDATIONS: LiquidationLevels = {
  asOf: "2026-12-04T08:00:00Z",
  sizeAsset: "USDT",
  levels: [
    { low: 95_030, high: 95_042, size: 11_200_000 },
    { low: 95_066, high: 95_072, size: 4_100_000 },
    { low: 95_150, high: 95_166, size: 18_700_000 },
  ],
};

/** Estimated liquidations across the hourly bars' range, in USDT notional. */
const PERP_LIQUIDATIONS: LiquidationLevels = {
  asOf: "2026-12-04T08:00:00Z",
  sizeAsset: "USDT",
  levels: [
    { low: 93_900, high: 94_300, size: 22_400_000 },
    { low: 96_800, high: 97_200, size: 9_600_000 },
    { low: 99_200, high: 99_700, size: 31_500_000 },
  ],
};

/** Corporate actions and crossover signals on the daily bars of `w04`. */
const TREND_MARKERS: KLineMarker[] = [
  { date: "2026-08-20", event: "dividend", label: t("Dividend 0.85", "派息 0.85") },
  { date: "2026-09-15", signal: "long", label: t("Golden cross", "金叉") },
  { date: "2026-10-13", event: "split", label: t("Split 1:2", "拆股 1:2") },
  { date: "2026-11-10", signal: "short", label: t("Death cross", "死叉") },
];

/** Daily ARB-USDT bars from 2026-10-20 to 2026-12-20 UTC, past the next unlock of `TOKEN_SUPPLY`. */
const ARB_BARS = Array.from({ length: 62 }, (_, d) => {
  const price = (k: number) => 0.3 + 0.025 * Math.sin(k / 6) + 0.008 * Math.sin(k / 2);
  const open = price(d - 1);
  const close = price(d);
  return {
    date: new Date(Date.UTC(2026, 9, 20) + d * 86_400_000).toISOString(),
    open,
    high: Math.max(open, close) + 0.004,
    low: Math.min(open, close) - 0.004,
    close,
    volume: 2.1e8 + 6e7 * Math.abs(Math.sin(d / 5)),
  };
});

/** The chart frame's as-of date is its last bar's UTC day, which is after the unlock it marks. */
const ARB_AS_OF = ARB_BARS[ARB_BARS.length - 1].date.slice(0, 10);

/** The next unlock as a lock-up marker, mapped as `KLineMarker` documents: the first unlock dated after `asOf`. */
const UNLOCK_MARKERS: KLineMarker[] = (() => {
  const unlocks = TOKEN_SUPPLY.unlocks ?? [];
  const next = unlocks.find((u) => u.date > TOKEN_SUPPLY.asOf);
  if (!next) return [];
  const amount = unlocks.filter((u) => u.date === next.date).reduce((sum, u) => sum + u.amount, 0);
  return [{ date: next.date, event: "lockup", label: `${t("Unlock", "解锁")} ${countText(amount, locale)} ${TOKEN_SUPPLY.symbol}` }];
})();

/** A two-humped cost distribution from 8.40 to 12.16 CNY, the price at 10.20 between the humps. */
const CHIPS: ChipDistributionSnapshot = {
  asOf: "2026-12-08",
  currency: "CNY",
  priceDigits: 4,
  price: 10.2,
  levels: Array.from({ length: 48 }, (_, i) => {
    const price = Math.round((8.4 + 0.08 * i) * 100) / 100;
    const hump = (center: number, width: number, height: number) => height * Math.exp(-(((price - center) / width) ** 2));
    return { price, percent: Math.round((hump(9.6, 0.45, 3.2) + hump(11.2, 0.35, 2.1) + 0.15) * 100) / 100 };
  }),
};

function App() {
  const compare = fx("w01");
  const kpis = fx("key figures");
  const figure = fx("figure");
  const figurePresses = signal(0);
  const profile = fx("security summary");
  const grid = fx("valuation sensitivity");
  const holders = fx("w07");
  const table = fx("w09");
  const events = fx("w11");
  const movers = fx("w14");
  const trend = fx("w04");
  return (
    <Scroll class="flex-1 bg-background">
      <View class="gap-4 p-6">
        <Text class="text-lg font-semibold text-foreground">fin-ui gallery</Text>
        <PalettePicker />
        <Frame title={t("Share price", "股价")} asOf={fx("w05").snapshot.asOf}>
          <PriceChart snapshot={{ ...fx("w05").snapshot, adjustmentBasis: "forward" }} locale={locale} />
        </Frame>
        <Frame title={t("Data freshness", "数据时效")}>
          <AsOf date="2026-12-08" locale={locale} />
          <AsOf date="2026-11-27" stale staleDays={12} locale={locale} />
        </Frame>
        <Frame title={t("Relative performance", "相对走势")} asOf={fx("w06").snapshot.asOf}>
          <RelativeTrendChart snapshot={fx("w06").snapshot} locale={locale} />
        </Frame>
        <Frame title={t("Financial trend", "财务趋势")} asOf={fx("w03").snapshot.asOf}>
          <FinancialTrendChart snapshot={fx("w03").snapshot} locale={locale} />
        </Frame>
        <Frame title={t("Statement", "报表")} asOf={fx("w02").snapshot.asOf}>
          <StatementChart snapshot={fx("w02").snapshot} locale={locale} />
        </Frame>
        <Frame title={t("Profit structure", "利润结构")} asOf={fx("statement sankey").snapshot.asOf} source={fx("statement sankey").snapshot.source}>
          <StatementSankeyChart snapshot={fx("statement sankey").snapshot} locale={locale} />
        </Frame>
        <Frame title={t("Sector moves", "板块涨跌")} asOf={fx("sector map").snapshot.asOf} source={fx("sector map").snapshot.source}>
          <SectorMapChart snapshot={fx("sector map").snapshot} locale={locale} />
        </Frame>
        <Frame title={t("Peer comparison", "同行对比")} asOf={fx("w08").snapshot.asOf}>
          <PeerComparisonChart snapshot={fx("w08").snapshot} locale={locale} />
        </Frame>
        <Frame title={t("Candlestick trend", "K 线走势")} asOf={fx("w04").snapshot.asOf}>
          <PriceTrendChart snapshot={fx("w04").snapshot} overlay={fx("w04").props.overlay} indicator={fx("w04").props.indicator} locale={locale} />
        </Frame>
        <Frame title={t("Metric comparison", "指标对比")} asOf={compare.snapshot.asOf}>
          <MetricCompareCard snapshot={compare.snapshot} props={compare.props} locale={locale} />
        </Frame>
        <Frame title={t("Key figures", "核心指标")} asOf={kpis.snapshot.asOf} source={kpis.snapshot.source}>
          <KpiStrip snapshot={{ ...kpis.snapshot, missingReasons: { "/items/4/value": "pending" } }} locale={locale} />
        </Frame>
        <Frame title={t("Single figure", "单个数值")} source={figure.snapshot.source}>
          <FigureChip snapshot={figure.snapshot} locale={locale} pressable onPress={() => figurePresses.set(figurePresses() + 1)} />
          <Text class="text-xs text-muted-foreground">{t(`Source opened: ${figurePresses()}`, `来源已打开 ${figurePresses()} 次`)}</Text>
        </Frame>
        <Frame title={t("Security profile", "证券概况")} asOf={profile.snapshot.asOf} source={profile.snapshot.source}>
          <SecuritySummaryCard snapshot={profile.snapshot} locale={locale} />
        </Frame>
        <Frame title={t("Valuation sensitivity", "估值敏感性")} asOf={grid.snapshot.asOf}>
          <ValuationSensitivityCard snapshot={grid.snapshot} locale={locale} />
        </Frame>
        <Frame title={t("Shareholders", "股东")} asOf={holders.snapshot.asOf}>
          <ShareholdingCard snapshot={holders.snapshot} locale={locale} />
        </Frame>
        <Frame title={t("Metric table", "指标表")} asOf={table.snapshot.asOf}>
          <MetricTableCard snapshot={table.snapshot} props={table.props} locale={locale} />
        </Frame>
        <Frame title={t("Company events", "公司事件")} asOf={events.snapshot.asOf}>
          <EventTimelineCard snapshot={events.snapshot} locale={locale} allowedOrigins={["https://www.hkexnews.hk"]} />
        </Frame>
        <Frame title={t("Watchlist movers", "自选股异动")} asOf={movers.snapshot.asOf}>
          <ChangeListCard snapshot={movers.snapshot} locale={locale} />
        </Frame>
        <Frame title={t("Profit flow · CNY 100M", "利润流向 · 亿元")} asOf="2026-12-05">
          <Sankey
            class="h-72"
            nodes={FLOW_NODES}
            links={FLOW_LINKS}
            unit="hundred_million"
            locale={locale}
            currency="CNY"
            showPercent
          />
        </Frame>
        <Frame title={t("Return correlation · daily", "收益相关性 · 日度")} asOf="2026-12-08">
          <Heatmap rows={ASSETS} columns={ASSETS} values={CORRELATION} kind="per_share" extent={1} locale={locale} />
        </Frame>
        <Frame title={t("Industry returns", "行业涨跌幅")} asOf="2026-12-08">
          <Heatmap
            rows={SECTORS}
            columns={PERIODS}
            values={SECTOR_RETURNS}
            kind="percent"
            extremes
            spreadLabel={t("Spread", "区间差")}
            locale={locale}
          />
        </Frame>
        <Frame title={t("Candlesticks", "K 线")} asOf={trend.snapshot.asOf}>
          <KLine
            data={trend.snapshot.bars}
            class="h-80"
            upClass="fill-price-down stroke-price-down"
            downClass="fill-price-up stroke-price-up"
            flatClass="fill-muted-foreground stroke-muted-foreground"
            seriesClasses={["stroke-chart-1", "stroke-chart-3", "stroke-chart-4", "stroke-chart-5"]}
            gridClass="stroke-border"
            crosshairClass="stroke-muted-foreground"
            labelClass="text-xs text-muted-foreground"
            tagClass="bg-muted px-1 rounded-sm"
          />
        </Frame>
        <Frame title={t("Crypto quotes", "加密报价")}>
          <CryptoQuote snapshot={BTC_PERP} now="2026-12-04T00:00:48Z" locale={locale} />
          <CryptoQuote snapshot={PEPE_SPOT} locale={locale} />
        </Frame>
        <Frame title={t("BTC-USDT perpetual · 1 hour", "BTC-USDT 永续 · 1 小时")} asOf="2026-12-04">
          <KLine
            data={PERP_BARS}
            session="continuous"
            panes={PERP_PANES}
            class="h-96"
            upClass="fill-price-down stroke-price-down"
            downClass="fill-price-up stroke-price-up"
            flatClass="fill-muted-foreground stroke-muted-foreground"
            seriesClasses={["stroke-chart-1", "stroke-chart-3", "stroke-chart-4", "stroke-chart-5"]}
            gridClass="stroke-border"
            crosshairClass="stroke-muted-foreground"
            labelClass="text-xs text-muted-foreground"
            tagClass="bg-muted px-1 rounded-sm"
          />
        </Frame>
        <Frame title={t("Signals", "信号")} asOf={SIGNALS.asOf}>
          <SignalList snapshot={SIGNALS} locale={locale} />
        </Frame>
        <Frame title={t("Long/short bias", "多空倾向")} asOf={SIGNALS.asOf}>
          <BiasGauge snapshot={SIGNALS} locale={locale} class="h-36" />
        </Frame>
        <Frame title={t("Price × open interest · 24 hours", "价格 × 持仓量 · 24 小时")} asOf={REGIMES.asOf}>
          <RegimeQuadrant snapshot={REGIMES} locale={locale} priceDeadZone={0.2} class="h-80" />
        </Frame>
        <Frame title={t("Factor exposure · portfolio vs benchmark", "因子暴露 · 组合对比基准")} asOf="2026-12-04">
          <RadarChart axes={FACTOR_AXES} series={FACTOR_SERIES} locale={locale} class="h-80" />
        </Frame>
        <Frame title={t("Positions", "持仓")} asOf={POSITIONS.asOf}>
          <PositionTable snapshot={POSITIONS} locale={locale} />
        </Frame>
        <Frame title={t("Account margin", "账户保证金")} asOf={MARGIN.asOf}>
          <MarginSummary snapshot={MARGIN} locale={locale} />
        </Frame>
        <Frame title={t("Account performance", "账户表现")} asOf={PERFORMANCE.asOf}>
          <PerformanceChart snapshot={PERFORMANCE} period="90d" locale={locale} />
        </Frame>
        <Frame title={t("ARB supply", "ARB 供应")} asOf={TOKEN_SUPPLY.asOf}>
          <TokenSupply snapshot={TOKEN_SUPPLY} locale={locale} />
        </Frame>
        <Frame title={t("ARB unlock schedule", "ARB 解锁计划")} asOf={TOKEN_SUPPLY.asOf}>
          <TokenUnlock snapshot={TOKEN_SUPPLY} locale={locale} />
        </Frame>
        <Frame title={t("Funding rate · BTC-USDT perpetual", "资金费率 · BTC-USDT 永续")} asOf="2026-12-04">
          <FundingRate snapshot={BTC_FUNDING} now="2026-12-04T05:12:30Z" locale={locale} />
        </Frame>
        <Frame title={t("Funding rate distribution · 30 days", "资金费率分布 · 30 天")} asOf="2026-12-04">
          <FundingDistribution snapshot={BTC_FUNDING} locale={locale} />
        </Frame>
        <Frame title={t("Funding rate · across venues", "资金费率 · 跨交易所")} asOf={CROSS_VENUE_FUNDING.asOf}>
          <FundingMatrix snapshot={CROSS_VENUE_FUNDING} locale={locale} />
        </Frame>
        <Frame title={t("BTC-USDT perpetual · depth", "BTC-USDT 永续 · 深度")} asOf={BOOK.asOf}>
          <DepthChart snapshot={BOOK} liquidations={BOOK_LIQUIDATIONS} locale={locale} />
        </Frame>
        <Frame title={t("BTC-USDT perpetual · liquidation bands", "BTC-USDT 永续 · 强平区间")} asOf={PERP_LIQUIDATIONS.asOf}>
          <KLine
            data={PERP_BARS}
            session="continuous"
            liquidations={PERP_LIQUIDATIONS}
            liquidationClass="fill-warning text-warning"
            class="h-80"
            upClass="fill-price-down stroke-price-down"
            downClass="fill-price-up stroke-price-up"
            flatClass="fill-muted-foreground stroke-muted-foreground"
            seriesClasses={["stroke-chart-1", "stroke-chart-3", "stroke-chart-4", "stroke-chart-5"]}
            gridClass="stroke-border"
            crosshairClass="stroke-muted-foreground"
            labelClass="text-xs text-muted-foreground"
            tagClass="bg-muted px-1 rounded-sm"
          />
        </Frame>
        <Frame title={t("BTC-USDT perpetual · order book", "BTC-USDT 永续 · 订单簿")} asOf={BOOK.asOf}>
          <OrderBook snapshot={BOOK} levels={10} locale={locale} />
        </Frame>
        <Frame title={t("Cost distribution", "筹码分布")} asOf={CHIPS.asOf}>
          <ChipDistribution snapshot={CHIPS} locale={locale} />
        </Frame>
        <Frame title={t("Candlesticks · corporate actions and signals", "K 线 · 公司行动与信号")} asOf={trend.snapshot.asOf}>
          <KLine
            data={trend.snapshot.bars}
            markers={TREND_MARKERS}
            markerClass="fill-chart-3 text-chart-3"
            class="h-80"
            upClass="fill-price-down stroke-price-down"
            downClass="fill-price-up stroke-price-up"
            flatClass="fill-muted-foreground stroke-muted-foreground"
            seriesClasses={["stroke-chart-1", "stroke-chart-3", "stroke-chart-4", "stroke-chart-5"]}
            gridClass="stroke-border"
            crosshairClass="stroke-muted-foreground"
            labelClass="text-xs text-muted-foreground"
            tagClass="bg-muted px-1 rounded-sm"
          />
        </Frame>
        <Frame title={t("ARB-USDT · daily · unlock", "ARB-USDT · 日线 · 解锁")} asOf={ARB_AS_OF}>
          <KLine
            data={ARB_BARS}
            session="continuous"
            markers={UNLOCK_MARKERS}
            markerClass="fill-chart-4 text-chart-4"
            class="h-80"
            upClass="fill-price-down stroke-price-down"
            downClass="fill-price-up stroke-price-up"
            flatClass="fill-muted-foreground stroke-muted-foreground"
            seriesClasses={["stroke-chart-1", "stroke-chart-3", "stroke-chart-4", "stroke-chart-5"]}
            gridClass="stroke-border"
            crosshairClass="stroke-muted-foreground"
            labelClass="text-xs text-muted-foreground"
            tagClass="bg-muted px-1 rounded-sm"
          />
        </Frame>
      </View>
    </Scroll>
  );
}

mount(App);
