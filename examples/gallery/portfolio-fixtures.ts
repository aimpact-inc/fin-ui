import type {
  AllocationSnapshot, CashflowSnapshot, ContributionSnapshot, HoldingsSnapshot, NavSnapshot, PortfolioSummarySnapshot,
  RebalanceSnapshot, RiskSnapshot, YieldCurveSnapshot,
} from "fin-ui";

export interface PortfolioFixtures {
  summary: PortfolioSummarySnapshot;
  nav: NavSnapshot;
  allocation: AllocationSnapshot;
  holdings: HoldingsSnapshot;
  contribution: ContributionSnapshot;
  risk: RiskSnapshot;
  rebalance: RebalanceSnapshot;
  cashflow: CashflowSnapshot;
  yieldCurve: YieldCurveSnapshot;
}

/** Sample portfolio data for the gallery, in English or Chinese names (the data tool's own words). */
export function portfolioFixtures(lang: "en" | "zh"): PortfolioFixtures {
  const n = (en: string, zh: string) => (lang === "en" ? en : zh);
  const dates: string[] = [];
  const own: number[] = [];
  const bench: number[] = [];
  let day = Date.UTC(2025, 11, 5);
  let a = 1, b = 1, seed = 7;
  const rand = () => ((seed = (seed * 16807) % 2147483647) / 2147483647) - 0.5;
  while (dates.length < 250) {
    const d = new Date(day);
    if (d.getUTCDay() !== 0 && d.getUTCDay() !== 6) {
      dates.push(d.toISOString().slice(0, 10));
      a *= 1 + 0.0007 + rand() * 0.022;
      b *= 1 + 0.0002 + rand() * 0.016;
      own.push(Number(a.toFixed(4)));
      bench.push(Number(b.toFixed(4)));
    }
    day += 86400000;
  }
  const asOf = dates[dates.length - 1]!;
  return {
    summary: {
      asOf, currency: "CNY", totalValue: 1286420.35, cash: 102913.63, accounts: 3,
      dayChange: 8412.6, dayChangePercent: 0.66, totalReturn: 186420.35, totalReturnPercent: 16.95, since: "2023-03-01",
      annualizedReturnPercent: 9.8, benchmarkAnnualizedPercent: 4.1,
    },
    nav: {
      asOf, dates,
      portfolio: { name: n("My portfolio", "我的组合"), values: own },
      benchmark: { name: n("Sample index", "示例指数"), values: bench },
    },
    allocation: {
      asOf,
      groupings: [
        {
          name: n("Asset class", "类别"),
          slices: [
            { label: n("Stocks", "股票"), percent: 52, targetPercent: 45 },
            { label: n("Bonds", "债券"), percent: 23, targetPercent: 30 },
            { label: n("Funds", "基金"), percent: 12, targetPercent: 12 },
            { label: n("Cash", "现金"), percent: 8, targetPercent: 8 },
            { label: n("Gold", "黄金"), percent: 5, targetPercent: 5 },
          ],
        },
        {
          name: n("Sector", "行业"),
          slices: [
            { label: n("Technology", "科技"), percent: 31 },
            { label: n("Financials", "金融"), percent: 22 },
            { label: n("Consumer", "消费"), percent: 18 },
            { label: n("Other", "其他"), percent: 29 },
          ],
        },
      ],
    },
    holdings: {
      asOf, currency: "CNY", totalCount: 14, trendDays: 7,
      holdings: [
        { name: n("Yunfan Tech", "云帆科技"), symbol: "DEMO.HK", weightPercent: 18.6, marketValue: 239274.18, dayChangePercent: 2.35, gain: 41820.55, gainPercent: 21.18, trend: [10, 10.2, 10.5, 10.9, 11.4, 11.4, 11.5] },
        { name: n("Steady Bond Fund", "示例稳健债基"), symbol: "000001.OF", weightPercent: 15.2, marketValue: 195535.89, dayChangePercent: 0.04, gain: 6120.3, gainPercent: 3.23, trend: [1.2, 1.19, 1.18, 1.178, 1.2, 1.198, 1.17] },
        { name: n("Starbridge Net", "星桥网络"), symbol: "DEMO2.HK", weightPercent: 11.9, marketValue: 153084.02, dayChangePercent: 1.12, gain: 18264.1, gainPercent: 13.54, trend: [5, 5.2, 5.3, 5.45, 5.6, 5.6, 5.55] },
        { name: n("Sample Govt 2030", "示例国债 2030"), symbol: "DEMO-B", weightPercent: 7.8, marketValue: 100340.79, dayChangePercent: 0.01, gain: 2310, gainPercent: 2.36, trend: [100.4, 100.1, 100.3, 100.4, 100.3, 100.3, 100.35] },
        { name: n("Yuanhang Auto", "远航汽车"), symbol: "DEMO6.HK", weightPercent: 6.4, marketValue: 82330.9, dayChangePercent: -3.18, gain: -11284.66, gainPercent: -12.05, trend: [30, 29.6, 29.4, 29.1, 28.7, 28.3, 27.9] },
        { name: n("Sample Gold ETF", "示例黄金 ETF"), symbol: "DEMO-G", weightPercent: 5, marketValue: 64321.02, dayChangePercent: 0.52, gain: 5902.12, gainPercent: 10.1, trend: [4.4, 4.48, 4.46, 4.38, 4.34, 4.36, 4.42] },
        { name: n("Qingshi Retail", "青石电商"), symbol: "DEMO4.HK", weightPercent: 4.6, marketValue: 59175.34, dayChangePercent: -0.84, gain: -1835.4, gainPercent: -3.01, trend: [8, 7.95, 7.97, 7.9, 7.88, 7.8, 7.77] },
      ],
    },
    contribution: {
      asOf,
      periods: [
        {
          label: n("This month", "本月"), total: 1.51,
          items: [
            { label: n("Yunfan Tech", "云帆科技"), value: 1.24 },
            { label: n("Starbridge Net", "星桥网络"), value: 0.58 },
            { label: n("Sample Gold ETF", "示例黄金 ETF"), value: 0.31 },
            { label: n("Steady Bond Fund", "示例稳健债基"), value: 0.22 },
            { label: n("Sample Govt 2030", "示例国债 2030"), value: 0.05 },
            { label: n("Qingshi Retail", "青石电商"), value: -0.18 },
            { label: n("Yuanhang Auto", "远航汽车"), value: -0.71 },
          ],
        },
        { label: n("YTD", "今年"), total: 9.2, items: [{ label: n("Yunfan Tech", "云帆科技"), value: 5.1 }, { label: n("Yuanhang Auto", "远航汽车"), value: -1.9 }] },
      ],
    },
    risk: {
      asOf, window: n("Past year", "近 1 年"), volatilityPercent: 14.2, maxDrawdownPercent: -12.4,
      drawdownPeak: "2026-03-11", drawdownTrough: "2026-04-22", sharpe: 0.86, beta: 0.92, top3Percent: 41,
    },
    rebalance: {
      asOf, currency: "CNY", totalValue: 1286420.35,
      rows: [
        { label: n("Stocks", "股票"), currentPercent: 52, targetPercent: 45 },
        { label: n("Bonds", "债券"), currentPercent: 23, targetPercent: 30 },
        { label: n("Funds", "基金"), currentPercent: 12, targetPercent: 12 },
        { label: n("Cash", "现金"), currentPercent: 8, targetPercent: 8 },
        { label: n("Gold", "黄金"), currentPercent: 5, targetPercent: 5 },
      ],
    },
    cashflow: {
      asOf, currency: "CNY", upcomingTotal: 3120, upcomingDays: 30,
      entries: [
        { date: "2026-12-12", name: n("Sample Bank", "示例银行"), kind: "dividend", amount: 1240, status: "announced" },
        { date: "2026-12-20", name: n("Sample Govt 2030", "示例国债 2030"), kind: "interest", amount: 860, status: "announced" },
        { date: "2026-12-28", name: n("Steady Bond Fund", "示例稳健债基"), kind: "distribution", amount: 1020, status: "expected" },
        { date: "2026-11-28", name: n("Yunfan Tech", "云帆科技"), kind: "dividend", amount: 2316.4, status: "received" },
      ],
    },
    yieldCurve: {
      asOf, name: n("Sample government bonds", "示例国债"),
      tenors: [
        { label: n("1M", "1月"), years: 1 / 12 }, { label: n("3M", "3月"), years: 0.25 }, { label: n("1Y", "1年"), years: 1 },
        { label: n("2Y", "2年"), years: 2 }, { label: n("5Y", "5年"), years: 5 }, { label: n("10Y", "10年"), years: 10 },
        { label: n("30Y", "30年"), years: 30 },
      ],
      curves: [
        { label: n("Today", "今天"), yields: [1.32, 1.36, 1.42, 1.48, 1.62, 1.86, 2.13] },
        { label: n("1 month ago", "1 个月前"), yields: [1.41, 1.44, 1.5, 1.56, 1.74, 2.01, 2.28] },
      ],
    },
  };
}
