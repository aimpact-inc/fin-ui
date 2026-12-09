import type { FundingMatrixSnapshot, FundingPoint, FundingSnapshot } from "fin-ui";

/** Thirty days of 8-hour BTC-USDT perpetual funding up to 2026-12-04 00:00 UTC: mostly longs paying, with a dip. */
const HISTORY: FundingPoint[] = Array.from({ length: 90 }, (_, k) => {
  const rate = 0.008 + 0.006 * Math.sin(k / 9) + 0.003 * Math.sin(k / 2.3) - (k > 40 && k < 52 ? 0.016 : 0);
  return {
    time: new Date(Date.UTC(2026, 10, 4, 8) + k * 8 * 3_600_000).toISOString().replace(".000Z", "Z"),
    ratePercent: Math.round(rate * 1e6) / 1e6,
  };
});

export const BTC_FUNDING: FundingSnapshot = {
  asOf: "2026-12-04T00:00:48Z",
  intervalHours: 8,
  currentRatePercent: 0.0125,
  predictedRatePercent: 0.0098,
  nextFundingTime: "2026-12-04T08:00:00Z",
  history: HISTORY,
};

/** Current perpetual funding across venues on 2026-12-04: Hyperliquid settles hourly, Binance lists DOGE on 4 hours, and
 * Bybit has no DOGE perpetual. */
export const CROSS_VENUE_FUNDING: FundingMatrixSnapshot = {
  asOf: "2026-12-04T00:05:00Z",
  venues: ["Binance", "OKX", "Bybit", "Hyperliquid"],
  rows: [
    {
      asset: "BTC",
      rates: [
        { ratePercent: 0.01, intervalHours: 8 },
        { ratePercent: 0.0082, intervalHours: 8 },
        { ratePercent: 0.0097, intervalHours: 8 },
        { ratePercent: 0.0015, intervalHours: 1 },
      ],
    },
    {
      asset: "ETH",
      rates: [
        { ratePercent: 0.0078, intervalHours: 8 },
        { ratePercent: 0.0065, intervalHours: 8 },
        { ratePercent: 0.0091, intervalHours: 8 },
        { ratePercent: 0.0011, intervalHours: 1 },
      ],
    },
    {
      asset: "SOL",
      rates: [
        { ratePercent: -0.0032, intervalHours: 8 },
        { ratePercent: -0.0051, intervalHours: 8 },
        { ratePercent: -0.0024, intervalHours: 8 },
        { ratePercent: 0.0004, intervalHours: 1 },
      ],
    },
    {
      asset: "DOGE",
      rates: [
        { ratePercent: 0.0078, intervalHours: 4 },
        { ratePercent: 0.0118, intervalHours: 8 },
        null,
        { ratePercent: 0.0025, intervalHours: 1 },
      ],
    },
  ],
};
