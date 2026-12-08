import { mount, Scroll, Text, View } from "nsh";
import { KLine, KpiStrip, Sankey } from "fin-ui";

/** Deterministic sample sessions: a gentle up-trend with noise. */
function sessions(n: number) {
  const rows = [];
  let close = 100;
  let seed = 7;
  const rand = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  for (let i = 0; i < n; i++) {
    const open = close;
    close = Math.max(1, open * (1 + (rand() - 0.47) * 0.04));
    const high = Math.max(open, close) * (1 + rand() * 0.01);
    const low = Math.min(open, close) * (1 - rand() * 0.01);
    const day = new Date(Date.UTC(2026, 5, 1) + i * 86400000).toISOString().slice(0, 10);
    rows.push({ date: day, open, high, low, close, volume: Math.round(1e6 * (0.5 + rand())) });
  }
  return rows;
}


const KPIS = {
  asOf: "2026-12-05",
  currency: "CNY",
  unit: "hundred_million",
  items: [
    { id: "rev", label: "营业收入", kind: "amount", value: 1523.4, change: { value: 12.6, unit: "percent", vs: "同比" } },
    { id: "np", label: "归母净利润", kind: "amount", value: 286.1, change: { value: -3.4, unit: "percent", vs: "同比" } },
    { id: "gm", label: "毛利率", kind: "percent", value: 41.2, change: { value: 1.3, unit: "pp", vs: "上季" } },
    { id: "pe", label: "市盈率 TTM", kind: "ratio", value: 18.6 },
    { id: "eps", label: "每股收益", kind: "per_share", value: null, change: { value: null, unit: "abs" } },
  ],
} as const;

const KPIS_EN = {
  asOf: "2026-12-05",
  currency: "USD",
  unit: "million",
  items: [
    { id: "rev", label: "Revenue", kind: "amount", value: 94930, change: { value: 6.1, unit: "percent", vs: "YoY" } },
    { id: "ni", label: "Net income", kind: "amount", value: 14736, change: { value: -35.8, unit: "percent", vs: "YoY" } },
    { id: "gm", label: "Gross margin", kind: "percent", value: 46.2, change: { value: 0.9, unit: "pp", vs: "QoQ" } },
  ],
} as const;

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

function App() {
  return (
    <Scroll class="flex-1 bg-background">
      <View class="gap-4 p-6">
        <Text class="text-lg font-semibold text-foreground">fin-ui gallery</Text>
        <KpiStrip title="核心指标" locale="zh-Hans" snapshot={KPIS} />
        <KpiStrip title="Key figures" locale="en" snapshot={KPIS_EN} />
        <View class="gap-3 rounded-xl border border-border bg-card p-4">
          <Text class="text-sm font-semibold text-card-foreground">利润流向 · 亿元</Text>
          <Sankey class="h-72" nodes={FLOW_NODES} links={FLOW_LINKS} unit="hundred_million" locale="zh-Hans" />
          <Text class="text-xs text-muted-foreground">数据截至 2026-12-05</Text>
        </View>
        <KLine
          data={sessions(160)}
          class="h-80 rounded-xl border border-border bg-card"
          upClass="fill-price-up stroke-price-up"
          downClass="fill-price-down stroke-price-down"
          flatClass="fill-muted-foreground stroke-muted-foreground"
          seriesClasses={["stroke-chart-1", "stroke-chart-3", "stroke-chart-4", "stroke-chart-5"]}
          gridClass="stroke-border"
          crosshairClass="stroke-muted-foreground"
          labelClass="text-xs text-muted-foreground"
          tagClass="bg-foreground px-1 rounded-sm"
        />
      </View>
    </Scroll>
  );
}

mount(App);
