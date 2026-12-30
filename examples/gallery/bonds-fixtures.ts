import type {
  BondCalculatorSnapshot,
  BondCurveCompareSnapshot,
  BondOfferSnapshot,
  BondPriceYieldSnapshot,
  BondQuoteBookSnapshot,
  BondQuoteSnapshot,
  BondRiskSnapshot,
  BondTermsSnapshot,
  CreditHeatmapSnapshot,
  DealerQuoteSnapshot,
  DefaultBondSnapshot,
  FrozenTableSnapshot,
  LeagueTableSnapshot,
  MarketTickerSnapshot,
  MaturityWallSnapshot,
  NewIssuePricingSnapshot,
  NewIssueSnapshot,
  NewsflashSnapshot,
  PeerRankSnapshot,
  RatingChangesSnapshot,
  RatingDistributionSnapshot,
  StackedBarLineSnapshot,
  UnusualMoveSnapshot,
  YieldTenorScatterSnapshot,
} from "fin-ui";

export interface BondFixtures {
  quote: BondQuoteSnapshot;
  dealerQuotes: DealerQuoteSnapshot;
  riskPanel: BondRiskSnapshot;
  terms: BondTermsSnapshot;
  quoteBook: BondQuoteBookSnapshot;
  calculator: BondCalculatorSnapshot;
  creditHeatmap: CreditHeatmapSnapshot;
  pricingMatrix: NewIssuePricingSnapshot;
  priceYieldIntraday: BondPriceYieldSnapshot;
  priceYieldHistory: BondPriceYieldSnapshot;
  maturityWall: MaturityWallSnapshot;
  stackedBarLine: StackedBarLineSnapshot;
  curveCompare: BondCurveCompareSnapshot;
  yieldTenorScatter: YieldTenorScatterSnapshot;
  frozenTable: FrozenTableSnapshot;
  ratingChanges: RatingChangesSnapshot;
  defaultBonds: DefaultBondSnapshot;
  newIssues: NewIssueSnapshot;
  bondOffers: BondOfferSnapshot;
  leagueTable: LeagueTableSnapshot;
  peerRank: PeerRankSnapshot;
  ratingDistribution: RatingDistributionSnapshot;
  newsflash: NewsflashSnapshot;
  unusualMoves: UnusualMoveSnapshot;
  marketTicker: MarketTickerSnapshot;
}

