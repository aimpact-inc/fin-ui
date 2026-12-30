import { expect, open, test } from "nsh/test";

const desktop = { platform: "macos", width: 900, height: 1300 } as const;

test("the backtest report pages through its trades, newest first", async () => {
  const app = await open("./Backtest.tsx", { ...desktop, locale: "zh-Hans" });
  await app.waitFor("第 1–10 笔，共 14 笔");
  expect(app.texts()).toContain("2026-10-21");
  expect(app.texts()).not.toContain("2026-05-16");
  await app.press("role:button[较早]");
  await app.waitFor("第 11–14 笔，共 14 笔");
  expect(app.texts()).toContain("2026-05-16");
  expect(app.texts()).not.toContain("2026-10-21");
  // There is nothing older than the last page.
  await expect(app.press("role:button[较早]")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
});

test("pressing a trade picks it, and pressing it again clears it", async () => {
  const app = await open("./Backtest.tsx", { ...desktop, locale: "zh-Hans" });
  await app.waitFor("第 1–10 笔，共 14 笔");
  const trade = "label:多头, 开仓 69.21 2026-09-24, 平仓 72.37 2026-10-08, 收益率 ▲ +4.57%, 盈亏 ▲ +3,792";
  const picked = () => app.accessibility(trade)?.selected;
  expect(picked()).toBe(false);
  await app.press(trade);
  await app.waitUntil(() => picked() === true);
  await app.press(trade);
  await app.waitUntil(() => picked() === false);
});

test("clearing a trade keeps the reader on its page", async () => {
  const app = await open("./Backtest.tsx", { ...desktop, locale: "zh-Hans" });
  await app.waitFor("第 1–10 笔，共 14 笔");
  await app.press("role:button[较早]");
  await app.waitFor("第 11–14 笔，共 14 笔");
  const trade = "label:空头, 开仓 63.79 2026-06-08, 平仓 64.45 2026-06-13, 收益率 ▼ −1.03%, 盈亏 ▼ −792";
  await app.press(trade);
  await app.waitUntil(() => app.accessibility(trade)?.selected === true);
  await app.press(trade);
  await app.waitUntil(() => app.accessibility(trade)?.selected === false);
  expect(app.texts()).toContain("第 11–14 笔，共 14 笔");
});

test("a refresh turns to the picked trade only when it moves to another page", async () => {
  const app = await open("./BacktestLive.tsx", desktop);
  const oldest = "2026-05-16";
  await app.waitFor(oldest);
  await app.press("id:close-trade");
  await app.waitFor("11–11 of 11");
  expect(app.texts()).toContain(oldest);
  await app.press("role:button[Newer]");
  await app.waitFor("1–10 of 11");
  await app.press("id:close-trade");
  await app.waitFor("1–10 of 12");
});
