/** Sample option data for the gallery: one underlying, three expiries, a strategy. */
export function optionFixtures(lang: "en" | "zh") {
  const n = (en: string, zh: string) => (lang === "en" ? en : zh);
  const asOf = "2026-12-08";
  const spot = 418.6;
  const rate = 0.04;
  const cdf = (x: number) => {
    const t = 1 / (1 + 0.2316419 * Math.abs(x));
    const d = Math.exp((-x * x) / 2) / Math.sqrt(2 * Math.PI);
    const p = d * t * (0.3193815 + t * (-0.3565638 + t * (1.781478 + t * (-1.821256 + t * 1.330274))));
    return x >= 0 ? 1 - p : p;
  };
  const smile = (k: number, days: number) => {
    const m = Math.log(k / spot);
    return 26 + 7 * Math.sqrt(22 / days) + 150 * Math.sqrt(22 / days) * m * m - 15 * m;
  };
  const price = (call: boolean, k: number, days: number, iv: number) => {
    const t = days / 365, v = iv / 100;
    const d1 = (Math.log(spot / k) + (rate + v * v / 2) * t) / (v * Math.sqrt(t));
    const d2 = d1 - v * Math.sqrt(t);
    const c = spot * cdf(d1) - k * Math.exp(-rate * t) * cdf(d2);
    return { value: call ? c : c - spot + k * Math.exp(-rate * t), delta: call ? cdf(d1) : cdf(d1) - 1 };
  };
  const strikes = [370, 380, 390, 400, 410, 420, 430, 440, 450, 460, 470];
  let seed = 11;
  const rand = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  const r2 = (x: number) => Number(x.toFixed(2));
  const expiries = [
    { date: "2026-12-30", days: 22 },
    { date: "2027-01-27", days: 50 },
    { date: "2027-03-30", days: 112 },
  ].map(({ date, days }) => ({
    date,
    days,
    rows: strikes.map((k) => {
      const iv = smile(k, days);
      const quote = (call: boolean) => {
        const p = price(call, k, days, iv);
        const near = Math.exp(-Math.pow((k - spot) / 30, 2));
        return {
          last: r2(p.value),
          changePercent: r2((call ? 1 : -1) * (4 + rand() * 18) * (0.4 + near)),
          ivPercent: r2(iv),
          delta: r2(p.delta),
          openInterest: Math.round((800 + 9000 * near + rand() * 1500) * (call ? (k >= 420 ? 1.4 : 0.8) : (k <= 410 ? 1.5 : 0.7))),
          volume: Math.round((200 + 4000 * near) * (0.5 + rand())),
        };
      };
      return k === 470 ? { strike: k, call: quote(true) } : { strike: k, call: quote(true), put: quote(false) };
    }),
  }));
  return {
    chain: { asOf, underlying: n("Tencent 0700", "腾讯控股 00700"), currency: "HKD", spot, expiries },
    contract: {
      asOf,
      name: n("Tencent 2027-01 420 call", "腾讯 2027-01 420 认购"),
      currency: "HKD",
      side: "call" as const,
      strike: 420,
      spot,
      days: 50,
      ivPercent: r2(smile(420, 50)),
      ratePercent: 4,
      dividendYieldPercent: 0.8,
    },
    smile: {
      asOf,
      underlying: n("Tencent 0700", "腾讯控股 00700"),
      spot,
      curves: expiries.map((e) => ({
        expiry: e.date,
        days: e.days,
        strikes,
        ivPercent: strikes.map((k) => (k === 370 && e.days === 22 ? null : r2(smile(k, e.days)))),
      })),
    },
    strategy: {
      asOf,
      name: n("Bull call spread 410/440", "牛市价差 410/440"),
      underlying: n("Tencent 0700", "腾讯控股 00700"),
      currency: "HKD",
      spot,
      days: 50,
      multiplier: 100,
      ratePercent: 4,
      volPercent: 28,
      legs: [
        { instrument: "call" as const, strike: 410, quantity: 1, price: r2(price(true, 410, 50, smile(410, 50)).value) },
        { instrument: "call" as const, strike: 440, quantity: -1, price: r2(price(true, 440, 50, smile(440, 50)).value) },
      ],
    },
  };
}