/** Sample fixed-income and bond data for the gallery across all 24 bond cards, matrices, and charts. */
export function bondFixtures(lang: "en" | "zh"): BondFixtures {
  const n = (en: string, zh: string) => (lang === "en" ? en : zh);
  const asOf = "2026-12-16 15:40";
  const dateOf = "2026-12-16";

  let seed = 29;
  const rand = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  const r2 = (x: number) => Number(x.toFixed(2));
  const r3 = (x: number) => Number(x.toFixed(3));

  // Intraday two-session price & yield series (30 points, inverse price/yield relation).
  const intradayPoints: { label: string; price: number; yieldPercent: number }[] = [];
  let intraPrice = 97.48;
  const intraTimes = [
    "09:00", "09:30", "10:00", "10:30", "11:00", "11:30", "13:00", "13:30",
    "14:00", "14:30", "15:00", "15:30", "16:00", "16:30", "17:00",
    "09:00", "09:30", "10:00", "10:30", "11:00", "11:30", "13:00", "13:30",
    "14:00", "14:30", "15:00", "15:30", "16:00", "16:30", "17:00",
  ];
  for (let i = 0; i < intraTimes.length; i++) {
    const step = (rand() - 0.46) * 0.09;
    intraPrice = r3(intraPrice + step);
    const ytm = r2(5.12 - (intraPrice - 97.48) * 0.44);
    intradayPoints.push({ label: intraTimes[i]!, price: intraPrice, yieldPercent: ytm });
  }
  const avgIntradayPrice = r3(
    intradayPoints.reduce((acc, p) => acc + p.price, 0) / intradayPoints.length,
  );

  // Historical 40-session dual-axis price & yield series.
  const historyPoints: { label: string; price: number; yieldPercent: number }[] = [];
  let histPrice = 96.42;
  const start = new Date("2026-10-22T00:00:00Z");
  let offsetDays = 0;
  while (historyPoints.length < 40) {
    const dt = new Date(start.getTime() + offsetDays * 86_400_000);
    offsetDays++;
    const wd = dt.getUTCDay();
    if (wd === 0 || wd === 6) continue;
    const mm = String(dt.getUTCMonth() + 1).padStart(2, "0");
    const dd = String(dt.getUTCDate()).padStart(2, "0");
    const drift = 0.03 + (rand() - 0.48) * 0.24;
    histPrice = r3(Math.max(95.2, Math.min(99.1, histPrice + drift)));
    const ytm = r2(5.58 - (histPrice - 96.42) * 0.43);
    historyPoints.push({ label: `${mm}-${dd}`, price: histPrice, yieldPercent: ytm });
  }

  return {
    // -------------------------------------------------------------------------
    // Phase 1: Quote header, dealer quotes, risk panel, terms, quote book, calculator
    // -------------------------------------------------------------------------
    quote: {
      asOf,
      name: n("YUNFAN 3.975% 04/11/2029", "云帆 3.975 2029-04-11"),
      isin: "XS0000000001",
      issuer: n("Yunfan Technology Ltd", "云帆科技有限公司"),
      currency: "USD",
      category: n("IG Corporate", "投资级美元债"),
      status: n("Active", "正常交易"),
      rating: "A+",
      price: 97.625,
      ytmPercent: 5.08,
      changePercent: 0.18,
      changeBps: -3.2,
      couponPercent: 3.975,
      maturityDate: "2029-04-11",
      remainingYears: 2.32,
      cleanPrice: 97.625,
      accruedInterest: 0.718,
      modifiedDuration: 2.16,
      gSpreadBps: 84.5,
    },

    dealerQuotes: {
      asOf,
      bondName: n("YUNFAN 3.975% 04/11/2029", "云帆 3.975 2029-04-11"),
      isin: "XS0000000001",
      sources: [
        {
          source: n("Composite price", "综合估值"),
          bid: { price: 97.52, yieldPercent: 5.13, changeBps: -2.8 },
          mid: { price: 97.625, yieldPercent: 5.08, changeBps: -3.2 },
          ask: { price: 97.73, yieldPercent: 5.03, changeBps: -3.5 },
        },
        {
          source: n("CBBT Broker Composite", "中资美元债经纪商均值"),
          bid: { price: 97.50, yieldPercent: 5.14, changeBps: -2.5 },
          mid: { price: 97.61, yieldPercent: 5.09, changeBps: -3.0 },
          ask: { price: 97.72, yieldPercent: 5.04, changeBps: -3.4 },
        },
        {
          source: n("Dealer Epsilon Asia", "示例投行戊亚洲交易台"),
          bid: { price: 97.55, yieldPercent: 5.11, changeBps: -3.1 },
          mid: { price: 97.64, yieldPercent: 5.07, changeBps: -3.4 },
          ask: { price: 97.74, yieldPercent: 5.02, changeBps: -3.8 },
        },
        {
          source: n("Dealer Gamma FI", "示例银行丙做市"),
          bid: { price: 97.49, yieldPercent: 5.14, changeBps: 1.2 },
          mid: { price: 97.605, yieldPercent: 5.09, changeBps: 0.0 },
          ask: { price: 97.72, yieldPercent: 5.04 },
        },
      ],
    },

    riskPanel: {
      asOf,
      bondName: n("YUNFAN 3.975% 04/11/2029", "云帆 3.975 2029-04-11"),
      rows: [
        { label: n("Yield to Maturity", "到期收益率 (YTM)"), bid: 5.13, mid: 5.08, ask: 5.03, unit: "%" },
        { label: n("Yield to Worst", "最差收益率 (YTW)"), bid: 5.13, mid: 5.08, ask: 5.03, unit: "%" },
        { label: n("G-Spread", "国债利差 (G-Spread)"), bid: 89.2, mid: 84.5, ask: 79.8, unit: "bp" },
        { label: n("Z-Spread", "零波动利差 (Z-Spread)"), bid: 82.4, mid: 77.6, ask: 72.9, unit: "bp" },
        { label: n("1D Spread Change", "日内利差变动"), bid: -2.8, mid: -3.2, ask: -3.5, unit: "bp", colored: true },
        { label: n("Modified Duration", "修正久期"), bid: 2.17, mid: 2.16, ask: 2.15 },
        { label: n("Convexity", "凸性"), bid: 5.86, mid: 5.84, ask: 5.81 },
        { label: n("DV01 (per 100)", "基点价值 (DV01)"), bid: 0.0213, mid: 0.0212, ask: 0.0211, unit: "USD" },
      ],
    },

    terms: {
      asOf: dateOf,
      bondName: n("YUNFAN 3.975% 04/11/2029", "云帆 3.975 2029-04-11"),
      sections: [
        {
          title: n("Issuance", "发行要素"),
          items: [
            { label: n("ISIN", "ISIN 编码"), value: "XS0000000001" },
            { label: n("Issue Size", "发行规模"), value: n("USD 3,000,000,000", "30 亿美元") },
            { label: n("Issue Date", "发行日期"), value: "2019-04-11" },
            { label: n("Maturity Date", "到期日期"), value: "2029-04-11" },
            { label: n("Issue Price", "发行价格"), value: "99.782" },
            { label: n("Listing", "上市交易所"), value: n("HKEX", "香港交易所") },
          ],
        },
        {
          title: n("Coupon & Structure", "票息与结构"),
          items: [
            { label: n("Coupon Rate", "票面利率"), value: "3.975%" },
            { label: n("Coupon Type", "利率类型"), value: n("Fixed · Semi-annual", "固定利率 · 半年付息") },
            { label: n("Day Count", "计息基准"), value: "30/360" },
            { label: n("Seniority", "受偿顺序"), value: n("Senior Unsecured", "高级无抵押") },
            { label: n("Call Option", "赎回条款"), value: n("Make-whole @ T+25bp", "提前赎回 (T+25bp)") },
            { label: n("Min. Denomination", "最小交易面额"), value: "USD 200,000 × 1,000" },
          ],
        },
        {
          title: n("Credit & Covenants", "信用与条款"),
          items: [
            { label: n("Agency A / B / C", "机构 A / B / C"), value: "A+ / A1 / A+" },
            { label: n("Governing Law", "适用法律"), value: n("New York Law", "纽约法") },
            { label: n("Format", "发行规则"), value: "144A / Reg S" },
            { label: n("Change of Control", "控制权变更"), value: n("Put @ 101%", "101% 回售权") },
            { label: n("Keepwell / Guarantee", "维好 / 担保"), value: n("Direct Issuer", "母公司直接发行") },
          ],
        },
      ],
    },

    quoteBook: {
      asOf,
      bondName: n("YUNFAN 3.975% 04/11/2029", "云帆 3.975 2029-04-11"),
      issuer: n("Yunfan Technology", "云帆科技"),
      isin: "XS0000000001",
      currency: "USD",
      rating: "A+",
      remainingTerm: n("2.32Y", "2.32年"),
      quantityUnit: n("K", "千美元"),
      previewRows: 2,
      bids: [
        { offerer: n("Dealer Epsilon", "示例投行戊"), price: 97.56, quantity: 3000, yieldPercent: 5.11 },
        { offerer: n("Dealer Iota", "示例投行壬"), price: 97.54, quantity: 2000, yieldPercent: 5.12 },
        { offerer: n("Dealer Gamma", "示例银行丙"), price: 97.51, quantity: 5000, yieldPercent: 5.13 },
        { offerer: n("Dealer Beta", "示例证券乙"), price: 97.48, quantity: 1500, yieldPercent: 5.15 },
      ],
      asks: [
        { offerer: n("Dealer Eta", "示例投行庚"), price: 97.70, quantity: 2500, yieldPercent: 5.04 },
        { offerer: n("Dealer Theta", "示例投行辛"), price: 97.72, quantity: 4000, yieldPercent: 5.03 },
        { offerer: n("Dealer Kappa", "示例投行癸"), price: 97.75, quantity: 2000, yieldPercent: 5.02 },
        { offerer: n("Dealer Delta", "示例证券丁"), price: 97.79, quantity: 1000, yieldPercent: 5.00 },
      ],
    },

    calculator: {
      bondName: n("YUNFAN 3.975% 04/11/2029", "云帆 3.975 2029-04-11"),
      isin: "XS0000000001",
      currency: "USD",
      couponPercent: 3.975,
      maturityDate: "2029-04-11",
      settlementDate: dateOf,
      defaultFaceValue: 200_000,
      defaultPrice: 97.625,
      defaultYieldPercent: 5.08,
      dayCount: "thirty360" as const,
      compounding: "semiAnnual" as const,
    },

    // -------------------------------------------------------------------------
    // Phase 2: Matrices and Charts
    // -------------------------------------------------------------------------
    creditHeatmap: {
      asOf: dateOf,
      category: n("Asia USD Credit · 5D Spread Change", "亚洲美元债 · 5日信用利差变动"),
      thresholdBps: 5,
      ratings: ["AAA", "AA", "A", "BBB", "BB", "B"],
      tenors: ["1Y", "3Y", "5Y", "7Y", "10Y"],
      cells: [
        // Row 0: AAA
        { row: 0, col: 0, bps: -1.2, count: 14 },
        { row: 0, col: 1, bps: -2.4, count: 22 },
        { row: 0, col: 2, bps: -3.1, count: 31 },
        { row: 0, col: 3, bps: -1.8, count: 18 },
        { row: 0, col: 4, bps: -5.4, count: 26 },
        // Row 1: AA
        { row: 1, col: 0, bps: -0.4, count: 19 },
        { row: 1, col: 1, bps: -2.1, count: 38 },
        { row: 1, col: 2, bps: -5.8, count: 44 },
        { row: 1, col: 3, bps: -3.2, count: 27 },
        { row: 1, col: 4, bps: -2.9, count: 21 },
        // Row 2: A
        { row: 2, col: 0, bps: 0.2, count: 42 },
        { row: 2, col: 1, bps: -1.6, count: 68 },
        { row: 2, col: 2, bps: -4.1, count: 84 },
        { row: 2, col: 3, bps: -2.3, count: 49 },
        { row: 2, col: 4, bps: 1.5, count: 35 },
        // Row 3: BBB
        { row: 3, col: 0, bps: 0.8, count: 56 },
        { row: 3, col: 1, bps: 2.2, count: 92 },
        { row: 3, col: 2, bps: 3.4, count: 105 },
        { row: 3, col: 3, bps: 4.1, count: 61 },
        { row: 3, col: 4, bps: 6.2, count: 33 },
        // Row 4: BB
        { row: 4, col: 0, bps: 2.6, count: 29 },
        { row: 4, col: 1, bps: 4.8, count: 47 },
        { row: 4, col: 2, bps: 7.5, count: 38 },
        { row: 4, col: 3, bps: 9.2, count: 15 },
        { row: 4, col: 4, bps: 5.9, count: 8 },
        // Row 5: B (10Y unpopulated)
        { row: 5, col: 0, bps: 5.5, count: 18 },
        { row: 5, col: 1, bps: 11.4, count: 24 },
        { row: 5, col: 2, bps: 14.8, count: 12 },
        { row: 5, col: 3, bps: 8.6, count: 4 },
        { row: 5, col: 4, count: 0 },
      ],
    },

    pricingMatrix: {
      asOf: dateOf,
      category: n("China Offshore USD Primary & Secondary", "中资离岸美元债一二级定价矩阵"),
      ratings: ["AA", "A", "BBB", "BB", "NR"],
      tenors: ["<1Y", "1-3Y", "3-5Y", "5-10Y"],
      cells: [
        { row: 0, col: 0, midYtm: 4.55, issueYield: 4.62, coupon: 4.40, count: 12 },
        { row: 0, col: 1, midYtm: 4.72, issueYield: 4.80, coupon: 4.65, count: 24 },
        { row: 0, col: 2, midYtm: 4.91, issueYield: 4.98, coupon: 4.85, count: 19 },
        { row: 0, col: 3, midYtm: 5.14, issueYield: 5.20, coupon: 5.05, count: 15 },

        { row: 1, col: 0, midYtm: 4.78, issueYield: 4.86, coupon: 4.60, count: 28 },
        { row: 1, col: 1, midYtm: 5.02, issueYield: 5.12, coupon: 4.90, count: 64 },
        { row: 1, col: 2, midYtm: 5.28, issueYield: 5.38, coupon: 5.15, count: 51 },
        { row: 1, col: 3, midYtm: 5.56, issueYield: 5.65, coupon: 5.40, count: 32 },

        { row: 2, col: 0, midYtm: 5.24, issueYield: 5.35, coupon: 5.10, count: 45 },
        { row: 2, col: 1, midYtm: 5.68, issueYield: 5.82, coupon: 5.55, count: 88 },
        { row: 2, col: 2, midYtm: 6.04, issueYield: 6.18, coupon: 5.90, count: 62 },
        { row: 2, col: 3, midYtm: 6.39, issueYield: 6.52, coupon: 6.20, count: 27 },

        { row: 3, col: 0, midYtm: 7.45, issueYield: 7.75, coupon: 7.25, count: 16 },
        { row: 3, col: 1, midYtm: 8.32, issueYield: 8.65, coupon: 8.00, count: 31 },
        { row: 3, col: 2, midYtm: 8.95, issueYield: 9.25, coupon: 8.50, count: 14 },
        { row: 3, col: 3, count: 0 },

        { row: 4, col: 0, midYtm: 6.12, issueYield: 6.30, coupon: 5.95, count: 34 },
        { row: 4, col: 1, midYtm: 6.75, issueYield: 6.95, coupon: 6.60, count: 59 },
        { row: 4, col: 2, midYtm: 7.18, issueYield: 7.40, coupon: 7.00, count: 22 },
        { row: 4, col: 3, midYtm: 7.62, issueYield: 7.80, coupon: 7.35, count: 6 },
      ],
    },

    priceYieldIntraday: {
      asOf,
      bondName: n("YUNFAN 3.975% 04/11/2029", "云帆 3.975 2029-04-11"),
      currency: "USD",
      intraday: true,
      avgPrice: avgIntradayPrice,
      prevClose: 97.45,
      points: intradayPoints,
      dayMarkers: [15],
    },

    priceYieldHistory: {
      asOf: dateOf,
      bondName: n("YUNFAN 3.975% 04/11/2029", "云帆 3.975 2029-04-11"),
      currency: "USD",
      intraday: false,
      points: historyPoints,
    },

    maturityWall: {
      asOf: dateOf,
      currency: "USD",
      unitLabel: n("bn", "亿美元"),
      buckets: [
        { label: "2027 H1", volume: 18.4, bondCount: 42 },
        { label: "2027 H2", volume: 24.6, bondCount: 55 },
        { label: "2028 H1", volume: 31.2, bondCount: 68 },
        { label: "2028 H2", volume: 38.9, bondCount: 81 },
        { label: "2029 H1", volume: 29.5, bondCount: 63 },
        { label: "2029 H2", volume: 22.1, bondCount: 49 },
        { label: "2030", volume: 34.8, bondCount: 72 },
        { label: "2031+", volume: 46.2, bondCount: 94 },
      ],
    },

    stackedBarLine: {
      asOf: dateOf,
      barUnit: n("USD bn", "亿美元"),
      lineLabel: n("Avg. Issue Yield", "平均发行收益率"),
      lineUnit: "%",
      periods: ["25Q3", "25Q4", "26Q1", "26Q2", "26Q3", "26Q4"],
      stacks: [
        { label: n("IG Corporate", "投资级产业债"), values: [14.2, 16.8, 19.5, 17.4, 21.6, 18.9] },
        { label: n("Financials", "金融债"), values: [11.5, 13.1, 15.8, 14.2, 16.4, 15.1] },
        { label: n("LGFV", "城投离岸债"), values: [8.4, 7.6, 9.2, 10.5, 8.8, 9.4] },
      ],
      lineValues: [5.48, 5.36, 5.21, 5.14, 4.98, 5.06],
    },

    curveCompare: {
      asOf: dateOf,
      xLabel: n("Tenor", "期限"),
      yLabel: n("Yield to Maturity", "到期收益率"),
      yUnit: "%",
      curves: [
        {
          label: n("Yunfan Tech USD Curve", "云帆美元债曲线"),
          points: [
            { x: 1, xLabel: "1Y", y: 4.82 },
            { x: 2, xLabel: "2Y", y: 5.01 },
            { x: 3, xLabel: "3Y", y: 5.14 },
            { x: 5, xLabel: "5Y", y: 5.32 },
            { x: 7, xLabel: "7Y", y: 5.51 },
            { x: 10, xLabel: "10Y", y: 5.74 },
          ],
        },
        {
          label: n("Asia IG Tech Sector", "亚洲投资级科技板块"),
          points: [
            { x: 1, xLabel: "1Y", y: 4.96 },
            { x: 2, xLabel: "2Y", y: 5.18 },
            { x: 3, xLabel: "3Y", y: 5.31 },
            { x: 5, xLabel: "5Y", y: 5.52 },
            { x: 7, xLabel: "7Y", y: 5.73 },
            { x: 10, xLabel: "10Y", y: 5.96 },
          ],
        },
        {
          label: n("China Sovereign USD", "中国主权美元债"),
          points: [
            { x: 1, xLabel: "1Y", y: 4.38 },
            { x: 2, xLabel: "2Y", y: 4.46 },
            { x: 3, xLabel: "3Y", y: 4.54 },
            { x: 5, xLabel: "5Y", y: 4.68 },
            { x: 7, xLabel: "7Y", y: 4.82 },
            { x: 10, xLabel: "10Y", y: 4.97 },
          ],
        },
        {
          label: n("US Treasury", "美国国债基准"),
          points: [
            { x: 1, xLabel: "1Y", y: 4.18 },
            { x: 2, xLabel: "2Y", y: 4.22 },
            { x: 3, xLabel: "3Y", y: 4.26 },
            { x: 5, xLabel: "5Y", y: 4.34 },
            { x: 7, xLabel: "7Y", y: 4.44 },
            { x: 10, xLabel: "10Y", y: 4.56 },
          ],
        },
      ],
    },

    yieldTenorScatter: {
      asOf: dateOf,
      xLabel: n("Remaining Tenor (Y)", "剩余期限（年）"),
      yLabel: n("YTM (%)", "到期收益率 (%)"),
      points: [
        { label: "YUNFAN 28", issuer: n("Yunfan Tech", "云帆"), category: n("Tech IG", "科技投资级"), tenorYears: 1.4, yieldPercent: 4.92, price: 98.42, rating: "A+" },
        { label: "YUNFAN 29", issuer: n("Yunfan Tech", "云帆"), category: n("Tech IG", "科技投资级"), tenorYears: 2.3, yieldPercent: 5.08, price: 97.625, rating: "A+" },
        { label: "QNGSHI 27", issuer: n("Qingshi Commerce", "青石电商"), category: n("Tech IG", "科技投资级"), tenorYears: 1.0, yieldPercent: 4.86, price: 98.58, rating: "A+" },
        { label: "QNGSHI 31", issuer: n("Qingshi Commerce", "青石电商"), category: n("Tech IG", "科技投资级"), tenorYears: 4.2, yieldPercent: 5.38, price: 92.14, rating: "A+" },
        { label: "BEICHN 30", issuer: n("Beichen Cloud", "北辰云"), category: n("Tech IG", "科技投资级"), tenorYears: 3.4, yieldPercent: 5.45, price: 94.08, rating: "A-" },
        { label: "HAILUO 29", issuer: n("Hailuo Local", "海螺生活"), category: n("Tech IG", "科技投资级"), tenorYears: 2.8, yieldPercent: 5.62, price: 97.35, rating: "BBB+" },

        { label: "GAMMA 28", issuer: n("Dealer Gamma", "示例银行丙"), category: n("Bank Senior", "银行高级债"), tenorYears: 1.9, yieldPercent: 5.15, price: 100.45, rating: "A-" },
        { label: "GAMMA 33", issuer: n("Dealer Gamma", "示例银行丙"), category: n("Bank Senior", "银行高级债"), tenorYears: 6.7, yieldPercent: 5.84, price: 97.92, rating: "A-" },
        { label: "BETA 29", issuer: n("Dealer Beta", "示例银行乙"), category: n("Bank Senior", "银行高级债"), tenorYears: 2.6, yieldPercent: 4.95, price: 99.18, rating: "A" },
        { label: "LAMBDA 31", issuer: n("Dealer Lambda", "示例银行寅"), category: n("Bank Senior", "银行高级债"), tenorYears: 4.8, yieldPercent: 5.21, price: 98.04, rating: "A" },
        { label: "ZETA 30", issuer: n("Dealer Zeta", "示例银行己"), category: n("Bank Senior", "银行高级债"), tenorYears: 3.6, yieldPercent: 5.58, price: 99.65, rating: "BBB+" },

        { label: "EXPETR 29", issuer: n("Example Petro", "示例石化"), category: n("SOE / LGFV", "央企 / 城投"), tenorYears: 2.7, yieldPercent: 4.88, price: 97.10, rating: "A+" },
        { label: "EXOIL 31", issuer: n("Example Oil", "示例海油"), category: n("SOE / LGFV", "央企 / 城投"), tenorYears: 4.5, yieldPercent: 5.09, price: 96.45, rating: "A+" },
        { label: "EXGRID 33", issuer: n("Example Grid", "示例电网"), category: n("SOE / LGFV", "央企 / 城投"), tenorYears: 6.9, yieldPercent: 5.28, price: 95.30, rating: "A+" },
        { label: "DGPORT 28", issuer: n("Donggang Port", "东港集团"), category: n("SOE / LGFV", "央企 / 城投"), tenorYears: 1.8, yieldPercent: 5.34, price: 98.80, rating: "A" },
        { label: "SCLGFV 29", issuer: n("Shancheng Urban", "山城城投"), category: n("SOE / LGFV", "央企 / 城投"), tenorYears: 2.5, yieldPercent: 6.18, price: 97.90, rating: "BBB" },
      ],
    },

    // -------------------------------------------------------------------------
    // Phase 3: Frozen quote table, rating changes, credit events, rankings, feeds
    // -------------------------------------------------------------------------
    frozenTable: {
      leftHeader: n("Bond", "债券简称"),
      leftWidth: 164,
      columns: [
        { key: "price", label: n("Mid Price", "中间净价"), width: 92, sortable: true },
        { key: "ytm", label: n("YTM", "到期收益率"), width: 88, sortable: true },
        { key: "chgBps", label: n("Chg (bp)", "涨跌(bp)"), width: 90, sortable: true },
        { key: "gSpread", label: n("G-Spread", "国债利差"), width: 96, sortable: true },
        { key: "dur", label: n("Mod. Dur", "修正久期"), width: 84, sortable: true },
        { key: "coupon", label: n("Coupon", "票面利率"), width: 84, sortable: false },
      ],
      rows: [
        {
          title: "YUNFAN 3.975 29",
          subtitle: "XS0000000001",
          badge: "A+",
          highlighted: true,
          cells: [
            { text: "97.625", sortValue: 97.625, tone: "accent" as const },
            { text: "5.08%", sortValue: 5.08, note: n("Bid 5.13%", "买 5.13%") },
            { text: "−3.2 bp", sortValue: -3.2, tone: "down" as const },
            { text: "84.5 bp", sortValue: 84.5 },
            { text: "2.16", sortValue: 2.16 },
            { text: "3.975%", sortValue: 3.975, tone: "muted" as const },
          ],
        },
        {
          title: "QNGSHI 3.400 27",
          subtitle: "XS0000000002",
          badge: "A+",
          cells: [
            { text: "98.580", sortValue: 98.58 },
            { text: "4.86%", sortValue: 4.86, note: n("Bid 4.90%", "买 4.90%") },
            { text: "−1.8 bp", sortValue: -1.8, tone: "down" as const },
            { text: "64.0 bp", sortValue: 64.0 },
            { text: "0.94", sortValue: 0.94 },
            { text: "3.400%", sortValue: 3.4, tone: "muted" as const },
          ],
        },
        {
          title: "SOVRGN 4.000 30",
          subtitle: "XS0000000003",
          badge: "A+",
          cells: [
            { text: "97.940", sortValue: 97.94 },
            { text: "4.59%", sortValue: 4.59, note: n("Sovereign", "主权债") },
            { text: "−2.1 bp", sortValue: -2.1, tone: "down" as const },
            { text: "25.0 bp", sortValue: 25.0 },
            { text: "3.58", sortValue: 3.58 },
            { text: "4.000%", sortValue: 4.0, tone: "muted" as const },
          ],
        },
        {
          title: "GAMMA 5.402 33",
          subtitle: "XS0000000004",
          badge: "A-",
          cells: [
            { text: "97.920", sortValue: 97.92 },
            { text: "5.84%", sortValue: 5.84, note: n("Callable 32", "32年可赎回") },
            { text: "+2.4 bp", sortValue: 2.4, tone: "up" as const },
            { text: "139.5 bp", sortValue: 139.5 },
            { text: "5.41", sortValue: 5.41 },
            { text: "5.402%", sortValue: 5.402, tone: "muted" as const },
          ],
        },
        {
          title: "HAILUO 4.625 29",
          subtitle: "XS0000728141",
          badge: "BBB+",
          cells: [
            { text: "97.350", sortValue: 97.35 },
            { text: "5.62%", sortValue: 5.62, note: n("Bid 5.69%", "买 5.69%") },
            { text: "+4.6 bp", sortValue: 4.6, tone: "up" as const },
            { text: "136.0 bp", sortValue: 136.0 },
            { text: "2.55", sortValue: 2.55 },
            { text: "4.625%", sortValue: 4.625, tone: "muted" as const },
          ],
        },
        {
          title: "CHGQIA 3.975 27",
          subtitle: "XS0000193586",
          badge: "BB-",
          cells: [
            { text: "68.250", sortValue: 68.25, tone: "down" as const },
            { text: "", tone: "muted" as const },
            { text: "+38.0 bp", sortValue: 38.0, tone: "up" as const },
            { text: "", tone: "muted" as const },
            { text: "0.82", sortValue: 0.82 },
            { text: "3.975%", sortValue: 3.975, tone: "muted" as const },
          ],
        },
      ],
    },

    ratingChanges: {
      asOf: dateOf,
      rows: [
        {
          issuer: n("Hailuo Local", "海螺生活"),
          sector: n("Internet", "互联网"),
          direction: "upgrade" as const,
          actionLabel: n("Upgrade", "上调评级"),
          currentRating: "A-",
          previousRating: "BBB+",
          agency: n("Agency A", "机构 A"),
          date: "2026-12-15",
          reportTitle: n("Stronger free cash flow and lower leverage", "自由现金流改善与杠杆下行"),
        },
        {
          issuer: n("Changqiao Property Ltd", "长桥地产"),
          sector: n("Real Estate", "房地产"),
          direction: "downgrade" as const,
          actionLabel: n("Downgrade", "下调评级"),
          currentRating: "B+",
          previousRating: "BB-",
          agency: n("Agency C", "机构 C"),
          date: "2026-12-14",
          reportTitle: n("Contracted sales pressure ahead of 2027 maturities", "销售承压及2027年集中到期压力"),
        },
        {
          issuer: n("Linjiang District LGFV", "临江新区产投"),
          sector: n("LGFV", "城投平台"),
          direction: "watch" as const,
          actionLabel: n("Watch Neg", "负面观察"),
          currentRating: "BBB",
          previousRating: "BBB",
          agency: n("Agency B", "机构 B"),
          date: "2026-12-12",
          reportTitle: n("Reviewing refinancing structure of offshore debt", "评估离岸债务再融资安排"),
        },
        {
          issuer: n("Yunfan Technology Ltd", "云帆科技"),
          sector: n("Internet", "互联网"),
          direction: "affirm" as const,
          actionLabel: n("Affirm", "维持评级"),
          currentRating: "A+",
          previousRating: "A+",
          agency: n("Agency A", "机构 A"),
          date: "2026-12-10",
          reportTitle: n("Stable outlook backed by net cash position", "净现金头寸支撑稳定展望"),
        },
        {
          issuer: n("Anlan Insurance Ltd", "安澜保险"),
          sector: n("Insurance", "保险"),
          direction: "upgrade" as const,
          actionLabel: n("Outlook Pos", "展望正面"),
          currentRating: "AA-",
          previousRating: "A+",
          agency: n("Agency C", "机构 C"),
          date: "2026-12-08",
          reportTitle: n("Resilient new business value across ASEAN & HK", "东盟及香港新业务价值稳健增长"),
        },
        {
          issuer: n("Xinhe Development", "新禾发展"),
          sector: n("Property HK", "香港地产"),
          direction: "watch" as const,
          actionLabel: n("Watch Dev", "列入观察"),
          currentRating: "BB+",
          previousRating: "BB+",
          agency: n("Agency D", "机构 D"),
          date: "2026-12-06",
          reportTitle: n("Monitoring asset disposal progress and perpetual calls", "关注资产处置与永续债赎回进展"),
        },
      ],
    },

    defaultBonds: {
      asOf: dateOf,
      items: [
        {
          bondName: "LUYUAN 6.500% 04/08/2026",
          isin: "XS0000059142",
          issuer: n("Luyuan Homes", "绿原置业"),
          bondType: n("Offshore Senior USD", "离岸高级美元债"),
          industry: n("Real Estate", "房地产"),
          defaultType: n("Missed Principal & Coupon", "本息实质违约"),
          firstDefaultDate: "2023-10-18",
          amount: 500_000_000,
          currency: "USD",
          latestProgress: n(
            "Scheme of arrangement sanctioned; mandatory convertible bond election window closes 2026-12-30.",
            "境外债重组方案已获法院批准，强制可转债选项申报将于2026-12-30截止。",
          ),
        },
        {
          bondName: "SHNHAI 5.200% 01/16/2027",
          isin: "XS0000210879",
          issuer: n("Shanhai Estates", "山海地产"),
          bondType: n("Offshore Senior USD", "离岸高级美元债"),
          industry: n("Real Estate", "房地产"),
          defaultType: n("Cross-Default", "交叉违约"),
          firstDefaultDate: "2022-07-03",
          amount: 872_000_000,
          currency: "USD",
          latestProgress: n(
            "Long-stop date extended to Q1 2027 pending onshore project cash-sweep approvals.",
            "最后截止日延至2027年一季度，待境内项目资金归集审批落地。",
          ),
        },
        {
          bondName: "CHENXG 7.000% 07/09/2025",
          isin: "XS0000954060",
          issuer: n("Chenxing Land", "辰星置地"),
          bondType: n("Offshore Senior USD", "离岸高级美元债"),
          industry: n("Real Estate", "房地产"),
          defaultType: n("Distressed Exchange", "展期置换违约"),
          firstDefaultDate: "2022-05-12",
          amount: 600_000_000,
          currency: "USD",
          latestProgress: n(
            "Second-round holistic debt-to-equity restructuring approved by 84% of voting creditors.",
            "二次整体债转股方案获84%投票债权人赞成通过。",
          ),
        },
      ],
    },

    newIssues: {
      asOf: dateOf,
      items: [
        {
          issuer: n("Sample City Government", "示例市政府"),
          bondName: n("SMPGB 4.35% 5Y Green USD", "示例市 4.35% 5年期绿色美元债"),
          status: n("Pricing", "定价中"),
          rating: "AA+",
          tenor: "5Y",
          scale: "1.5B",
          currency: "USD",
          coupon: "IPT T+38bp",
          pricingDate: "2026-12-16",
          underwriters: ["Dealer Gamma", "Dealer Epsilon", "Dealer Beta", "Dealer Iota"],
        },
        {
          issuer: n("Example Bank HK", "示例银行香港分行"),
          bondName: n("EXBNK 3Y FRN SOFR+58bp", "示例银行 3年期浮息美元债"),
          status: n("Bookbuilding", "建簿发行中"),
          rating: "A",
          tenor: "3Y",
          scale: "800M",
          currency: "USD",
          coupon: "SOFR+58bp",
          pricingDate: "2026-12-16",
          underwriters: ["Example Intl", "Dealer Zeta", "Dealer Delta"],
        },
        {
          issuer: n("Binhai Metro Group", "滨海地铁集团"),
          bondName: n("BNMTR 2.65% 3Y Dim Sum CNH", "滨海地铁 2.65% 3年期点心债"),
          status: n("Priced", "已定价"),
          rating: "A+",
          tenor: "3Y",
          scale: "3.0B",
          currency: "CNH",
          coupon: "2.65%",
          pricingDate: "2026-12-15",
          underwriters: ["Dealer Nu", "Dealer Gamma", "Dealer Lambda"],
        },
        {
          issuer: n("Taihu Industry Development", "太湖产业发展集团"),
          bondName: n("THID 5.45% 3Y Sustainability USD", "太湖产发 5.45% 3年期可持续美元债"),
          status: n("Upcoming", "待发行"),
          rating: "BBB+",
          tenor: "3Y",
          scale: "400M",
          currency: "USD",
          coupon: "FPG 5.45%",
          pricingDate: "2026-12-18",
          underwriters: ["Dealer Alpha", "Dealer Xi", "Dealer Mu"],
        },
      ],
    },

    bondOffers: {
      asOf: dateOf,
      items: [
        {
          issuer: n("Harbour Lighthouse Holdings", "港湾灯塔控股"),
          bondName: "HBLH 3.250% 09/29/2027",
          category: n("Tender Offer", "现金要约回购"),
          offerPrice: 99.15,
          midPrice: 98.42,
          industry: n("Conglomerate", "综合企业"),
          startDate: "2026-12-09",
          endDate: "2026-12-23",
          status: n("Active", "进行中"),
        },
        {
          issuer: n("Xinhe Land", "新禾地产"),
          bondName: "XINHE 4.750% 01/23/2027",
          category: n("Exchange Offer", "交换要约"),
          offerPrice: 94.50,
          midPrice: 95.85,
          industry: n("Real Estate", "房地产"),
          startDate: "2026-12-11",
          endDate: "2026-12-28",
          status: n("Extended", "已延期"),
        },
        {
          issuer: n("Lanhai Devices Ltd", "蓝海设备"),
          bondName: "LANHAI 5.875% 04/24/2028",
          category: n("Consent Solicitation", "同意征求"),
          offerPrice: 100.85,
          midPrice: 100.50,
          industry: n("Technology", "科技硬件"),
          startDate: "2026-12-02",
          endDate: "2026-12-15",
          status: n("Completed", "已完成"),
        },
      ],
    },

    leagueTable: {
      asOf: dateOf,
      periodLabel: n("2026 YTD · China Offshore G3 & CNH Bookrunners", "2026年初至今 · 中资离岸债承销商排行"),
      scoreLabel: n("Share (%)", "份额(%)"),
      volumeUnit: "USD",
      rows: [
        { rank: 1, name: n("Dealer Alpha", "示例证券甲"), score: 11.42, dealCount: 168, volume: 18_450_000_000 },
        { rank: 2, name: n("Dealer Beta", "示例银行乙"), score: 10.18, dealCount: 154, volume: 16_420_000_000 },
        { rank: 3, name: n("Dealer Gamma", "示例银行丙"), score: 9.65, dealCount: 132, volume: 15_580_000_000 },
        { rank: 4, name: n("Dealer Delta", "示例证券丁"), score: 8.24, dealCount: 119, volume: 13_310_000_000 },
        { rank: 5, name: n("Dealer Epsilon", "示例投行戊"), score: 7.51, dealCount: 96, volume: 12_120_000_000 },
        { rank: 6, name: n("Dealer Zeta", "示例银行己"), score: 6.88, dealCount: 108, volume: 11_100_000_000 },
      ],
    },

    peerRank: {
      asOf: dateOf,
      sections: [
        {
          title: n("YTM (%)", "到期收益率 (%)"),
          subtitle: n("Asia A-rated Tech USD 2–4Y Peers", "亚洲 A 评级科技美元债 2–4年期同业对比"),
          unit: "%",
          ascending: false,
          items: [
            { name: "HAILUO 4.625 29", subLabel: "BBB+ · 2.8Y", value: 5.62, secondary: "97.350", isCurrent: false },
            { name: "BEICHN 3.425 30", subLabel: "A- · 3.4Y", value: 5.45, secondary: "94.080", isCurrent: false },
            { name: "STARBR 3.375 30", subLabel: "A- · 3.1Y", value: 5.29, secondary: "94.620", isCurrent: false },
            { name: "YUNFAN 3.975 29", subLabel: "A+ · 2.3Y", value: 5.08, secondary: "97.625", isCurrent: true },
            { name: "QNGSHI 3.400 27", subLabel: "A+ · 1.0Y", value: 4.86, secondary: "98.580", isCurrent: false },
          ],
        },
        {
          title: n("G-Spread (bp)", "国债利差 (bp)"),
          subtitle: n("Tightest spread ranks first", "利差越窄信用定价越强"),
          unit: "bp",
          ascending: true,
          items: [
            { name: "QNGSHI 3.400 27", subLabel: "A+ · 1.0Y", value: 64.0, secondary: "4.86%", isCurrent: false },
            { name: "YUNFAN 3.975 29", subLabel: "A+ · 2.3Y", value: 84.5, secondary: "5.08%", isCurrent: true },
            { name: "STARBR 3.375 30", subLabel: "A- · 3.1Y", value: 103.0, secondary: "5.29%", isCurrent: false },
            { name: "BEICHN 3.425 30", subLabel: "A- · 3.4Y", value: 118.5, secondary: "5.45%", isCurrent: false },
            { name: "HAILUO 4.625 29", subLabel: "BBB+ · 2.8Y", value: 136.0, secondary: "5.62%", isCurrent: false },
          ],
        },
      ],
    },

    ratingDistribution: {
      asOf: dateOf,
      totalBonds: 1420,
      items: [
        { rating: "AAA", percent: 6.2, count: 88 },
        { rating: "AA", percent: 14.8, count: 210 },
        { rating: "A", percent: 34.5, count: 490 },
        { rating: "BBB", percent: 26.4, count: 375 },
        { rating: "BB", percent: 9.6, count: 136 },
        { rating: "B & Below", percent: 3.8, count: 54 },
        { rating: "NR", percent: 4.7, count: 67 },
      ],
    },

    newsflash: {
      asOf,
      groups: [
        {
          dayLabel: n("Today · Dec 16", "今天 · 12月16日"),
          items: [
            {
              id: "nf-01",
              time: "15:28",
              title: n(
                "Sample City 5Y Green USD bond tightens guidance to T+30bp as books top $5.8B",
                "示例市5年期绿色美元债指引收窄至T+30bp，认购规模突破58亿美元",
              ),
              summary: n(
                "Strong sovereign wealth fund and bank treasury participation drove 3.8x oversubscription ahead of final pricing.",
                "主权基金与银行资金部门踊跃认购，超额认购倍数达3.8倍，预计日内完成最终定价。",
              ),
              source: n("Primary Desk", "一级市场快讯"),
              important: true,
              tags: [n("Primary", "一级发行"), "ESG", "USD"],
            },
            {
              id: "nf-02",
              time: "14:05",
              title: n(
                "China IG Tech USD spreads tighten 2–4bp following softer US PPI print",
                "美国PPI温和回落带动中资科技投资级美元债利差普遍收窄2–4bp",
              ),
              summary: n(
                "YUNFAN 29s and QNGSHI 31s saw steady two-way real-money buying across Hong Kong and Singapore sessions.",
                "云帆29年与青石31年美元债在港新时段持续录得实钱买盘，二级交投活跃。",
              ),
              source: n("Asia Credit Wire", "亚洲信用电讯"),
              important: false,
              tags: [n("IG Credit", "投资级"), n("Tech", "科技")],
            },
            {
              id: "nf-03",
              time: "11:42",
              title: n(
                "Central bank injects CNY 120B via 7-day reverse repos; onshore 10Y CGB steadies at 1.98%",
                "央行开展7天逆回购净投放1200亿元，10年期国债活跃券收益率企稳于1.98%",
              ),
              summary: n(
                "Funding conditions eased into mid-month tax payment period with DR007 drifting 4bp lower to 1.68%.",
                "税期临近资金面维持均衡偏松，DR007回落4bp至1.68%。",
              ),
              source: n("Macro Rates", "利率宏观"),
              important: true,
              tags: [n("Central bank", "央行"), "CGB"],
            },
          ],
        },
        {
          dayLabel: n("Yesterday · Dec 15", "昨天 · 12月15日"),
          items: [
            {
              id: "nf-04",
              time: "19:15",
              title: n(
                "Agency A upgrades Hailuo Local to A- with stable outlook citing robust cash generation",
                "评级机构 A 上调海螺生活长期发行人评级至 A-，展望稳定",
              ),
              summary: n(
                "Core local commerce margins and disciplined overseas investment support net cash build through 2027.",
                "核心本地商业利润率稳健及资本开支克制有望推动2027年前净现金持续累积。",
              ),
              source: n("Rating Watch", "评级动态"),
              important: true,
              tags: [n("Upgrade", "评级上调"), "Agency A"],
            },
            {
              id: "nf-05",
              time: "16:20",
              title: n(
                "Binhai Metro prices CNH 3B 3Y Dim Sum bond at 2.65%, 20bp inside initial talk",
                "滨海地铁30亿元3年期点心债定价2.65%，较初始指引收窄20bp",
              ),
              source: n("Dim Sum Tracker", "点心债追踪"),
              important: false,
              tags: ["CNH", n("LGFV", "城投")],
            },
          ],
        },
      ],
    },

    unusualMoves: {
      asOf,
      groups: [
        {
          dateLabel: n("Today · Dec 16", "今天 · 12月16日"),
          items: [
            {
              time: "15:12",
              bondName: "CHGQIA 3.975% 11/09/2027",
              issuer: n("Changqiao Property", "长桥地产"),
              kind: "fall" as const,
              valuePercent: -4.85,
              price: 68.25,
            },
            {
              time: "14:40",
              bondName: "XINHE 6.150% PERP",
              issuer: n("Xinhe Development", "新禾发展"),
              kind: "amplitude" as const,
              valuePercent: 6.40,
              price: 58.75,
            },
            {
              time: "13:18",
              bondName: "HAILUO 4.625% 10/02/2029",
              issuer: n("Hailuo Local", "海螺生活"),
              kind: "rise" as const,
              valuePercent: 1.92,
              price: 97.35,
            },
          ],
        },
        {
          dateLabel: n("Yesterday · Dec 15", "昨天 · 12月15日"),
          items: [
            {
              time: "17:04",
              bondName: "CANGQG 2.950% 03/29/2026",
              issuer: n("Cangqiong Logistics", "苍穹物流"),
              kind: "rise" as const,
              valuePercent: 2.35,
              price: 93.40,
            },
            {
              time: "15:50",
              bondName: "DATONG 5.200% 01/12/2026",
              issuer: n("Datong Roadworks", "大通路建"),
              kind: "amplitude" as const,
              valuePercent: 5.15,
              price: 41.20,
            },
          ],
        },
      ],
    },

    marketTicker: {
      asOf,
      benchmarks: [
        { name: n("US 10Y", "美债10Y"), price: 4.562, change: -0.028, changePercent: -0.61 },
        { name: n("US 2Y", "美债2Y"), price: 4.221, change: -0.015, changePercent: -0.35 },
        { name: n("CGB 10Y", "中债10Y"), price: 1.982, change: 0.008, changePercent: 0.41 },
        { name: n("iTraxx Asia IG", "亚洲IG CDS"), price: 78.4, change: -1.6, changePercent: -2.00 },
        { name: n("DXY", "美元指数"), price: 103.85, change: 0.12, changePercent: 0.12 },
      ],
      alerts: [
        { bondName: "CHGQIA 3.975 27", kind: "fall" as const, valuePercent: -4.85 },
        { bondName: "XINHE 6.15 PERP", kind: "amplitude" as const, valuePercent: 6.40 },
        { bondName: "HAILUO 4.625 29", kind: "rise" as const, valuePercent: 1.92 },
      ],
    },
  };
}
