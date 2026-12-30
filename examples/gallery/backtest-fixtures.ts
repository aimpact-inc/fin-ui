import type { BacktestSnapshot, BacktestTrade } from "fin-ui";
import { t } from "./language";

const CAPITAL = 100_000;
const DAYS = 180;
const DAY = 86_400_000;
const START = Date.UTC(2026, 4, 4);
const iso = (day: number) => new Date(START + day * DAY).toISOString().slice(0, 10);
const cents = (v: number) => Math.round(v * 100) / 100;

/** The price the made-up strategy trades: a slow climb with two swings. */
const price = (day: number) => cents(60 + day * 0.09 + 5 * Math.sin(day / 13) + 1.6 * Math.sin(day / 3.1));

/** Entry day, days held, side and what closed it. */
const PLAN: [number, number, BacktestTrade["side"], string][] = [
  [3, 9, "long", t("MA golden cross → take profit", "均线金叉 → 止盈")],
  [14, 6, "long", t("MA golden cross → death cross", "均线金叉 → 死叉")],
  [24, 8, "short", t("MA death cross → take profit", "均线死叉 → 止盈")],
  [35, 5, "short", t("MA death cross → stop loss", "均线死叉 → 止损")],
  [44, 1, "long", t("Breakout → stop loss", "突破 → 止损")],
  [52, 11, "short", t("MA death cross → golden cross", "均线死叉 → 金叉")],
  [66, 12, "long", t("MA golden cross → take profit", "均线金叉 → 止盈")],
  [81, 7, "long", t("MA golden cross → death cross", "均线金叉 → 死叉")],
  [92, 9, "long", t("Breakout → take profit", "突破 → 止盈")],
  [104, 10, "short", t("MA death cross → golden cross", "均线死叉 → 金叉")],
  [118, 8, "long", t("Breakout → stop loss", "突破 → 止损")],
  [130, 6, "short", t("MA death cross → stop loss", "均线死叉 → 止损")],
  [143, 14, "long", t("MA golden cross → take profit", "均线金叉 → 止盈")],
  [161, 9, "long", t("Breakout → death cross", "突破 → 死叉")],
];
const QUANTITY = 1_200;

const TRADES: BacktestTrade[] = PLAN.map(([entry, held, side, signal], i) => {
  const [entryPrice, exitPrice] = [price(entry), price(entry + held)];
  const move = (exitPrice - entryPrice) * (side === "long" ? 1 : -1);
  return {
    id: `t${i + 1}`,
    side,
    signal,
    entryDate: iso(entry),
    exitDate: iso(entry + held),
    entryPrice,
    exitPrice,
    returnPercent: cents((move / entryPrice) * 100),
    pnl: cents(move * QUANTITY),
  };
});

/** Each day's equity: the trades closed so far, and the open one at that day's price. */
const equity = (day: number) =>
  PLAN.reduce((sum, [entry, held, side], i) => {
    if (day >= entry + held) return sum + TRADES[i]!.pnl;
    if (day <= entry) return sum;
    return sum + (price(day) - price(entry)) * (side === "long" ? 1 : -1) * QUANTITY;
  }, CAPITAL);

export const BACKTEST: BacktestSnapshot = {
  asOf: iso(DAYS - 1),
  currency: "HKD",
  decimals: 0,
  initialCapital: CAPITAL,
  periodsPerYear: 365,
  points: Array.from({ length: DAYS }, (_, day) => ({ date: iso(day), equity: cents(equity(day)) })),
  trades: TRADES,
};
