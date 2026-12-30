/** Sample warrant and CBBC data for the gallery: Yunfan Tech's warrants, and the Hang Seng Index's CBBCs. */
export function warrantFixtures(lang: "en" | "zh") {
  const n = (en: string, zh: string) => (lang === "en" ? en : zh);
  const spot = 418.6;
  let seed = 7;
  const rand = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  const gauss = () => Math.sqrt(-2 * Math.log(rand() + 1e-9)) * Math.cos(2 * Math.PI * rand());
  const r2 = (x: number) => Number(x.toFixed(2));
  return {
    quote: {
      asOf: "2026-12-08",
      code: "12345",
      name: n("YUNFAN JP 2701 C A", "云帆远山 27年1月 购 A"),
      issuer: n("Epsilon", "远山"),
      currency: "HKD",
      kind: "callWarrant" as const,
      price: 0.186,
      change: 0.021,
      changePercent: 12.73,
      strike: 440,
      entitlement: 0.01,
      expiry: "2027-01-26",
      days: 49,
      effectiveGearing: 8.4,
      premiumPercent: 9.55,
      outstandingPercent: 23.6,
      ivPercent: 32.4,
      underlyingName: n("Yunfan Tech", "云帆科技"),
      underlyingPrice: spot,
      underlyingChangePercent: 2.35,
    },
    table: {
      pricingAsOf: "2026-12-08 16:10",
      outstandingAsOf: "2026-12-05",
      underlying: n("Yunfan Tech", "云帆科技"),
      rows: [
        { code: "12345", issuer: n("Epsilon", "远山"), kind: "callWarrant" as const, strike: 440, expiry: "2027-01-26", outstandingPercent: 23.6, premiumPercent: 9.55, effectiveGearing: 8.4, ivPercent: 32.4, last: 0.186, changePercent: 12.7 },
        { code: "23456", issuer: n("Kappa", "晴川"), kind: "callWarrant" as const, strike: 460, expiry: "2027-03-30", outstandingPercent: 8.1, premiumPercent: 14.2, effectiveGearing: 5.9, ivPercent: 34.1, last: 0.142, changePercent: 9.2 },
        { code: "34567", issuer: n("Omicron", "白鹭"), kind: "putWarrant" as const, strike: 380, expiry: "2027-02-25", outstandingPercent: 41.2, premiumPercent: 11.5, effectiveGearing: -6.3, ivPercent: 35.0, last: 0.098, changePercent: -11.7 },
        { code: "45678", issuer: n("Epsilon", "远山"), kind: "bullCbbc" as const, strike: 395, callLevel: 400, expiry: "2027-06-29", outstandingPercent: 67.4, premiumPercent: 1.2, effectiveGearing: 17.8, last: 0.236, changePercent: 31.1 },
        { code: "56789", issuer: n("Kappa", "晴川"), kind: "bearCbbc" as const, strike: 445, callLevel: 440, expiry: "2027-05-27", outstandingPercent: 52.9, premiumPercent: 1.4, effectiveGearing: -16.1, last: 0.264, changePercent: -24.6 },
        { code: "67890", issuer: n("Omicron", "白鹭"), kind: "bullCbbc" as const, strike: 380, callLevel: 385, expiry: "2027-04-29", outstandingPercent: 88.3, premiumPercent: 0.9, effectiveGearing: 10.6, last: 0.394, changePercent: 18.4 },
        { code: "78901", issuer: n("Eta", "青禾") },
      ],
    },
    levels: {
      asOf: "2026-12-05",
      underlying: n("Yunfan Tech", "云帆科技"),
      currency: "HKD",
      spot,
      levels: [
        ...[[470, 3.1e8], [460, 4.6e8], [450, 6.8e8], [445, 9.4e8], [440, 7.2e8], [435, 5.1e8], [430, 3.0e8]].map(([c, o]) => ({ callLevel: c, kind: "bearCbbc" as const, outstanding: o })),
        ...[[405, 2.6e8], [400, 5.9e8], [395, 8.8e8], [390, 11.3e8], [385, 7.4e8], [380, 4.9e8], [370, 2.7e8]].map(([c, o]) => ({ callLevel: c, kind: "bullCbbc" as const, outstanding: o })),
      ],
    },
    payoff: {
      asOf: "2026-12-08",
      code: "67890",
      currency: "HKD",
      kind: "bullCbbc" as const,
      price: 0.394,
      strike: 380,
      callLevel: 385,
      entitlement: 0.01,
      underlyingPrice: spot,
    },
    gearing: {
      asOf: "2026-12-08",
      underlying: n("Hang Seng Index", "恒生指数"),
      points: Array.from({ length: 140 }, () => {
        const d = Math.abs(gauss() * 4.2) + 0.3;
        return {
          kind: (rand() < 0.55 ? "bullCbbc" : "bearCbbc") as "bullCbbc" | "bearCbbc",
          distancePercent: r2(d),
          gearing: r2(Math.min(60, (100 / (d + 2.2)) * (0.7 + rand() * 0.6) + rand() * 6)),
          turnover: Math.round((0.5 + rand() * 60) * 1e6 * (d < 3 ? 2.5 : 1)),
        };
      }),
    },
    issuerVol: {
      asOf: "2026-12-08",
      underlying: n("Yunfan Tech", "云帆科技"),
      historicalVolPercent: 28.6,
      issuers: [
        { issuer: n("Omicron", "白鹭"), count: 18, medianPercent: 29.8, lowPercent: 27.1, highPercent: 33.4 },
        { issuer: n("Kappa", "晴川"), count: 22, medianPercent: 31.2, lowPercent: 28.4, highPercent: 35.0 },
        { issuer: n("Epsilon", "远山"), count: 31, medianPercent: 32.4, lowPercent: 30.0, highPercent: 36.8 },
        { issuer: n("Eta", "青禾"), count: 14, medianPercent: 33.9, lowPercent: 31.2, highPercent: 38.1 },
        { issuer: n("Beta", "星野"), count: 9, medianPercent: 35.6, lowPercent: 32.5, highPercent: 41.2 },
      ],
    },
    called: {
      asOf: "2026-12-05",
      date: "2026-12-05",
      underlying: n("Hang Seng Index", "恒生指数"),
      items: [
        { code: "61234", kind: "bullCbbc" as const, callLevel: 25820, strike: 25700, entitlement: 0.0001, residualValue: 0.014 },
        { code: "61877", kind: "bullCbbc" as const, callLevel: 25840, strike: 25720, entitlement: 0.0001, residualValue: 0.024 },
        { code: "62019", kind: "bullCbbc" as const, callLevel: 25840, strike: 25740, entitlement: 0.0001 },
        { code: "62240", kind: "bullCbbc" as const, callLevel: 25860, strike: 25760, entitlement: 0.0001, residualValue: 0.01 },
        { code: "62511", kind: "bullCbbc" as const, callLevel: 25880, strike: 25780, entitlement: 0.0001 },
        { code: "62793", kind: "bullCbbc" as const, callLevel: 25900, strike: 25800, entitlement: 0.0001 },
        { code: "69012", kind: "bearCbbc" as const, callLevel: 26150, strike: 26250, entitlement: 0.0001, residualValue: 0.029 },
        { code: "69155", kind: "bearCbbc" as const, callLevel: 26180, strike: 26280, entitlement: 0.0001 },
        { code: "69340", kind: "bearCbbc" as const, callLevel: 26200, strike: 26300, entitlement: 0.0001, residualValue: 0.031 },
      ],
    },
    calendar: {
      asOf: "2026-12-05",
      underlying: n("Hang Seng Index", "恒生指数"),
      months: ["2026-10", "2026-11"].map((month, m) => {
        const days: { date: string; count: number }[] = [];
        const last = m === 0 ? 31 : 30;
        for (let d = 1; d <= last; d++) {
          const date = `${month}-${String(d).padStart(2, "0")}`;
          const wd = new Date(date + "T00:00:00Z").getUTCDay();
          if (wd === 0 || wd === 6) continue;
          if (month === "2026-10" && d === 1) continue; // National Day: no trading.
          days.push({ date, count: Math.floor(rand() * rand() * 14) });
        }
        return { month, days, settlementMedian: m === 0 ? 25960 : 26240 };
      }),
    },
  };
}
