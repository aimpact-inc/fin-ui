import type {
  AnalystSnapshot, DividendHistorySnapshot, EconomicCalendarSnapshot, IntradaySnapshot, MoneyFlowSnapshot, NewsSnapshot, PeerTableSnapshot, QuoteSnapshot,
  ScatterSnapshot, TreemapSnapshot, ValuationHistorySnapshot, WaterfallSnapshot,
} from "fin-ui";

export interface ResearchFixtures {
  quote: QuoteSnapshot;
  analyst: AnalystSnapshot;
  news: NewsSnapshot;
  calendar: EconomicCalendarSnapshot;
  treemap: TreemapSnapshot;
  peers: PeerTableSnapshot;
  waterfall: WaterfallSnapshot;
  peBand: ValuationHistorySnapshot;
  scatter: ScatterSnapshot;
  moneyFlow: MoneyFlowSnapshot;
  intraday: IntradaySnapshot;
  dividends: DividendHistorySnapshot;
}

/** Sample research data for the gallery, in English or Chinese names (the data tool's own words). */
export function researchFixtures(lang: "en" | "zh"): ResearchFixtures {
  const n = (en: string, zh: string) => (lang === "en" ? en : zh);
  let seed = 11;
  const rand = () => ((seed = (seed * 16807) % 2147483647) / 2147483647) - 0.5;
  const walk = (len: number, start: number, drift: number, vol: number) => {
    const out: number[] = [];
    let v = start;
    for (let i = 0; i < len; i++) { v *= 1 + drift + rand() * vol; out.push(Number(v.toFixed(2))); }
    return out;
  };
  const asOf = "2026-12-05";
  const times: string[] = [];
  for (let m = 0; m <= 330; m += 5) {
    const t = m < 150 ? 570 + m : 780 + (m - 150);
    if (t > 960) break;
    times.push(`${String(Math.floor(t / 60)).padStart(2, "0")}:${String(t % 60).padStart(2, "0")}`);
  }
  const prices = walk(times.length, 125.46, 0.0004, 0.006);
  let cum = 0, vol = 0;
  const averages = prices.map((p, i) => { const v = 1 + Math.abs(rand()) * 3; cum += p * v; vol += v; return Number((cum / vol).toFixed(2)); });
  const peDates: string[] = [];
  for (let y = 2022; y <= 2026; y++) for (let m = 1; m <= 12; m += 1) peDates.push(`${y}-${String(m).padStart(2, "0")}-01`);
  const pe = walk(peDates.length, 12.5, 0.006, 0.06);
  const flowDates = Array.from({ length: 20 }, (_, i) => `2026-11-${String(7 + i).padStart(2, "0")}`.replace("2026-11-31", "2026-12-01"));
  return {
    quote: {
      asOf, name: n("Yunfan Tech", "云帆科技"), symbol: "DEMO.HK", currency: "HKD", session: n("Close 12-05 16:10", "12月5日 16:10 收盘"),
      price: 128.4, change: 2.94, changePercent: 2.35, extended: { label: n("After hours", "盘后"), price: 128.6, changePercent: 0.16 },
      open: 126, high: 129.8, low: 125.1, previousClose: 125.46, turnover: 1862000000, marketCap: 152300000000, pe: 18.2,
      dividendYieldPercent: 1.8, week52Low: 98.2, week52High: 156.8,
    },
    analyst: {
      asOf, currency: "HKD", window: n("Past 90 days", "近 90 天"), price: 128.4, targetLow: 110, targetMean: 148.5, targetHigh: 175,
      buy: 8, hold: 3, sell: 1,
      changes: [
        { date: "2026-12-03", firm: n("Sample Securities", "示例证券"), rating: "buy", from: 150, to: 165 },
        { date: "2026-11-28", firm: n("Sample Intl", "示例国际"), rating: "hold", from: 132, to: 138 },
        { date: "2026-11-20", firm: n("Sample Capital", "示例资本"), rating: "buy", from: 155, to: 155 },
        { date: "2026-11-14", firm: n("Sample Research", "示例研究"), rating: "sell", from: 118, to: 110 },
      ],
    },
    news: {
      asOf,
      items: [
        { time: "14:32", title: n("Yunfan Tech's Q3 cloud revenue up 31%, ahead of forecasts", "云帆科技三季度云业务收入增长 31%，高于市场预期"), source: n("Sample Finance", "示例财经"), sentiment: "positive", symbols: [{ name: n("Yunfan Tech", "云帆科技"), changePercent: 2.35 }] },
        { time: "13:05", title: n("Regulator consults on platform rules for cross-border data", "监管就平台经济征求意见，涉及数据跨境与算法备案"), source: n("Sample Securities Daily", "示例证券报"), sentiment: "neutral", symbols: [{ name: n("HK Tech", "港股科技"), changePercent: -0.42 }] },
        { time: "11:48", title: n("Yuanhang Auto's November deliveries fall 12% amid price war", "远航汽车 11 月交付量环比下滑 12%，价格战持续"), source: n("Sample Flash", "示例快讯"), sentiment: "negative", symbols: [{ name: n("Yuanhang Auto", "远航汽车"), changePercent: -3.18 }] },
        { time: "10:20", title: n("Several brokers raise Yunfan Tech targets by 8% on average", "多家机构上调云帆科技目标价，平均上调 8%"), source: n("Sample Research", "示例研究"), sentiment: "positive", symbols: [{ name: n("Yunfan Tech", "云帆科技"), changePercent: 2.35 }] },
      ],
    },
    calendar: {
      asOf: "2026-12-10T22:00:00+08:00",
      timeZone: "HKT",
      events: [
        { date: "2026-12-10", time: "21:30", region: n("US", "美国"), title: n("CPI, year on year", "CPI 同比"), period: n("Nov", "11 月"), importance: "high", kind: "percent", actual: 2.9, forecast: 2.8, previous: 2.7 },
        { date: "2026-12-10", time: "09:30", region: n("China", "中国"), title: n("PPI, year on year", "PPI 同比"), period: n("Nov", "11 月"), importance: "medium", kind: "percent", actual: -1.2, forecast: -1.2, previous: -1.4 },
        { date: "2026-12-10", time: "21:30", region: n("US", "美国"), title: n("Initial jobless claims", "首次申请失业救济人数"), importance: "medium", kind: "count", actual: 218000, forecast: 225000, previous: 231000 },
        { date: "2026-12-11", time: "03:00", region: n("US", "美国"), title: n("Fed rate decision, upper bound", "美联储利率决议（上限）"), importance: "high", kind: "percent", forecast: 3.5, previous: 3.75 },
        { date: "2026-12-11", time: "03:30", region: n("US", "美国"), title: n("Fed chair's press conference", "美联储主席记者会"), importance: "high" },
        { date: "2026-12-14", region: n("Japan", "日本"), title: n("Tankan survey week", "短观调查周"), importance: "low" },
      ],
    },
    treemap: {
      asOf,
      items: [
        { label: n("Yunfan", "云帆科技"), weight: 1523, changePercent: 2.35 },
        { label: n("Starbridge", "星桥网络"), weight: 1210, changePercent: 1.12 },
        { label: n("Yuanhang", "远航汽车"), weight: 880, changePercent: -3.18 },
        { label: n("Lanhai Semi", "蓝海半导体"), weight: 760, changePercent: 4.62 },
        { label: n("Qingshi", "青石电商"), weight: 590, changePercent: -0.84 },
        { label: n("Hailuo Games", "海螺游戏"), weight: 380, changePercent: -1.72 },
        { label: n("Hanhai Pay", "瀚海支付"), weight: 360, changePercent: 0.95 },
        { label: n("Beichen Cloud", "北辰云"), weight: 420, changePercent: 0.36 },
        { label: n("Weiguang Med", "微光医疗"), weight: 260, changePercent: -2.4 },
        { label: n("Tianji Logistics", "天际物流"), weight: 150, changePercent: 0.12 },
      ],
    },
    peers: {
      asOf, firstIsSubject: true, trendDays: 30,
      rows: [
        { name: n("Yunfan Tech", "云帆科技"), symbol: "DEMO.HK", price: 128.4, changePercent: 2.35, marketCap: 152300000000, pe: 18.2, revenueGrowthPercent: 12.4, trend: walk(30, 120, 0.002, 0.02) },
        { name: n("Starbridge Net", "星桥网络"), symbol: "DEMO2.HK", price: 86.15, changePercent: 1.12, marketCap: 121000000000, pe: 21.6, revenueGrowthPercent: 9.8, trend: walk(30, 86, 0, 0.02) },
        { name: n("Beichen Cloud", "北辰云"), symbol: "DEMO3.HK", price: 42.08, changePercent: 0.36, marketCap: 42000000000, pe: 35.4, revenueGrowthPercent: 27.1, trend: walk(30, 44, -0.002, 0.02) },
        { name: n("Qingshi Retail", "青石电商"), symbol: "DEMO4.HK", price: 63.7, changePercent: -0.84, marketCap: 59000000000, pe: 14.8, revenueGrowthPercent: -2.6, trend: walk(30, 63, 0.001, 0.02) },
      ],
    },
    waterfall: {
      asOf, unit: n("CNY 100M", "单位：亿元"), startLabel: n("Last year", "去年同期"), start: 53.9, endLabel: n("This year", "今年"),
      steps: [
        { label: n("Revenue", "营收增长"), value: 9.8 },
        { label: n("Margin", "毛利率下降"), value: -3.3 },
        { label: n("R&D", "研发增加"), value: -2.6 },
        { label: n("Costs", "费用节省"), value: 1.4 },
        { label: n("Tax, other", "税及其他"), value: -0.9 },
      ],
    },
    peBand: { asOf, metric: n("P/E", "市盈率"), dates: peDates, values: pe },
    scatter: {
      asOf, x: { label: n("Revenue growth", "营收增速"), kind: "percent" }, y: { label: n("P/E", "市盈率"), kind: "ratio" },
      points: [
        { label: n("Yunfan", "云帆科技"), x: 12.4, y: 18.2, size: 1523, highlight: true },
        { label: n("Starbridge", "星桥网络"), x: 9.8, y: 21.6, size: 1210 },
        { label: n("Beichen", "北辰云"), x: 27.1, y: 35.4, size: 420 },
        { label: n("Qingshi", "青石电商"), x: -2.6, y: 14.8, size: 590 },
        { label: n("Hailuo", "海螺游戏"), x: 4.3, y: 11.9, size: 380 },
        { label: n("Lanhai", "蓝海半导体"), x: 31.5, y: 42.1, size: 760 },
        { label: n("Weiguang", "微光医疗"), x: 6.2, y: 27.3, size: 260 },
      ],
    },
    moneyFlow: { asOf, currency: "HKD", dates: flowDates, net: walk(20, 1, 0, 0).map(() => Number((rand() * 3e8 + 0.3e8).toFixed(0))) },
    intraday: {
      asOf: "2026-12-05T16:10", currency: "HKD", times, prices, averages, volumes: prices.map(() => Math.round(2e5 + Math.abs(rand()) * 8e5)),
      previousClose: 125.46, ticks: ["09:30", "13:00", "16:00"].filter((t) => times.includes(t)),
    },
    dividends: {
      asOf, currency: "HKD", yieldPercent: 1.8,
      years: [{ label: "2021", value: 1.2 }, { label: "2022", value: 1.35 }, { label: "2023", value: 1.1 }, { label: "2024", value: 1.62 }, { label: "2025", value: 2.05 }, { label: "2026", value: 2.31 }],
    },
  };
}
