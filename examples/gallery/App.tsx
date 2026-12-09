import { mount, Scroll, Text, View } from "nsh";
import {
  AsOf, FinancialTrendChart, PeerComparisonChart, PriceChart, PriceTrendChart, RelativeTrendChart, StatementChart,
  ChangeListCard, EventTimelineCard, KLine, KpiStrip, MetricCompareCard, MetricTableCard, Sankey, ShareholdingCard,
  ValuationSensitivityCard,
} from "fin-ui";
import { MarginSummary, PerformanceChart, PositionTable } from "fin-ui";
import { FIXTURES } from "./fixtures.ts";

/** The gallery's locale: `LOCALE=en` etc. is not read here; change it to see the others. */
const locale = "zh-Hans" as const;

/** The frame an app puts around a widget body: its title and the data's date. */
function Frame(props: { title: string; asOf?: string; children: unknown }) {
  return (
    <View class="gap-3 rounded-xl border border-border bg-card p-4">
      <Text class="text-sm font-semibold text-card-foreground">{props.title}</Text>
      {props.children}
      {props.asOf ? <Text class="text-xs text-muted-foreground">数据截至 {props.asOf}</Text> : null}
    </View>
  );
}

const fx = (name: string) => FIXTURES[name]!;

const FLOW_NODES = [
  { id: "rev", label: "营业收入" },
  { id: "cogs", label: "营业成本" },
  { id: "gross", label: "毛利", tone: "accent" },
  { id: "sell", label: "销售费用" },
  { id: "admin", label: "管理费用" },
  { id: "rd", label: "研发费用" },
  { id: "op", label: "营业利润", tone: "accent" },
  { id: "tax", label: "所得税" },
  { id: "net", label: "净利润", tone: "accent" },
] as const;

const FLOW_LINKS = [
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

const PERP_PANES = [
  { key: "funding", label: "资金费率" },
  { key: "openInterest", label: "持仓量", kind: "line" },
] as const;

/** A derivatives account on 2026-12-08: two open perpetual positions, its margin and 120 days of value. */
const POSITIONS = {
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
} as const;

const MARGIN = {
  asOf: "2026-12-08",
  settleAsset: "USDC",
  settleDecimals: 2,
  equity: 12_500.25,
  unrealizedPnl: 749.54,
  maintenanceMargin: 6_800,
  availableBalance: 2_100,
  marginUsagePercent: 54.4,
};

const PERFORMANCE = {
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

function App() {
  const compare = fx("w01");
  const kpis = fx("key figures");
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
        <Frame title="股价" asOf={fx("w05").snapshot.asOf}>
          <PriceChart snapshot={{ ...fx("w05").snapshot, adjustmentBasis: "forward" }} locale={locale} />
        </Frame>
        <Frame title="数据时效">
          <AsOf date="2026-12-08" locale={locale} />
          <AsOf date="2026-11-27" stale staleDays={12} locale={locale} />
        </Frame>
        <Frame title="相对走势" asOf={fx("w06").snapshot.asOf}>
          <RelativeTrendChart snapshot={fx("w06").snapshot} locale={locale} />
        </Frame>
        <Frame title="财务趋势" asOf={fx("w03").snapshot.asOf}>
          <FinancialTrendChart snapshot={fx("w03").snapshot} locale={locale} />
        </Frame>
        <Frame title="报表" asOf={fx("w02").snapshot.asOf}>
          <StatementChart snapshot={fx("w02").snapshot} locale={locale} />
        </Frame>
        <Frame title="同行对比" asOf={fx("w08").snapshot.asOf}>
          <PeerComparisonChart snapshot={fx("w08").snapshot} locale={locale} />
        </Frame>
        <Frame title="K 线走势" asOf={fx("w04").snapshot.asOf}>
          <PriceTrendChart snapshot={fx("w04").snapshot} overlay={fx("w04").props.overlay} indicator={fx("w04").props.indicator} locale={locale} />
        </Frame>
        <Frame title="指标对比" asOf={compare.snapshot.asOf}>
          <MetricCompareCard snapshot={compare.snapshot} props={compare.props} locale={locale} />
        </Frame>
        <Frame title="核心指标" asOf={kpis.snapshot.asOf}>
          <KpiStrip snapshot={{ ...kpis.snapshot, missingReasons: { "/items/4/value": "pending" } }} locale={locale} />
        </Frame>
        <Frame title="估值敏感性" asOf={grid.snapshot.asOf}>
          <ValuationSensitivityCard snapshot={grid.snapshot} locale={locale} />
        </Frame>
        <Frame title="股东" asOf={holders.snapshot.asOf}>
          <ShareholdingCard snapshot={holders.snapshot} locale={locale} />
        </Frame>
        <Frame title="指标表" asOf={table.snapshot.asOf}>
          <MetricTableCard snapshot={table.snapshot} props={table.props} locale={locale} />
        </Frame>
        <Frame title="公司事件" asOf={events.snapshot.asOf}>
          <EventTimelineCard snapshot={events.snapshot} locale={locale} allowedOrigins={["https://www.hkexnews.hk"]} />
        </Frame>
        <Frame title="自选股异动" asOf={movers.snapshot.asOf}>
          <ChangeListCard snapshot={movers.snapshot} locale={locale} />
        </Frame>
        <Frame title="利润流向 · 亿元" asOf="2026-12-05">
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
        <Frame title="K 线" asOf={trend.snapshot.asOf}>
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
        <Frame title="BTC-USDT 永续 · 1 小时" asOf="2026-12-04">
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
        <Frame title="持仓" asOf={POSITIONS.asOf}>
          <PositionTable snapshot={POSITIONS} locale={locale} />
        </Frame>
        <Frame title="账户保证金" asOf={MARGIN.asOf}>
          <MarginSummary snapshot={MARGIN} locale={locale} />
        </Frame>
        <Frame title="账户表现" asOf={PERFORMANCE.asOf}>
          <PerformanceChart snapshot={PERFORMANCE} period="90d" locale={locale} />
        </Frame>
      </View>
    </Scroll>
  );
}

mount(App);
